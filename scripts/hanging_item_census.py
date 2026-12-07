#!/usr/bin/env python3
"""Locate unfinished-work candidates in task and decision records."""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from collections import Counter, defaultdict
from collections.abc import Iterator
from dataclasses import dataclass
from pathlib import Path

from frontier_integrity import TERMINAL_NODE_STATUSES, parse_text


ROOT = Path(__file__).resolve().parents[1]
TASKS = "docs/tasks/"
DECISIONS = "docs/decisions/"
DECISION_FILE = re.compile(r"\d{4}-[^/]+\.md\Z")
HEADING = re.compile(r"^\s{0,3}(#{1,6})[ \t]+(.+)")
FENCE = re.compile(r"^\s{0,3}(`{3,}|~{3,})(.*)")
ENTRY = re.compile(r"^\s*(?:[-*+]\s+|\d+[.)]\s+|\|)")
QUOTE_PREFIX = re.compile(r"^(?: {0,3}>[ \t]?)+")
TASK_FIELD = re.compile(r"^ {2}(?:Goal|Acceptance|Verification|Unblocked-by):")
METADATA = re.compile(
    r"^\s*(?:-\s+)?(?:Tree ID|ID|Status|Owner|Created|Last updated|Roadmap lane|Children|Commit):"
)
NOTICE = re.compile(
    r"\b(?:not (?:yet\s+)?(?:done|implemented|verified|checked|addressed|run|attempted|started)|"
    r"still (?:open|pending)|untouched|residue|deferred|unowned|follow-up)\b",
    re.IGNORECASE,
)
FULL_NODE = re.compile(r"(?<![\w.-])[A-Z][A-Z0-9-]*(?:\.[0-9][A-Za-z0-9]*)+(?![\w-]|\.[\w-])")
LOCAL_NODE = re.compile(r"`((?:\.[0-9][A-Za-z0-9]*)+)`")
EMPTY_ENTRY = re.compile(r"[\s\-*+_`().]+")
BUCKETS = ("open-reference", "terminal-reference", "unresolved-reference", "no-reference")
REVIEW_SOURCE = re.compile(r"Source `([^`]+)` at `([0-9a-f]{8,64})`\.")
REVIEW_HEADER = "| Line | Disposition | Evidence |"
REVIEW_SEPARATOR = "| --- | --- | --- |"
REVIEW_ROW = re.compile(
    r"\|\s*([1-9][0-9]*)(?:-([1-9][0-9]*))?\s*\|\s*(\S[^|]*?)\s*\|\s*(\S.*?)\s*\|"
)


@dataclass(frozen=True)
class Block:
    line: int
    section: str | None
    text: str


def git(*args: str) -> str:
    result = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, check=True)
    return result.stdout


def documents(revision: str) -> dict[str, str]:
    listed = git("ls-tree", "-r", "--name-only", "-z", revision, "--", TASKS, DECISIONS)
    paths = []
    for path in listed.split("\0"):
        if path.startswith(TASKS) and path.endswith(".md") and path != f"{TASKS}TEMPLATE.md":
            paths.append(path)
        elif path.startswith(DECISIONS) and DECISION_FILE.fullmatch(path.removeprefix(DECISIONS)):
            paths.append(path)
    if not any(path.startswith(TASKS) for path in paths) or not any(
        path.startswith(DECISIONS) for path in paths
    ):
        raise ValueError("could not find both task records and numbered decision records")
    return {path: git("show", f"{revision}:{path}") for path in paths}


def section_kind(heading: str) -> str | None:
    if re.search(r"\bopen questions\b", heading, re.IGNORECASE):
        return "open-questions"
    if re.search(r"\bhonest limits?\b", heading, re.IGNORECASE):
        return "honest-limits"
    return None


