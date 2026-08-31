#!/usr/bin/env python3
"""A PUBLISHED UNIVERSAL THAT COULD HAVE BEEN AN ASSERTION — the population, in two kinds.

`CLAIM-SHAPE-SHADOW-RUN.1`. `POOL-INDEX-STALENESS.3` published, in a `src/` doc comment,
*"what tier 2 mints can never itself be a `Node::Constant`"*, argued from three of
`intern_gate`'s four foreign-id return paths. Every registered doctrine was green; none
reads a claim in prose (`DOCTRINE_ENFORCEMENT.md` §9). `.4` repaired it by making the
program **assert** it. The generalisation under test is that **a claim which can be an
assertion should never be a sentence**, and this instrument's job is only to nominate the
convertible ones.

THE SCOPE RULING COMES FIRST, BECAUSE *"A UNIVERSAL IN PROSE"* IS UNBOUNDED.

  IN SCOPE   a sentence carrying a declared UNIVERSAL MARKER **and** a CODE REFERENT — a
             backticked token with an identifier shape (`snake_case`, `Type::method`,
             `f()`, `CamelCase`, `*.rs`). Two corpora, each with its own denominator:
             `src/**/*.rs` doc comments (`///`, `//!`) and tracked `*.md` body prose.

  EXCLUDED, each for a stated reason rather than by oversight:

    · BARE `every` / `all`. Measured at HEAD: `every` alone matches 488 of 12,510 doc-comment
      lines and `only` 459 — the two highest-frequency universals in this repository's own
      register. Admitting them puts the cry-wolf rate below the instrument's resolution,
      which is `prose_interval_census.py`'s ruling on the indefinite article, one class over.
    · ORDERING claims — *"runs last"*, *"runs first"*. `PASS-ORDER-CLAIMS` already gates that
      class as a **join** against `src/gen/mod.rs`'s executed order, and a second mechanism
      for one job is what `feedback_full_factorization` forbids.
    · CLAIMS ABOUT MEASUREMENTS OR HISTORY — *"2 of 513"*, *"26 → 38"*. Facts about a run,
      not properties of a program; no assertion can hold one. The owning tree's Non-Goals
      rule them out, and they are probably the larger class.
    · FENCED code — an example is not a published claim; the same fence-awareness
      `check_markdown_tables.sh` and `check_book_link_targets.sh` already carry.
    · A MARKER WITH NO CODE REFERENT. It is counted and reported as a denominator rung, and
      it is not a fire: this experiment scopes claims an assertion could hold.

THE TWO POPULATIONS ARE SEPARATED FROM THE START, BECAUSE THEIR CEILINGS DIFFER.

  `cardinality`  a claim about the SIZE of a set — *the only*, *the sole*, *exactly one*,
                 *no other*. Derivable from the tree, so it is a JOIN and is gate-able:
                 `PASS-ORDER-CLAIMS` is the standing proof that this shape can be registered.
  `behavioural`  a claim about what the program DOES, always or never — *never returns*,
                 *cannot be*, *guaranteed*. Not derivable from source text at all; its
                 treatment is an assertion in the program, and a detector can only nominate.
  `unclassified` a fire that is NEITHER, reported and never forced into one of the two —
                 `0118`'s refusal to force a warning into five categories is the precedent.
                 Two reasons, each named: `both-families` and `ambiguous-marker`.

THE REFERENT SCOPE IS A SWEPT PARAMETER AND THE DEFAULT IS THE WIDER ONE. `--referent-scope
block` (default) looks for the identifier anywhere in the enclosing doc-comment run or prose
block; `sentence` looks only in the sentence carrying the marker. The default is wider
**because this experiment's disqualifier is the MISS** — the owning tree reads the matrix
miss-column first — and a tighter window trades cry-wolf down for misses up. Both are
measured rather than assumed; `--self-test` holds a case that flips between them.

FLOORS, AND THE MEMBERSHIP ONE IS THE PART THAT MATTERS. A count floor passes a predicate
whose membership is wrong (`prose_interval_census.py` shipped with that lesson: three
defects that nearly cancelled under a green count floor). This census pins **two** exemplars
at the landed revision `cafc711` — one per population — and requires each to contribute a
hit of its own class. A historical blob cannot move, so the pin is stable without needing a
no-rewrite rule over `src/`. Every floor exits **2**, never a verdict.

NOT A GATE. The exit code is instrument health (`0` reported, `2` a floor). Whether either
population earns a check is `CLAIM-SHAPE-SHADOW-RUN.3`'s ruling, against `.1`'s pre-written
deployment criterion, and the ruling needs the shadow rounds first.

Deterministic: no clock, no randomness, no network. Reads the repository and git; mutates
nothing (`DOCTRINE_ENFORCEMENT.md` §4). Paths are repository-root-relative.
"""

