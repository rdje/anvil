#!/usr/bin/env python3
"""BOOK-LINK-INTEGRITY.1 — measure the RENDERED book for dead links.

Two classes, both measured, offenders named (not counted):
  A. dead FILE target   — href resolves to a path that does not exist on disk
  B. dead ANCHOR        — the target file exists but carries no matching
                          id="..."/name="..." for the #fragment

Region     : book/book-out/**/*.html  (mdBook's build-dir per book/book.toml)
Denominator: every href="..." occurrence in that region, tagged with its
             element name, so <a> links are separable from <link>/<base>
             chrome. Every candidate lands in exactly one bucket.

Run from the repository root:  python3 scripts/book_link_scan.py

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

import html
import os
import re
import sys
from collections import defaultdict
from urllib.parse import unquote, urlsplit

BOOK_OUT = os.path.join("book", "book-out")

# capture the element name alongside the href so <a> is separable from chrome
HREF_RE = re.compile(r'<([a-zA-Z][a-zA-Z0-9]*)\b[^>]*?\bhref="([^"]*)"', re.DOTALL)
ID_RE = re.compile(r'\b(?:id|name)="([^"]*)"')
EXTERNAL_SCHEMES = ("http:", "https:", "mailto:", "javascript:", "data:", "ftp:")


def rendered_files(root):
    out = []
    for dirpath, _dirnames, filenames in os.walk(root):
        for fn in filenames:
            if fn.endswith(".html"):
                out.append(os.path.join(dirpath, fn))
    return sorted(out)


def anchors_of(path, cache={}):
    """Every id="..."/name="..." value in a rendered HTML file."""
    if path not in cache:
        try:
            with open(path, "r", encoding="utf-8", errors="replace") as fh:
                text = fh.read()
        except OSError:
            cache[path] = None
        else:
            cache[path] = {html.unescape(m) for m in ID_RE.findall(text)}
    return cache[path]


def main():
    if not os.path.isdir(BOOK_OUT):
        sys.exit(f"missing {BOOK_OUT}: run `mdbook build book` first")

    tally = defaultdict(int)
    by_tag = defaultdict(int)
    dead_file = []
    dead_anchor = []
    files = rendered_files(BOOK_OUT)

    for src in files:
        with open(src, "r", encoding="utf-8", errors="replace") as fh:
            body = fh.read()
        for tag, raw in HREF_RE.findall(body):
            tag = tag.lower()
            tally["candidates"] += 1
            by_tag[tag] += 1
            href = html.unescape(raw).strip()

            # <base>/<link> are mdBook chrome, not authored links; counted,
            # then set aside so the <a> population is reported unpolluted.
            if tag != "a":
                tally["chrome_nonanchor"] += 1
                continue
            tally["a_href"] += 1

            if not href:
                tally["empty"] += 1
                continue
            if href.lower().startswith(EXTERNAL_SCHEMES) or href.startswith("//"):
                tally["external"] += 1
                continue

            split = urlsplit(href)
            target_rel = unquote(split.path)
            frag = unquote(split.fragment)

            if not target_rel:
                # pure in-page anchor: href="#foo" (or bare "#")
                tally["in_page_anchor"] += 1
                if not frag:
                    continue
                if frag not in (anchors_of(src) or set()):
                    dead_anchor.append((src, href, src, frag))
                continue

            tally["file_ref"] += 1
            base = os.path.dirname(src)
            resolved = os.path.normpath(os.path.join(base, target_rel))
            if target_rel.endswith("/"):
                probe = os.path.join(resolved, "index.html")
            else:
                probe = resolved

            if not os.path.isfile(probe):
                dead_file.append((src, href, probe, frag))
                continue

            if frag:
                tally["file_ref_with_fragment"] += 1
                ids = anchors_of(probe)
                if ids is None:
                    continue  # unreadable target: not an anchor claim
                if frag not in ids:
                    dead_anchor.append((src, href, probe, frag))

    def report(title, rows):
        print(f"\n### {title}: {len(rows)} occurrence(s)")
        if not rows:
            print("  (none)")
            return
        sites = defaultdict(list)
        for src, href, resolved, frag in rows:
            sites[href].append(src)
        print(f"  distinct href values: {len(sites)}")
        for href in sorted(sites):
            print(f"  - href={href!r}")
            for src in sorted(sites[href]):
                print(f"      in {src}")

    print("== BOOK-LINK-INTEGRITY.1 rendered-book link scan ==")
    print(f"region     : {BOOK_OUT}/**/*.html ({len(files)} files)")
    print(f"denominator: {tally['candidates']} href occurrences, by element:")
    for tag in sorted(by_tag):
        print(f"    <{tag}> : {by_tag[tag]}")
    print(f"  non-<a> chrome (<link>/<base>), set aside: {tally['chrome_nonanchor']}")
    print(f"  <a href> population                      : {tally['a_href']}")
    print(f"    external                : {tally['external']}")
    print(f"    empty href=\"\"           : {tally['empty']}")
    print(f"    in-page anchor (#...)   : {tally['in_page_anchor']}")
    print(f"    file reference          : {tally['file_ref']}")
    print(f"      ...carrying #fragment : {tally['file_ref_with_fragment']}")
    local = tally["in_page_anchor"] + tally["file_ref"] + tally["empty"]
    print(f"    local <a> total         : {local}")
    print(f"  ANCHOR-CLASS denominator (in-page + file#frag): "
          f"{tally['in_page_anchor'] + tally['file_ref_with_fragment']}")

    report("CLASS A - dead FILE target", dead_file)
    report("CLASS B - dead ANCHOR (target file exists, fragment does not)", dead_anchor)

    print(f"\nverdict: {len(dead_file)} dead-file + {len(dead_anchor)} dead-anchor occurrences")
    return 0


if __name__ == "__main__":
    sys.exit(main())