def blocks(source: str) -> Iterator[Block]:
    lines = source.splitlines()
    first = 0
    if lines and lines[0].strip() == "---":
        first = lines.index("---", 1) + 1
    pending: list[str] = []
    start = first + 1
    section = None
    section_level = 0
    fence = ""
    for number, line in enumerate(lines[first:], first + 1):
        text = QUOTE_PREFIX.sub("", line)
        boundary = FENCE.match(text)
        if fence:
            if boundary and boundary[1].startswith(fence) and not boundary[2].strip():
                fence = ""
            continue
        heading = HEADING.match(line)
        stripped = text.strip()
        metadata = METADATA.match(line) or stripped == "Verification: `pending`"
        if not stripped or boundary or heading or metadata or ENTRY.match(text) or TASK_FIELD.match(line):
            if pending:
                yield Block(start, section, " ".join(pending))
                pending = []
        if boundary:
            fence = boundary[1]
        elif heading:
            if len(heading[1]) <= section_level:
                section, section_level = None, 0
            detected = section_kind(heading[2])
            if detected:
                section, section_level = detected, len(heading[1])
        elif stripped and not metadata:
            if not pending:
                start = number
            pending.append(stripped)
    if pending:
        yield Block(start, section, " ".join(pending))


def reference_bucket(references: list[str], nodes: dict[str, str]) -> str:
    known = [nodes[name] for name in references if name in nodes]
    if any(status not in TERMINAL_NODE_STATUSES for status in known):
        return "open-reference"
    if known:
        return "terminal-reference"
    return "unresolved-reference" if references else "no-reference"


def census(sources: dict[str, str]) -> dict:
    nodes = {}
    for path, source in sources.items():
        if path.startswith(TASKS):
            records, _ = parse_text(source)
            nodes.update({name: fields["Status"] for name, fields in records.items()
                          if "Status" in fields and "Children" not in fields})
    if not nodes:
        raise ValueError("could not find any leaf status records")

    findings = []
    section_files = {"open-questions": set(), "honest-limits": set()}
    count_by_file = Counter()
    for path, source in sources.items():
        local_id = Path(path).stem if path.startswith(TASKS) else None
        for block in blocks(source):
            reason = block.section
            if reason == "honest-limits" and local_id:
                reason = None
            if reason:
                section_files[reason].add(path)
            if EMPTY_ENTRY.sub("", block.text).casefold() in {"none", "n/a"}:
                continue
            if not reason and not NOTICE.search(block.text):
                continue
            names = FULL_NODE.findall(block.text)
            if local_id:
                names.extend(local_id + match for match in LOCAL_NODE.findall(block.text))
            references = list(dict.fromkeys(names))
            findings.append({
                "path": path, "line": block.line, "source": reason or "prose",
                "class": reference_bucket(references, nodes), "references": references,
                "text": block.text,
            })
            count_by_file[path] += 1
    return {
        "task_records": sum(path.startswith(TASKS) for path in sources),
        "decision_records": sum(path.startswith(DECISIONS) for path in sources),
        "known_leaves": len(nodes),
        "section_files": {kind: sorted(paths) for kind, paths in section_files.items()},
        "counts": dict(sorted(Counter(row["class"] for row in findings).items())),
        "counts_by_file": dict(sorted(count_by_file.items(), key=lambda row: (-row[1], row[0]))),
        "candidates": findings,
    }


def reviewed_entries(review: str, revision: str) -> Iterator[tuple[str, int, int]]:
    lines = review.splitlines()
    found = False
    for locator_line, line in enumerate(lines, 1):
        locator = REVIEW_SOURCE.fullmatch(line)
        if locator is None:
            continue
        found = True
        path, recorded_revision = locator.groups()
        if not revision.startswith(recorded_revision):
            raise ValueError(f"review line {locator_line} names revision {recorded_revision}, "
                             f"expected {revision[:12]}")

        index = locator_line
        while index < len(lines) and not lines[index].strip():
            index += 1
        if lines[index:index + 2] != [REVIEW_HEADER, REVIEW_SEPARATOR]:
            raise ValueError(f"missing review table after locator on line {locator_line}")
        index += 2
        if index == len(lines) or not lines[index].startswith("|"):
            raise ValueError(f"empty review table for {path}")
        while index < len(lines) and lines[index].startswith("|"):
            row = REVIEW_ROW.fullmatch(lines[index])
            if row is None:
                raise ValueError(f"malformed review row on line {index + 1}")
            start = int(row[1])
            end = int(row[2]) if row[2] else start
            if end < start:
                raise ValueError(f"reversed review range on line {index + 1}")
            yield path, start, end
            index += 1
    if not found:
        raise ValueError("review document contains no source locators")