from __future__ import annotations

import argparse
import bisect
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# The two corpora. DERIVED from `git ls-files`, never listed, so a file added tomorrow is in
# the population the day it lands (`0033`).
RS_GLOB = "src/*.rs"
MD_GLOB = "*.md"

# THE MARKER VOCABULARY IS AUTHORITATIVE, NOT A SHADOW (`0033` test 1): no set in this
# repository enumerates *"a phrase that asserts a universal"*, so there is nothing this list
# can silently fall out of date against. It is closed, reviewed, and every entry is a phrase
# whose negation is a single counterexample — which is the property that makes the claim
# assertable in the first place.
CARDINALITY = re.compile(
    r"(?i)\b(the only|the sole|the single|one and only|exactly one|exactly (?:two|three|"
    r"four|five|[0-9][0-9,]*)|no other|nothing else|at most one|at least one|"
    r"the (?:one|1) place)\b")
BEHAVIOURAL = re.compile(
    r"(?i)\b(never|always|cannot|can not|can never|must never|must always|invariably|"
    r"impossible|guaranteed|in no case|under no circumstances)\b")
# Universality asserted without saying which kind. Kept in the trigger so the third bucket
# has a real population instead of being a theoretical slot.
AMBIGUOUS = re.compile(
    r"(?i)\b(by construction|unconditionally|without exception|in all cases|only ever)\b")

# A CODE REFERENT: a backticked token that looks like an identifier rather than like a
# record number or a document name. `snake_case`, `Type::method`, `f()`, `CamelCase`, a
# `*.rs` path. `` `0028` `` is a decision reference and is deliberately NOT one — admitting
# it would fire on every *"never generate-then-filter. See decision `0028`"* in the tree,
# which is a stylistic contrast and not a claim about a value. A work-unit id
# (`POOL-INDEX-STALENESS.2`) and a document name (`MEMORY.md`) are excluded by the same
# structure rather than by a second rule.
#
# THE SECOND ALTERNATIVE IS THE SINGLE-WORD TYPE NAME, and it was added on a measurement
# rather than on taste. The infix shapes above all need punctuation or a case change *inside*
# the token, so `Config`, `Slice`, `Concat` and `Node` — four of the identifiers the exemplar
# defect's own sentence names — were not referents at all. Widening costs **+81 fires
# (5,933 → 6,014, +1.4 %)** at HEAD and closes a miss class; this experiment's disqualifier
# is the MISS and cry-wolf is a cost, so the wider form wins, and the price is stated.
REFERENT = re.compile(
    r"`[^`\n]*?(?:[a-z0-9]_[a-z0-9]|::|\(\)|[a-z][A-Z]|\.rs\b)[^`\n]*?`"
    r"|`[A-Z][A-Za-z0-9]*[a-z][A-Za-z0-9]*`")

DOC_MARKER = re.compile(r"^(\s*)(///|//!)(.*)$")
BLANK = re.compile(r"^\s*$")
LIST_ITEM = re.compile(r"^\s*(?:[-*+]|[0-9]+[.)])\s")
HEADING = re.compile(r"^\s{0,3}#{1,6}\s")
TABLE_ROW = re.compile(r"^\s{0,3}\|")
FENCE = re.compile(r"^\s*(?:```|~~~)")
# A sentence terminator, then any closing MARKDOWN before the space. Without the second half
# a bolded sentence never splits, the whole block reads as one sentence, and the tighter
# referent scope silently becomes the looser one.
SENTENCE_SPLIT = re.compile(r"(?<=[.!?:])[*_`\"')\]]*\s+")

# THE MEMBERSHIP FLOOR'S MEMBERS, pinned at a LANDED revision so they cannot move. `cafc711`
# is `POOL-INDEX-STALENESS.3`, the commit that published the defect this tree exists for;
# `b1eb51e` repaired it, so the behavioural member is absent from HEAD by design. Swept
# parameters, so `--self-test` proves the floor live rather than inert.
FLOOR_REV = "cafc711"
FLOOR_MEMBERS: tuple[tuple[str, str], ...] = (
    # the defect that opened the tree — a behavioural universal, since repaired into an
    # `assert!` at `POOL-INDEX-STALENESS.4`
    ("src/gen/cone/terminals.rs", "behavioural"),
    # a cardinality claim over a derivable set — `the only skip_serializing_if in Config`,
    # which one grep resolves
    ("src/config.rs", "cardinality"),
)


