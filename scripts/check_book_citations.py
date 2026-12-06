#!/usr/bin/env python3
"""Count repository citations in book prose and hold the count to its reviewed limit."""

import argparse
from collections import Counter
import re
import subprocess
import sys

import part_change_gate as history
from frontier_integrity import decision_ids
from live_doc_inventory import sh, task_leaf_ids


POLICY = "docs/doctrines/book-citations.md"
LIMIT = re.compile(r"^Citation limit: `(0|[1-9][0-9]*)`$", re.M)
CODE_FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})(.*)$")
TREE = re.compile(r"(?<![\w-])[A-Z][A-Z0-9-]+(?:\.[0-9A-Za-z-]+)*(?![\w-])")
DECISION = re.compile(
    r"`([0-9]{4})`|\b[Dd]ecisions?\s+([0-9]{4})(?![\w-])"
    r"|\bdocs/decisions/([0-9]{4})-[\w-]+\.md\b"
)
OPEN = "<!--provenance-->"
CLOSE = "<!--/provenance-->"


def chapter_hits(text, trees, decisions):
    fence = ""
    provenance = False
    closed = False
    for number, line in enumerate(text.splitlines(), 1):
        plain = line.strip()
        if closed and plain:
            raise ValueError(f"line {number}: content follows the provenance block")
        if not fence and plain in (OPEN, CLOSE):
            if (plain == OPEN) == provenance:
                raise ValueError(f"line {number}: unmatched provenance marker")
            provenance = plain == OPEN
            closed = not provenance
            continue
        if provenance:
            continue
        mark = CODE_FENCE.match(line)
        if fence:
            if mark and mark[1].startswith(fence) and not mark[2].strip():
                fence = ""
            continue
        if mark:
            fence = mark[1]
            continue
        for token in TREE.findall(line):
            if token in trees:
                yield number, token
        for match in DECISION.finditer(line):
            token = next(value for value in match.groups() if value is not None)
            if token in decisions:
                yield number, token
    if provenance or fence:
        raise ValueError("unclosed provenance or code fence")


def citation_limit(source):
    values = LIMIT.findall(source)
    if len(values) != 1:
        raise ValueError(f"expected one citation limit in {POLICY}")
    return int(values[0])


def problems(count, limit, prior):
    if prior is not None and limit > prior:
        yield f"the citation limit rose from {prior} to {limit}"
    if count > limit:
        yield f"found {count} citations outside provenance, above the limit of {limit}"
    if count < limit:
        yield f"found {count} citations, so lower the limit from {limit} to {count}"


def require_blob(spec):
    raw = history.blob(spec)
    if raw is None:
        raise ValueError(f"cannot read {spec}")
    return raw.decode("utf-8")


def self_test():
    trees = {"SOME-TREE", "SOME-TREE.2"}
    decisions = {"0128"}
    base = "A routine runs. SOME-TREE and `SOME-TREE.2` document it.\n"
    related = ("`0128`, decision 0128 and `docs/decisions/0128-record.md`.\n"
               "On 2026-01-03, 0128 samples came from SOME-TREE.200.\n")
    excluded = ("````markdown\n```\n<!--provenance-->\n`0128`\n````\n"
                "<!--provenance-->\n`0128` and SOME-TREE\n<!--/provenance-->\n")
    hits = list(chapter_hits(base + related + excluded, trees, decisions))
    expect = [(1, "SOME-TREE"), (1, "SOME-TREE.2")] + [(2, "0128")] * 3
    cases = {
        "recognized forms and excluded examples": hits == expect,
        "unmodified chapter": not list(problems(len(hits), 5, 5)),
        "added citation": list(problems(len(hits) + 1, 5, 5)) == [
            "found 6 citations outside provenance, above the limit of 5"],
        "raised limit even with exact count": list(problems(6, 6, 5)) == [
            "the citation limit rose from 5 to 6"],
        "reduced chapter and limit": not list(problems(4, 4, 5)),
        "unclaimed reduction": list(problems(4, 5, 5)) == [
            "found 4 citations, so lower the limit from 5 to 4"],
        "zero after last citation removed": not list(problems(0, 0, 1)),
    }
    for label, source in {
        "unclosed block": OPEN,
        "closing marker without opener": CLOSE,
        "content hidden after block": f"{OPEN}\n{CLOSE}\nFurther explanation",
    }.items():
        try:
            list(chapter_hits(source, trees, decisions))
        except ValueError:
            cases[label] = True
        else:
            cases[label] = False
    for label, passed in cases.items():
        print(f"{'PASS' if passed else 'FAIL'} {label}")
    return 0 if all(cases.values()) else 1


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--report", action="store_true", help="list citations and totals")
    mode.add_argument("--self-test", action="store_true", help="run the citation controls")
    opts = parser.parse_args()
    if opts.self_test:
        return self_test()
    try:
        trees, _ = task_leaf_ids()
        decisions = decision_ids()
        chapters = [path for path in sh("git", "ls-files", "book/src").splitlines()
                    if path.endswith(".md") and path != "book/src/SUMMARY.md"]
        if not chapters or not trees or not decisions:
            raise ValueError("the book, task or decision domain is empty")
        revisions = history.revs_for(history.resolve_basis())
        before, after = revisions or ("", "HEAD")
        citations = []
        for path in chapters:
            try:
                hits = chapter_hits(require_blob(f"{after}:{path}"), trees, decisions)
                citations.extend((path, line, token) for line, token in hits)
            except ValueError as exc:
                raise ValueError(f"{path}: {exc}") from exc
        if opts.report:
            for path, count in sorted(Counter(path for path, _, _ in citations).items(),
                                      key=lambda pair: (-pair[1], pair[0])):
                print(f"{count:3} {path}")
            for path, line, token in citations:
                print(f"{path}:{line}: {token}")
            print(f"Total: {len(citations)} citations across {len(chapters)} chapters")
            return 0
        limit = citation_limit(require_blob(f"{after}:{POLICY}"))
        previous = history.blob(f"{before}:{POLICY}") if before else None
        prior = citation_limit(previous.decode("utf-8")) if previous is not None else None
        violations = list(problems(len(citations), limit, prior))
        if violations:
            for message in violations:
                print(f"[book-citations] {message}.", file=sys.stderr)
            print(f"[book-citations] Review {POLICY} and use --report to locate citations.",
                  file=sys.stderr)
            return 1
        print(f"[book-citations] {len(citations)} citations across {len(chapters)} chapters")
    except (OSError, ValueError, subprocess.CalledProcessError) as exc:
        print(f"[book-citations] {exc}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