def review_progress(result: dict, reviews: list[str], revision: str) -> dict:
    candidate_lines: dict[str, list[int]] = defaultdict(list)
    for row in result["candidates"]:
        candidate_lines[row["path"]].append(row["line"])
    candidates = {(path, line) for path, lines in candidate_lines.items() for line in lines}
    reviewed = set()
    for review in reviews:
        for path, start, end in reviewed_entries(review, revision):
            for endpoint in (start, end):
                if (path, endpoint) not in candidates:
                    raise ValueError(f"review locates no candidate at {path}:{endpoint}")
            for line in candidate_lines[path]:
                if start <= line <= end:
                    key = (path, line)
                    if key in reviewed:
                        raise ValueError(f"duplicate review for {path}:{line}")
                    reviewed.add(key)

    remaining = candidates - reviewed
    counts = Counter(path for path, _ in remaining)
    ordered = dict(sorted(counts.items(), key=lambda row: (-row[1], row[0])))
    next_candidate = None
    if ordered:
        path = next(iter(ordered))
        next_candidate = {"path": path, "line": min(line for member, line in remaining if member == path)}
    return {
        "reviewed": len(reviewed), "remaining": len(remaining),
        "remaining_by_file": ordered, "next": next_candidate,
    }


def load_review(path: str) -> str:
    location = (ROOT / path).resolve()
    if Path(path).is_absolute() or not location.is_relative_to(ROOT):
        raise ValueError(f"review file must be repository-relative: {path}")
    return location.read_text(encoding="utf-8")