class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2)."""


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True,
                          text=True).stdout


def tracked(glob: str) -> list[str]:
    return sorted(p for p in sh("git", "ls-files", glob).splitlines() if p)


def blob(rev: str, path: str) -> str:
    return sh("git", "show", f"{rev}:{path}")


# ------------------------------------------------------------------ block segmentation


def _block(lines: list[tuple[int, str]]) -> dict:
    """One block: its flattened text, its first line, and the offset→line index."""
    flat_parts: list[str] = []
    starts: list[int] = []
    nums: list[int] = []
    pos = 0
    for num, text in lines:
        starts.append(pos)
        nums.append(num)
        flat_parts.append(text)
        pos += len(text) + 1
    return {"line": lines[0][0], "text": " ".join(flat_parts),
            "starts": starts, "nums": nums, "lines": len(lines)}


def doc_blocks(text: str) -> list[dict]:
    """Runs of consecutive `///` / `//!` lines, marker stripped, flattened.

    Flattening is load-bearing rather than tidy: `pass_order_census.py` measured that a
    LINE-KEYED census misses defects hiding behind a line break, and the exemplar this
    instrument is floored on spans two lines (*"…can never itself be a `Node::Constant` —
    `make_width_adapter` interns only…"*).
    """
    out: list[dict] = []
    cur: list[tuple[int, str]] = []
    for i, line in enumerate(text.split("\n"), start=1):
        m = DOC_MARKER.match(line)
        if m:
            cur.append((i, m.group(3).strip()))
            continue
        if cur:
            out.append(_block(cur))
            cur = []
    if cur:
        out.append(_block(cur))
    return out


def prose_blocks(text: str) -> list[dict]:
    """Markdown prose blocks, fenced code removed.

    A block ends at a blank line and a new one begins at a list item, heading or table row.
    The list-item rule is the load-bearing half: without it adjacent bullets merge and a
    claim inherits a code referent from a neighbour it has nothing to do with.
    """
    out: list[dict] = []
    cur: list[tuple[int, str]] = []
    in_fence = False

    def flush() -> None:
        nonlocal cur
        if any(t.strip() for _, t in cur):
            out.append(_block(cur))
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
        cur.append((i, line.strip()))
    flush()
    return out


def line_of(block: dict, offset: int) -> int:
    """The source line carrying `offset` within the block's flattened text."""
    idx = bisect.bisect_right(block["starts"], offset) - 1
    return block["nums"][max(idx, 0)]


def sentences(block: dict) -> list[tuple[int, str]]:
    """`(offset, sentence)` for every sentence in the block's flattened text."""
    flat = block["text"]
    bounds = [0] + [m.end() for m in SENTENCE_SPLIT.finditer(flat)] + [len(flat)]
    return [(s, flat[s:e]) for s, e in zip(bounds, bounds[1:]) if flat[s:e].strip()]


# ------------------------------------------------------------------------ the predicate


def classify(sentence: str) -> tuple[str, list[str], str]:
    """`(verdict, markers, reason)` for one sentence carrying at least one marker."""
    card = [m.group(0).lower() for m in CARDINALITY.finditer(sentence)]
    beh = [m.group(0).lower() for m in BEHAVIOURAL.finditer(sentence)]
    amb = [m.group(0).lower() for m in AMBIGUOUS.finditer(sentence)]
    if card and beh:
        return "unclassified", card + beh, "both-families"
    if card:
        return "cardinality", card, ""
    if beh:
        return "behavioural", beh, ""
    return "unclassified", amb, "ambiguous-marker"


def hits_in(path: str, text: str, corpus: str, referent_scope: str) -> list[dict]:
    """Every marker-carrying sentence in one file, with its verdict."""
    blocks = doc_blocks(text) if corpus == "doc" else prose_blocks(text)
    found: list[dict] = []
    for blk in blocks:
        block_has_ref = bool(REFERENT.search(blk["text"]))
        for offset, sent in sentences(blk):
            if not (CARDINALITY.search(sent) or BEHAVIOURAL.search(sent)
                    or AMBIGUOUS.search(sent)):
                continue
            referent = block_has_ref if referent_scope == "block" \
                else bool(REFERENT.search(sent))
            verdict, markers, reason = classify(sent)
            found.append({
                "path": path,
                "corpus": corpus,
                "line": line_of(blk, offset),
                "sentence": " ".join(sent.split())[:220],
                "referent": referent,
                "verdict": verdict if referent else "no-referent",
                "reason": reason if referent else "no-code-referent",
                "markers": sorted(set(markers)),
            })
    return found


# ------------------------------------------------------------------- the range selector


def added_lines(rev_range: str) -> tuple[str, dict[str, set[int]]]:
    """`(tip, {path: {added line numbers}})` for a commit range.

    The file is read at the TIP and hits are filtered by line, rather than the extractor
    being run over a pile of `+` lines: a claim spanning two added lines must still form one
    sentence, and a claim whose code referent sits on an unchanged neighbouring line must
    still see it.
    """
    left, sep, right = rev_range.partition("..")
    tip = sh("git", "rev-parse", (right or left).strip()).strip()
    if not sep:
        rev_range = f"{tip}^..{tip}"
    diff = sh("git", "diff", "--unified=0", "--no-color", rev_range, "--",
              "src", "*.md")
    per: dict[str, set[int]] = {}
    path = ""
    for line in diff.split("\n"):
        if line.startswith("+++ b/"):
            path = line[6:]
            continue
        if line.startswith("@@"):
            m = re.search(r"\+([0-9]+)(?:,([0-9]+))?", line)
            if m and path:
                start = int(m.group(1))
                count = int(m.group(2) or 1)
                per.setdefault(path, set()).update(range(start, start + count))
    return tip, per


# ------------------------------------------------------------------------- the census


def census(referent_scope: str = "block", rev_range: str | None = None,
           floor_rev: str = FLOOR_REV,
           floor_members: tuple[tuple[str, str], ...] = FLOOR_MEMBERS,
           corpora: dict[str, list[tuple[str, str]]] | None = None) -> dict:
    """The denominator ladder, the three buckets, and every floor named."""
    if referent_scope not in ("block", "sentence"):
        raise Floor(f"unknown referent scope `{referent_scope}`")

    tip = None
    keep: dict[str, set[int]] | None = None
    if corpora is not None:
        files = corpora
    elif rev_range is not None:
        tip, keep = added_lines(rev_range)
        files = {"doc": [(p, blob(tip, p)) for p in sorted(keep)
                         if p.startswith("src/") and p.endswith(".rs")],
                 "prose": [(p, blob(tip, p)) for p in sorted(keep) if p.endswith(".md")]}
    else:
        files = {"doc": [(p, open(os.path.join(ROOT, p), encoding="utf-8").read())
                         for p in tracked(RS_GLOB)],
                 "prose": [(p, open(os.path.join(ROOT, p), encoding="utf-8").read())
                           for p in tracked(MD_GLOB)]}

    scanned = {"doc": {"files": 0, "lines": 0, "sentences": 0},
               "prose": {"files": 0, "lines": 0, "sentences": 0}}
    rows: list[dict] = []
    for corpus, members in files.items():
        for path, text in members:
            blocks = doc_blocks(text) if corpus == "doc" else prose_blocks(text)
            scanned[corpus]["files"] += 1
            scanned[corpus]["lines"] += sum(b["lines"] for b in blocks)
            scanned[corpus]["sentences"] += sum(len(sentences(b)) for b in blocks)
            for hit in hits_in(path, text, corpus, referent_scope):
                if keep is not None and hit["line"] not in keep.get(path, set()):
                    continue
                rows.append(hit)

    # THE FLOORS, AND WHICH SCAN THEY BELONG TO. Over the WORKING TREE a corpus that comes
    # back empty is a broken extractor and nothing else — the acceptance names the
    # doc-comment case explicitly, and it reads exactly like a repository that publishes no
    # claims. Over a RANGE the same zero is a fact about the commit: a docs-only commit
    # touches no `src/` file, and this repository's `TASK-TREE-OWNERSHIP` doctrine makes
    # docs-only the *ordinary* shape. Shipped without that distinction at `.1` and it fired
    # on the census's own first real use (`.1a`); the whole-tree floors are unchanged.
    if corpora is None and rev_range is None:
        if not scanned["doc"]["lines"]:
            raise Floor("ZERO `src/` doc-comment lines scanned — the doc-comment extractor "
                        "is broken, so every count below is vacuous")
        if not scanned["prose"]["lines"]:
            raise Floor("ZERO markdown prose lines scanned — the prose extractor is broken")
    # THE RANGE'S OWN FLOOR IS THE CONJUNCTION, because that is the only zero a range cannot
    # legitimately produce: every commit in this repository changes at least one tracked
    # `src/` or `*.md` file, so both corpora empty means the diff selector matched nothing
    # or the revision is wrong — never that the round published nothing.
    if corpora is None and rev_range is not None \
            and not (scanned["doc"]["files"] or scanned["prose"]["files"]):
        raise Floor(f"range `{rev_range}` selects NO `src/` or `*.md` file at all — the "
                    "diff selector matched nothing or the revision is wrong; this is not a "
                    "round that published nothing")
    if corpora is None and rev_range is None and not rows:
        raise Floor("ZERO marker-carrying sentences over a non-empty corpus — the marker "
                    "vocabulary matched nothing, which reads exactly like a clean "
                    "repository (`TOOLBOX.md` §7's saturated-instrument trap, inverted)")

    fires = [r for r in rows if r["referent"]]
    buckets = {"cardinality": 0, "behavioural": 0, "unclassified": 0}
    # PER CORPUS AS WELL AS IN TOTAL, because the two have separate denominators and a
    # single total silently reports the larger one. `src/` doc comments are 6,702 sentences
    # against markdown's 134,720, so a combined percentage is a fact about the markdown.
    split = {c: dict(buckets, marker=0, no_referent=0, fires=0) for c in ("doc", "prose")}
    for r in rows:
        cell = split[r["corpus"]]
        cell["marker"] += 1
        if not r["referent"]:
            cell["no_referent"] += 1
            continue
        cell["fires"] += 1
        cell[r["verdict"]] += 1
        buckets[r["verdict"]] += 1

    # F2 — THE MEMBERSHIP FLOOR. Pinned historical blobs, one per population, each required
    # to contribute a hit OF ITS OWN CLASS. A count floor cannot see a predicate whose
    # membership is wrong; this one can, and it is what `prose_interval_census.py` shipped
    # after `.0`'s count floor stayed green over three defects that nearly cancelled.
    for path, want in floor_members:
        got = [h for h in hits_in(path, blob(floor_rev, path), "doc", referent_scope)
               if h["verdict"] == want]
        if not got:
            raise Floor(f"pinned floor member contributes NO `{want}` hit: "
                        f"{floor_rev}:{path} — the predicate's membership is wrong even if "
                        "its counts look right")

    return {
        "referent_scope": referent_scope,
        "range": rev_range,
        "tip": tip,
        "scanned": scanned,
        "marker_sentences": len(rows),
        "no_referent": len(rows) - len(fires),
        "fires": len(fires),
        "per_corpus": split,
        "cardinality": buckets["cardinality"],
        "behavioural": buckets["behavioural"],
        "unclassified": buckets["unclassified"],
        "rows": fires,
        "all_rows": rows,
    }


def report(res: dict, show: int) -> None:
    s = res["scanned"]
    where = f"range `{res['range']}` @ {res['tip'][:9]}" if res["range"] else "working tree"
    print(f"claim-shape: {where}; referent scope `{res['referent_scope']}`")
    print()
    print("== THE DENOMINATOR LADDER == every count states what it is a fraction of")
    for corpus, unit in (("doc", "`src/` doc-comment lines"), ("prose", "markdown prose lines")):
        c = s[corpus]
        print(f"  {unit:<28} {c['lines']:>7}  in {c['files']:>4} file(s), "
              f"{c['sentences']:>7} sentence(s)")
    total_sent = s["doc"]["sentences"] + s["prose"]["sentences"]
    n = res["marker_sentences"]
    pct = (100.0 * n / total_sent) if total_sent else 0.0
    print(f"  sentences carrying a marker  {n:>7}  / {total_sent} ({pct:.2f} %)")
    print(f"  …of which name NO code referent {res['no_referent']:>4}  "
          "(counted, not a fire — see the scope ruling)")
    print(f"  ⇒ FIRES                      {res['fires']:>7}")
    print()

    print("== THE TWO POPULATIONS, SEPARATED == they have different ceilings")
    f = res["fires"] or 1
    for name, note in (
        ("cardinality", "a JOIN over a derivable set — gate-able (`PASS-ORDER-CLAIMS`)"),
        ("behavioural", "not derivable from source text — ASSERTABLE, never gate-able"),
        ("unclassified", "neither; reported, never forced into one of the two"),
    ):
        print(f"  {name:<14} {res[name]:>5} / {res['fires']}  "
              f"({100.0 * res[name] / f:5.1f} %)   {note}")
    print()
    print("== AND PER CORPUS == a combined percentage is a fact about the larger corpus")
    print(f"  {'corpus':<8} {'marker':>7} {'no-ref':>7} {'fires':>7} {'card':>7} "
          f"{'behav':>7} {'unclass':>8}")
    for corpus, label in (("doc", "src/"), ("prose", "*.md")):
        c = res["per_corpus"][corpus]
        print(f"  {label:<8} {c['marker']:>7} {c['no_referent']:>7} {c['fires']:>7} "
              f"{c['cardinality']:>7} {c['behavioural']:>7} {c['unclassified']:>8}")
    print()

    if res["fires"] and len([b for b in ("cardinality", "behavioural", "unclassified")
                             if res[b]]) == 1:
        print("VACUOUS: every fire landed in ONE bucket, so this run separates nothing. "
              "Report it as vacuous, never as clean.")
        print()

    rows = sorted(res["rows"], key=lambda r: (r["corpus"], r["path"], r["line"]))
    print(f"== EVERY FIRE == ({len(rows)} row(s)"
          f"{f'; first {show} shown, use --json for all' if len(rows) > show else ''})")
    for r in rows[:show]:
        tag = r["verdict"][:4].upper()
        why = f" [{r['reason']}]" if r["reason"] else ""
        print(f"  {tag}  {r['path']}:{r['line']}  {{{','.join(r['markers'])}}}{why}")
        print(f"        {r['sentence']}")
    print()
    print("NOT A GATE: the exit code is instrument health. Whether either population earns "
          "a check is `CLAIM-SHAPE-SHADOW-RUN.3`'s ruling, against `.1`'s pre-written "
          "criterion.")


# --------------------------------------------------------------------------- the control


def self_test() -> int:
    """Rung-R1 rows: constructed text and in-process rebinding, so no file is mutated and
    `negative_control.sh`'s *the mutation never landed* (exit 9) cannot occur (`0047`)."""
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    def one(text: str, corpus: str = "doc", scope: str = "block") -> list[dict]:
        body = text if corpus == "prose" else \
            "\n".join(f"/// {ln}" for ln in text.split("\n"))
        return hits_in("t.rs" if corpus == "doc" else "t.md", body, corpus, scope)

    # S0 — THE REAL REPOSITORY FIRST (`TOOLBOX.md` §7's saturated-instrument trap): if the
    # live run already trips a floor, no row below discriminates anything.
    try:
        live = census()
        row("S0", live["fires"] > 0, "the live repository clears every floor")
    except Floor as exc:
        live = None
        row("S0", False, f"the live repository trips a floor: {exc}")

    # S1 — THE EXEMPLAR THIS TREE EXISTS FOR, at its landed revision, in the real file.
    # A behavioural universal, spanning a line break, in a `src/` doc comment.
    real = [h for h in hits_in("src/gen/cone/terminals.rs",
                               blob(FLOOR_REV, "src/gen/cone/terminals.rs"), "doc", "block")
            if "can never itself be" in h["sentence"]]
    row("S1", len(real) == 1 and real[0]["verdict"] == "behavioural",
        f"LIVE `{FLOOR_REV}` — `POOL-INDEX-STALENESS.3`'s defect FIRES as `behavioural`")

    # S1b — and it is gone from HEAD, because `.4` replaced the sentence with an `assert!`.
    # The repair is what this instrument nominates, so its absence is the outcome measured.
    head = [h for h in hits_in("src/gen/cone/terminals.rs",
                               blob("HEAD", "src/gen/cone/terminals.rs"), "doc", "block")
            if "can never itself be" in h["sentence"]]
    row("S1b", not head, "…and is ABSENT at HEAD — `.4` converted it into an assertion")

    # S2 — THE LINE BREAK IS LOAD-BEARING. The exemplar's marker and its subject sit on two
    # source lines; a line-keyed predicate misses it (`pass_order_census.py` `.3a`).
    two_line = "what tier 2 mints can never\nitself be a `Node::Constant` today"
    row("S2", len(one(two_line)) == 1,
        "a claim spanning two doc-comment lines is ONE sentence (flattening is live)")

    # S3 — DELETE THE SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9): the same sentence with the
    # universal removed must yield nothing. A predicate that still reports is matching
    # sentences, not claims.
    row("S3", not one("what tier 2 mints is sometimes a `Node::Constant` today"),
        "subject deleted (an identifier, no universal) ⇒ no hit")

    # S4 — and with the identifier removed it is a marker with NO REFERENT: counted on the
    # ladder, never a fire. The two halves of the predicate are separately live.
    s4 = one("what tier 2 mints can never itself be a constant today")
    row("S4", len(s4) == 1 and not s4[0]["referent"] and s4[0]["reason"] == "no-code-referent",
        "a universal with no code referent ⇒ counted, NOT a fire")

    # S5 — THE FAMILY SPLIT, both directions, on sentences differing only in their marker.
    s5a = one("`Config` exposes the only `skip_serializing_if` in the struct.")
    s5b = one("`Config` can never expose a `skip_serializing_if` in the struct.")
    row("S5", len(s5a) == 1 and s5a[0]["verdict"] == "cardinality",
        "a set-size marker ⇒ `cardinality`")
    row("S5b", len(s5b) == 1 and s5b[0]["verdict"] == "behavioural",
        "the same subject with a behaviour marker ⇒ `behavioural`")

    # S6 — THE THIRD BUCKET IS REAL, with both of its reasons, and neither is forced.
    s6a = one("`intern_gate` never returns the only `NodeId` it made.")
    s6b = one("`intern_gate` is correct by construction for `Slice` inputs.")
    row("S6", len(s6a) == 1 and s6a[0]["verdict"] == "unclassified"
        and s6a[0]["reason"] == "both-families",
        "both families in one sentence ⇒ `unclassified`, reason `both-families`")
    row("S6b", len(s6b) == 1 and s6b[0]["verdict"] == "unclassified"
        and s6b[0]["reason"] == "ambiguous-marker",
        "an ambiguous absolute ⇒ `unclassified`, reason `ambiguous-marker`")

    # S7 — THE EXCLUSIONS ARE LIVE, each measured rather than asserted. Bare `every` and
    # `only` are the two highest-frequency universals in this register; a record reference
    # is not a code referent.
    row("S7", not one("every `pick_gate` call is seeded and only `ChaCha8` is used"),
        "bare `every` / `only` are excluded ⇒ no hit")
    s7b = one("rules-first; never generate-then-filter. See decision `0028`.")
    row("S7b", len(s7b) == 1 and not s7b[0]["referent"],
        "a record reference is NOT a code referent ⇒ counted, not a fire")
    # S7c — the other two non-referents, by the SAME structure rather than by a second
    # rule: a work-unit id and a document name. Without this the tree's own vocabulary
    # would make almost every prose sentence a fire.
    row("S7c", not any(h["referent"] for h in
                       one("`POOL-INDEX-STALENESS.2` is never revised, per `MEMORY.md`.")),
        "a work-unit id and a document name are NOT code referents")
    # S7d — and the single-word TYPE NAME is, which is the widening this census measured
    # (+81 fires at HEAD) rather than assumed. Four of the exemplar's own identifiers —
    # `Config`, `Slice`, `Concat`, `Node` — have no infix punctuation or case change.
    row("S7d", one("A `Slice` can never be folded here.")[0]["referent"],
        "a single-word type name IS a code referent (the measured widening)")

    # S8 — REFERENT SCOPE IS LOAD-BEARING and the default is the wider one, because the
    # owning tree's disqualifier is the MISS. Same block, two verdicts.
    split = "The pool can never hold a folded entry.\nThat is what `intern_gate` guarantees."
    row("S8", bool(one(split, scope="block")[0]["referent"])
        and not one(split, scope="sentence")[0]["referent"],
        "block scope FIRES / sentence scope does not, on one claim whose subject is next door")

    # S9 — FENCE AWARENESS, both ways: an example is not a published claim.
    fenced = "```\n`intern_gate` can never return a folded `NodeId`.\n```"
    row("S9", not one(fenced, corpus="prose")
        and len(one("`intern_gate` can never return a folded `NodeId`.",
                    corpus="prose")) == 1,
        "a universal inside a fence is an example ⇒ excluded; unfenced ⇒ counted")

    # S10 — LIST ITEMS MUST NOT MERGE, or a claim inherits a referent from a neighbour it
    # has nothing to do with. Proved live by neutering the rule in-process.
    bullets = ("- The adapter can never be a constant.\n"
               "- `make_width_adapter` interns `Slice` only.")
    row("S10", not one(bullets, corpus="prose")[0]["referent"],
        "adjacent list items are separate blocks ⇒ no referent is inherited")
    real_li = LIST_ITEM
    try:
        globals()["LIST_ITEM"] = re.compile(r"^(?!)")          # matches nothing
        row("S10b", bool(one(bullets, corpus="prose")[0]["referent"]),
            "with list splitting neutered the SAME text inherits one — the rule is live")
    finally:
        globals()["LIST_ITEM"] = real_li

    # F1..F4 — every floor, each by name, at exit 2 rather than a verdict.
    ONE = {"doc": [("a.rs", "/// `intern_gate` can never fold a `NodeId`.")], "prose": []}
    for rid, kwargs, why in (
        ("F1", {"referent_scope": "nonsense", "corpora": ONE}, "an unknown referent scope"),
        # A REAL file at the pinned revision with a REAL class it contributes none of
        # (measured: `terminals.rs` @ `cafc711` is 9 `behavioural`, 0 `cardinality`), so
        # the row discriminates the CLASS comparison and not merely file presence — which
        # `F3` already covers.
        ("F2", {"corpora": ONE,
                "floor_members": (("src/gen/cone/terminals.rs", "cardinality"),)},
         "a pinned member contributing no hit of its class"),
        ("F3", {"corpora": ONE, "floor_members": (("src/nope.rs", "behavioural"),)},
         "a pinned member that does not exist at the revision"),
    ):
        try:
            census(**kwargs)
            row(rid, False, f"{why} ⇒ floor did NOT fire")
        except (Floor, subprocess.CalledProcessError):
            row(rid, True, f"{why} ⇒ floor fires")

    # F1b — the doc-comment floor the acceptance names, reached through the real code path
    # rather than through the `corpora` seam, so the clause that guards it is the live one.
    real_rs = RS_GLOB
    try:
        globals()["RS_GLOB"] = "src/no-such-file-*.rs"
        census()
        row("F1b", False, "zero doc-comment lines ⇒ floor did NOT fire")
    except Floor as exc:
        row("F1b", "doc-comment lines" in str(exc),
            "zero `src/` doc-comment lines ⇒ floor fires by name")
    finally:
        globals()["RS_GLOB"] = real_rs

    # F2b — and the membership floor is PROVED LIVE rather than inert: the same input with
    # the right class passes. A floor that fires on everything is not a floor.
    try:
        census(corpora=ONE, floor_members=(("src/gen/cone/terminals.rs", "behavioural"),))
        row("F2b", True, "a pinned member that DOES contribute ⇒ no floor (the pin is live)")
    except Floor as exc:
        row("F2b", False, f"a satisfied floor member still fired: {exc}")

    # F5 — THE DEFECT `.1a` REPAIRED, replayed against the commit that produced it. `2b14f74`
    # is `.1` itself: docs-only, so the doc corpus is legitimately empty, and the whole-tree
    # floor fired on the census's own first real use. A range must report that zero, and the
    # `*.md` half must still be populated.
    try:
        r = census(rev_range="2b14f74")
        row("F5", r["scanned"]["doc"]["lines"] == 0 and r["scanned"]["prose"]["files"] > 0,
            "a docs-only range reports a ZERO doc corpus rather than tripping a floor")
    except Floor as exc:
        row("F5", False, f"a docs-only range still trips a floor: {exc}")

    # F5b — and the range's OWN floor, the conjunction, is live: a range selecting neither
    # corpus is the diff selector matching nothing, which is exit 2.
    real_rs2, real_md2 = RS_GLOB, MD_GLOB
    try:
        globals()["RS_GLOB"] = "src/no-such-*.rs"
        globals()["MD_GLOB"] = "no-such-*.md"
        # the range path derives its files from the diff, so neuter that instead
        real_added = added_lines
        globals()["added_lines"] = lambda rng: ("0" * 40, {})
        try:
            census(rev_range="2b14f74")
            row("F5b", False, "a range selecting NO file ⇒ floor did NOT fire")
        except Floor as exc:
            row("F5b", "selects NO" in str(exc),
                "a range selecting NO file at all ⇒ floor fires by name")
        finally:
            globals()["added_lines"] = real_added
    finally:
        globals()["RS_GLOB"], globals()["MD_GLOB"] = real_rs2, real_md2

    # F4 — the PROSE half of the ladder, reached through the real code path for the same
    # reason `F1b` is: a corpus that goes empty must refuse, and the `corpora=` seam is a
    # test fixture rather than the product. Deliberately NOT tested through that seam —
    # measured while writing this row, the seam's own path reports a clean zero, which is
    # exactly the comfortable number a floor exists to prevent, and it is unreachable from
    # the CLI.
    real_md = MD_GLOB
    try:
        globals()["MD_GLOB"] = "no-such-file-*.md"
        census()
        row("F4", False, "zero markdown prose lines ⇒ floor did NOT fire")
    except Floor as exc:
        row("F4", "prose lines" in str(exc),
            "zero markdown prose lines ⇒ floor fires by name")
    finally:
        globals()["MD_GLOB"] = real_md

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<5} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"claim-shape --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--range", metavar="REV-RANGE",
                    help="score only lines ADDED in this range (a shadow round); "
                         "a bare REV means REV^..REV")
    ap.add_argument("--referent-scope", choices=("block", "sentence"), default="block",
                    help="where the code referent may sit (default: block — the wider "
                         "window, because a MISS is this experiment's disqualifier)")
    ap.add_argument("--show", type=int, default=60, metavar="N",
                    help="how many fires to print (default 60; --json prints all)")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        res = census(referent_scope=args.referent_scope, rev_range=args.range)
    except Floor as exc:
        print(f"claim-shape: FLOOR: {exc}", file=sys.stderr)
        return 2

    if args.json:
        import json
        print(json.dumps(res, indent=2, sort_keys=True))
    else:
        report(res, args.show)
    return 0


if __name__ == "__main__":
    sys.exit(main())
