#!/usr/bin/env python3
"""BOOK-LINK-INTEGRITY.1 — second, independent derivation: the AUTHORED side.

The rendered scan (.cache/book_link_scan.py) measures what mdBook emitted,
which is dominated by generated chrome (sidebar, prev/next, heading self-links).
This one measures what a human actually TYPED in book/src/*.md — the population
that can actually rot — and models mdBook's `.md` -> `.html` rewrite so the two
derivations can be reconciled.

Run from the repository root:  python3 scripts/book_link_source.py

PROMOTED OUT OF `.cache/` AT `CLAIM-VERIFICATION-ADOPTION.1f` (`2026-08-15`), with the
MEASUREMENT CODE UNTOUCHED — a promotion that changes the measurement is a new instrument
rather than a promotion (`BOOK-PARAGRAPH-BLOBS.4`'s standard), so only this note and the
usage line above differ from the `.cache/` original, and the outputs were proved identical.

`BOOK-LINK-INTEGRITY.1` kept it untracked *by design*: `.3` and not `.1` was to decide
whether a mechanism was warranted, and "committing a script under scripts/ would preempt
that". `.3` HAS since decided and the tree is `closed`, so that reason expired and nothing
re-examined it — while `DOCTRINE_ENFORCEMENT.md` §10 still rests the `BOOK-LINK-TARGETS`
anchors-out-of-scope ruling on this instrument's measurement.

NOT SELF-TESTED, and that is stated rather than implied: promotion makes the number
re-runnable (leg 3); it does not make the instrument controlled. Its anti-vacuity guard is
the DENOMINATOR it prints beside every zero — a "0 dead" over a reported population of
hundreds is a different claim from a "0" out of nothing.
"""

import os
import re
import sys
from collections import defaultdict

SRC = os.path.join("book", "src")
BOOK_OUT = os.path.join("book", "book-out")

# inline markdown links [text](target) and reference definitions [id]: target
INLINE_RE = re.compile(r'(?<!!)\[(?:[^\]\\]|\\.)*\]\(\s*<?([^)\s>]+)>?(?:\s+"[^"]*")?\s*\)')
REFDEF_RE = re.compile(r'^\s{0,3}\[[^\]]+\]:\s*<?(\S+)>?', re.MULTILINE)
ID_RE = re.compile(r'\b(?:id|name)="([^"]*)"')
EXTERNAL = ("http:", "https:", "mailto:", "javascript:", "data:", "ftp:", "#")


def rendered_anchors(path, cache={}):
    if path not in cache:
        try:
            with open(path, "r", encoding="utf-8", errors="replace") as fh:
                cache[path] = set(ID_RE.findall(fh.read()))
        except OSError:
            cache[path] = None
    return cache[path]


def main():
    tally = defaultdict(int)
    rows = []
    for fn in sorted(os.listdir(SRC)):
        if not fn.endswith(".md"):
            continue
        path = os.path.join(SRC, fn)
        with open(path, "r", encoding="utf-8") as fh:
            lines = fh.readlines()
        text = "".join(lines)

        # line numbers for reporting
        def lineno(pos):
            return text.count("\n", 0, pos) + 1

        targets = [(m.start(), m.group(1)) for m in INLINE_RE.finditer(text)]
        targets += [(m.start(), m.group(1)) for m in REFDEF_RE.finditer(text)]
        for pos, target in targets:
            tally["authored"] += 1
            if target.lower().startswith(EXTERNAL[:-1]) or target.startswith("//"):
                tally["external"] += 1
                continue
            if target.startswith("#"):
                tally["in_page"] += 1
                rows.append((path, lineno(pos), target, fn, target[1:], "in-page"))
                continue
            tally["file_ref"] += 1
            rel, _, frag = target.partition("#")
            if frag:
                tally["file_ref_with_fragment"] += 1
            rows.append((path, lineno(pos), target, rel, frag, "file"))

    print("== BOOK-LINK-INTEGRITY.1 authored-source link scan ==")
    print(f"region     : {SRC}/*.md")
    print(f"denominator: {tally['authored']} authored markdown links")
    print(f"  external (http/mailto/...) : {tally['external']}")
    print(f"  in-page anchor (#...)      : {tally['in_page']}")
    print(f"  file reference             : {tally['file_ref']}")
    print(f"    ...carrying #fragment    : {tally['file_ref_with_fragment']}")
    print(f"  ANCHOR-CLASS denominator (authored): "
          f"{tally['in_page'] + tally['file_ref_with_fragment']}")

    # --- resolve each authored local link the way mdBook renders it ---
    dead_file, dead_anchor, escapes_book = [], [], []
    for path, ln, target, rel, frag, kind in rows:
        chapter_html = os.path.join(BOOK_OUT, os.path.basename(path)[:-3] + ".html")
        if kind == "in-page":
            ids = rendered_anchors(chapter_html)
            if ids is not None and frag and frag not in ids:
                dead_anchor.append((path, ln, target, "in-page"))
            continue
        # mdBook rewrites a .md target to .html
        rendered_rel = re.sub(r"\.md$", ".html", rel)
        src_target = os.path.normpath(os.path.join(os.path.dirname(path), rel))
        out_target = os.path.normpath(os.path.join(BOOK_OUT, rendered_rel))
        inside_book = os.path.commonpath(
            [os.path.abspath(out_target), os.path.abspath(BOOK_OUT)]
        ) == os.path.abspath(BOOK_OUT)
        if not inside_book:
            # target escapes book-out: renders dead even though the .md exists
            escapes_book.append((path, ln, target, src_target, os.path.exists(src_target)))
            continue
        if not os.path.isfile(out_target):
            dead_file.append((path, ln, target, out_target))
            continue
        if frag:
            ids = rendered_anchors(out_target)
            if ids is not None and frag not in ids:
                dead_anchor.append((path, ln, target, out_target))

    def report(title, rows_, cols):
        print(f"\n### {title}: {len(rows_)}")
        if not rows_:
            print("  (none)")
            return
        for r in rows_:
            print("  - " + cols(r))

    report(
        "AUTHORED links whose rendered target ESCAPES book-out (the .md->.html trap)",
        escapes_book,
        lambda r: f"{r[0]}:{r[1]}  {r[2]}   [source .md exists: {r[4]}]",
    )
    report(
        "AUTHORED links with a dead FILE target inside the book",
        dead_file,
        lambda r: f"{r[0]}:{r[1]}  {r[2]}  -> {r[3]}",
    )
    report(
        "AUTHORED links with a dead ANCHOR",
        dead_anchor,
        lambda r: f"{r[0]}:{r[1]}  {r[2]}  -> {r[3]}",
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