def self_test() -> int:
    task = """# Fixture

## Task Tree

- ID: `FIXTURE.1`
  Status: `active`
  Verification: `pending`

- ID: `FIXTURE.2`
  Status: `done`

- ID: `FIXTURE.3`
  Status: `active`
  Children: `.3a`

## Open Questions

- `None.`
- What remains unfinished?
  Follow up in `.1`.
- The old item cites FIXTURE.2.
- Does FIXTURE.99 own this?
- This item names no leaf.
- A container alone cannot name a leaf. See FIXTURE.3.

## Review

The scratch residue still needs triage.

```text
The residue in a fenced example is ignored.
```

The finished check passed.

## Honest limits

This task paragraph can be recognized by the normal prose markers.
"""
    decision = """---
title: An unowned front-matter phrase is ignored
---

# Fixture decision

## Honest limits and scope

- This remains outside the supported input.

### A related item

- Recheck this in `FIXTURE.1` or `FIXTURE.2`.

## The next section

Unrelated text.
"""
    task_path = f"{TASKS}FIXTURE.md"
    decision_path = f"{DECISIONS}0000-fixture.md"
    result = census({task_path: task, decision_path: decision})
    candidates = result["candidates"]
    checks = {
        "the leaf domain excludes containers": result["known_leaves"] == 2,
        "both named sections are found": result["section_files"] == {
            "open-questions": [task_path], "honest-limits": [decision_path],
        },
        "a wrapped list item keeps its local leaf reference": (
            candidates[0]["references"] == ["FIXTURE.1"]
            and candidates[0]["class"] == "open-reference"
            and candidates[0]["line"] == 19
        ),
        "a terminal ID followed by punctuation is resolved": candidates[1]["class"] == "terminal-reference",
        "an unknown ID is distinct from a missing ID": [row["class"] for row in candidates[2:4]]
        == ["unresolved-reference", "no-reference"],
        "a known container is still unresolved as a leaf": candidates[4]["class"] == "unresolved-reference",
        "unfinished prose outside a section is included": candidates[5]["source"] == "prose",
        "the limit and its child section are included": [row["source"] for row in candidates[6:]]
        == ["honest-limits", "honest-limits"],
        "an open leaf wins over a terminal reference": candidates[-1]["class"] == "open-reference",
        "counts omit sentinels, fences, metadata and unrelated paragraphs": len(candidates) == 8,
        "quote paragraph boundaries are recognized": [block.text for block in blocks(
            "> A finding remains.\n>\n> A different note.\n")]
        == ["A finding remains.", "A different note."],
        "a goal and its evidence remain distinct": [block.text for block in blocks(
            "  Goal: First item.\n  Verification: Second item.\n")]
        == ["Goal: First item.", "Verification: Second item."],
        "record totals sort by frequency": list(result["counts_by_file"].items())
        == [(task_path, 6), (decision_path, 2)],
    }
    fixture_revision = "123456789" * 4 + "1234"
    ledger = f"Source `{task_path}` at `12345678`.\n\n{REVIEW_HEADER}\n{REVIEW_SEPARATOR}\n"
    ledger += "| 19 | Resolved | Fixture evidence. |\n"
    progress = review_progress(result, [ledger], fixture_revision)
    checks["reviewed candidates leave the next baseline line"] = (
        progress["reviewed"] == 1 and progress["remaining"] == 7
        and progress["next"] == {"path": task_path, "line": 21}
    )
    span = ledger.replace("| 19 |", "| 19-22 |")
    span_progress = review_progress(result, [span], fixture_revision)
    checks["a review range counts candidate lines and skips the gap"] = (
        span_progress["reviewed"] == 3 and span_progress["remaining"] == 5
        and span_progress["next"] == {"path": task_path, "line": 23}
    )
    for label, inputs in (
        ("duplicate reviews outside the first table are rejected", [ledger, ledger]),
        ("a different review revision is rejected", [ledger.replace("12345678", "11111111")]),
        ("an unknown review line is rejected", [ledger.replace("| 19 |", "| 20 |")]),
        ("a missing review header is rejected", [ledger.replace(REVIEW_HEADER, "")]),
        ("an empty review table is rejected", [ledger.rsplit("| 19 |", 1)[0]]),
        ("a reversed range is rejected", [span.replace("19-22", "22-19")]),
        ("a range endpoint must name a candidate", [span.replace("19-22", "19-20")]),
        ("an overlapping range counts as a duplicate", [span, ledger]),
    ):
        try:
            review_progress(result, inputs, fixture_revision)
        except ValueError:
            checks[label] = True
        else:
            checks[label] = False
    for label, passed in checks.items():
        print(f"{'PASS' if passed else 'FAIL'} {label}")
    passes = sum(checks.values())
    print(f"{passes}/{len(checks)} checks passed")
    return int(passes != len(checks))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--revision", default="HEAD", help="Git revision at which to read the records")
    parser.add_argument("--review-file", action="append", default=[], metavar="PATH",
                        help="compare the census with an authored repository-relative review table")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--json", action="store_true", help="include line-level candidates")
    mode.add_argument("--self-test", action="store_true", help="check constructed task and decision text")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    try:
        revision = git("rev-parse", "--verify", "--end-of-options", f"{args.revision}^{{commit}}").strip()
        result = census(documents(revision))
        if args.review_file:
            result["review"] = review_progress(result, [load_review(path) for path in args.review_file], revision)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"hanging-item-census: could not read records: {error}", file=sys.stderr)
        return 2
    result["revision"] = revision
    if args.json:
        print(json.dumps(result, indent=2))
    else:
        print(f"{revision[:12]}: {len(result['candidates'])} candidates across "
              f"{result['task_records']} task records and {result['decision_records']} decisions")
        print(f"Leaf status records: {result['known_leaves']}")
        for kind, paths in result["section_files"].items():
            print(f"Records with {kind} entries: {len(paths)}")
        for kind in BUCKETS:
            print(f"{kind:>21} {result['counts'].get(kind, 0):>5}")
        if args.review_file:
            review = result["review"]
            print(f"\nReview status: {review['reviewed']} reviewed, {review['remaining']} remaining")
            if next_candidate := review["next"]:
                print(f"Next candidate: {next_candidate['path']}:{next_candidate['line']}")
            counts_by_file = review["remaining_by_file"]
            print("\nRemaining candidates per record:")
        else:
            counts_by_file = result["counts_by_file"]
            print("\nCandidates per record:")
        for path, count in counts_by_file.items():
            print(f"{count:>5}  {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
