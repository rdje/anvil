#!/usr/bin/env python3
"""What is `README.md` MADE OF, and which of its blocks is a richer canonical source already carrying?

`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` *Choose the storage topology from the information role*
rule 5 says content already present in a richer canonical source is **proved duplicate, then
removed with a link** — two acts, in that order. This instrument performs the first act for
`README.md`, which sits **0.56 of its own measured transaction quantum** below a ceiling that
`README-GROWTH` *and* `LIVE-DOC-CONTAINMENT` both gate on every commit. The ruling and the
removal are `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.38`.

WHY A SECOND RESIDUE PROBE AND NOT A `--subject` ON THE FIRST. `roadmap_section_residue_probe.py`
floors unless the subject declares a `(done)` phase section, and its classifier reads phase
headings — a landing page has neither. The SUBJECT is new, so the instrument is new and the two
shared primitives are imported rather than re-written (`feedback_full_factorization`).

THREE LEGS, NEVER SUMMED
------------------------
**COMPOSITION** — every `##` section and, inside it, every `###` block, with its three axes and
its share. **Partition-floored at both levels**: the preamble plus the sections must reproduce
the file byte for byte, and a section's own blocks must reproduce the section, so a block the
splitter drops cannot hide inside a comfortable percentage.

**CLASS, DERIVED FROM THE BLOCK'S OWN LINES** — never from a list of headings kept here. Three
verdicts, and they are the three things this ruling has to tell apart:

  * `inventory`  — half or more of its content lines name a path `git ls-files` resolves. This
                   is `README_POLICY.md`'s *"Exhaustive file/API/sample inventories"* row,
                   whose canonical home is *"generated indexes or dedicated references"*.
  * `navigation` — half or more of its content lines are GFM table rows carrying a markdown
                   link. This is the canonical-navigation contract the policy KEEPS in this
                   file: deleting a row here does not route content, it deletes a route.
  * `prose`      — everything else: the landing page's own authored text.

**LINK CUSTODY** — for every markdown target in the subject that resolves to a tracked path, how
many OTHER tracked files link to it. A target with **zero** other custodians is one this file is
the sole route to, so removing its line trades a size breach for the class `-3.9` owns. The leg
exists because a residue percentage is structurally blind to it: reachability is a property of
the link graph and of no word.

WHAT A LOW RESIDUE DOES NOT LICENSE
-----------------------------------
`-2.27` read **0.0 % residue** over `docs/TASK_TREE.md`'s index rows and the table still carried
unique content — the ORDER, a property of the sequence and of no word. This file's equivalents
are the *sequence* of the quick start, the *selection* of which documents are status authority,
and the fenced `enum:doctrine-ids` list `ENUMERATION-PARITY` holds. **This instrument sizes a
candidate; it does not rule on one.**

NOT A GATE. The exit code is instrument health: a block that is 100 % duplicate prints at **0**,
and a tripped floor is **2**. Deterministic, read-only, path-agnostic (§4).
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
# (`feedback_full_factorization`). Both primitives are imported.
from changes_recoverability_probe import words  # noqa: E402
from last_updated_field_recoverability_probe import anatomy  # noqa: E402

SUBJECT = "README.md"
SECTION_RE = re.compile(r"^## (.+)$")
BLOCK_RE = re.compile(r"^### (.+)$")
MD_LINK_RE = re.compile(r"\[[^\]]*\]\(([^)\s]+)\)")
TABLE_ROW_RE = re.compile(r"^\s*\|.*\|\s*$")
# A path-shaped token: at least one `/`, a directory-or-file tail, no scheme and no anchor.
PATH_TOKEN_RE = re.compile(r"[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_.*-]+)+")

LAYERS = ("none", "linked", "+routed", "+book", "tracked")

EXIT_OK, EXIT_FLOOR = 0, 2


class Floor(Exception):
    """A floor tripped: the instrument is broken and its numbers mean nothing."""


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def read(rel: str) -> str:
    with open(os.path.join(ROOT, rel), encoding="utf-8", errors="replace") as fh:
        return fh.read()


def tracked() -> list[str]:
    return [p for p in sh("git", "ls-files").splitlines() if p]


def split_on(text: str, pattern: re.Pattern) -> tuple[str, list[tuple[str, str]]]:
    """(preamble, [(heading, body-including-heading)]) — a PARTITION of the input.

    Returned as a partition rather than as a lookup so the caller can floor on it: the
    preamble plus every part must reproduce the input byte for byte. A splitter that
    silently drops a part would otherwise shrink the denominator of every percentage below
    it, which is the one failure a residue report cannot show on its face.
    """
    lines = text.split("\n")
    starts = [i for i, l in enumerate(lines) if pattern.match(l)]
    if not starts:
        return text, []
    preamble = "\n".join(lines[: starts[0]])
    bounds = starts + [len(lines)]
    out = []
    for a, b in zip(starts, bounds[1:]):
        out.append((pattern.match(lines[a]).group(1).strip(), "\n".join(lines[a:b])))
    return preamble, out


def rebuild(preamble: str, parts: list[tuple[str, str]]) -> str:
    return "\n".join([preamble] + [b for _, b in parts]) if parts else preamble


def measure(body: str) -> dict:
    lines = body.split("\n")
    return {"bytes": len(body.encode()), "lines": len(lines),
            "max_line_bytes": max((len(l.encode()) for l in lines), default=0)}


def resolves(token: str, paths: set[str], dirs: set[str]) -> bool:
    """Does this token name something `git ls-files` knows about?

    A trailing glob or a directory both count: `src/ir/*.rs` and `docs/tasks` are as much a
    repository path as `src/main.rs` is, and an inventory built of directories is still an
    inventory.
    """
    t = token.rstrip("/")
    if t in paths or t in dirs:
        return True
    if "*" in t:
        head = t.split("*", 1)[0].rstrip("/")
        return bool(head) and (head in dirs or any(p.startswith(head) for p in paths))
    return False


def classify(body: str, paths: set[str], dirs: set[str]) -> tuple[str, dict]:
    """Derived from the block's OWN content lines — never from a list of headings here."""
    content = [l for l in body.split("\n")[1:] if l.strip()]
    if not content:
        return "prose", {"content_lines": 0, "path_lines": 0, "link_row_lines": 0}
    path_lines = sum(1 for l in content
                     if any(resolves(t, paths, dirs) for t in PATH_TOKEN_RE.findall(l)))
    link_rows = sum(1 for l in content if TABLE_ROW_RE.match(l) and MD_LINK_RE.search(l))
    shape = {"content_lines": len(content), "path_lines": path_lines,
             "link_row_lines": link_rows}
    if path_lines * 2 >= len(content):
        return "inventory", shape
    if link_rows * 2 >= len(content):
        return "navigation", shape
    return "prose", shape


def link_targets(body: str, paths: set[str], dirs: set[str], rel: str = "") -> list[str]:
    """The tracked paths a body links to — the block's OWN declared pointers.

    Read from the block rather than from a mapping table here, so a block that names a
    different home tomorrow is measured against that home without an edit (`0033`: the block
    is the authority for what it points at).

    RESOLVED AGAINST `base`, THE SUBJECT'S OWN DIRECTORY. Delegated to `resolved_links` so
    there is ONE resolver and not two: the root-relative comparison was already wrong once, in
    the custody leg, and it was wrong here too — silently, and only for a subject that does not
    sit at the repository root. Run over `docs/TASK_TREE.md` the `linked` rung read **identical
    to `none` on all 17 blocks**, which reads as *"nothing is duplicated"* and is in fact
    *"no link resolved"*. A subject at the root cannot show the defect, which is why the first
    run of this probe did not.
    """
    return sorted(resolved_links(rel, body, paths, dirs))


def corpus_words(paths: list[str]) -> set[str]:
    out: set[str] = set()
    for p in paths:
        try:
            out |= words(read(p))
        except OSError:
            continue
    return out


def routed_homes(subject_text: str, paths: set[str], dirs: set[str],
                 rel: str = "") -> list[str]:
    """The destinations the subject's own routing table names.

    `README.md`'s *Where content goes* table IS the contract for where each content kind
    belongs, so the corpus is read out of it rather than listed here. Every link in a table
    row's SECOND cell is a declared canonical home.
    """
    out: set[str] = set()
    for line in subject_text.split("\n"):
        if not TABLE_ROW_RE.match(line):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) < 2:
            continue
        out |= resolved_links(rel, cells[-1], paths, dirs)
    return sorted(out)


def build_corpora(block_linked: list[str], routed: list[str], book: list[str],
                  everything: list[str]) -> dict[str, list[str]]:
    """The five widening corpora, each a superset of the one before it BY CONSTRUCTION.

    THE SUBJECT IS EXCLUDED FROM EVERY ONE OF THEM. A surface that covers itself makes the
    residue 0 by construction, so `README.md` never appears below, and `--self-test` row `E1`
    proves the exclusion is live rather than assumed by putting the subject back and requiring
    the residue to collapse to zero.
    """
    a = sorted(set(block_linked))
    b = sorted(set(a) | set(routed))
    c = sorted(set(b) | set(book))
    return {"none": [], "linked": a, "+routed": b, "+book": c, "tracked": everything}


def resolved_links(rel: str, text: str, paths: set[str], dirs: set[str]) -> set[str]:
    """Every markdown target in `text`, as a repo-root-relative path.

    RESOLVED AGAINST THE LINKING FILE'S OWN DIRECTORY, which is the whole correctness of this
    leg: `docs/TASK_TREE_INDEX.md` routes to a task file as `tasks/<TREE>.md`, so a predicate
    that compares the root-relative string finds no custodian and reports a **sole route** that
    is not one. Measured while building this instrument — the naive form named 34 of them, all
    of which `docs/TASK_TREE_INDEX.md` in fact routes to.
    """
    base = os.path.dirname(rel)
    out: set[str] = set()
    for raw in MD_LINK_RE.findall(text):
        t = raw.split("#", 1)[0].strip().rstrip("/")
        if not t or "://" in t or t.startswith("mailto:"):
            continue
        t = os.path.normpath(os.path.join(base, t)) if base else os.path.normpath(t)
        if t in paths:
            out.add(t)
        elif t in dirs:
            out.update(p for p in paths if p.startswith(t + "/"))
    return out


def custody(subject_text: str, subject: str, all_tracked: list[str],
            paths: set[str], dirs: set[str]) -> list[dict]:
    """For every tracked target this file links to, how many OTHER tracked files link to it."""
    targets = link_targets(subject_text, paths, dirs, subject)
    holders_of: dict[str, list[str]] = {}
    for p in all_tracked:
        if p == subject or not p.endswith(".md"):
            continue
        try:
            text = read(p)
        except OSError:
            continue
        for t in resolved_links(p, text, paths, dirs):
            holders_of.setdefault(t, []).append(p)
    rows = []
    for t in targets:
        holders = sorted(holders_of.get(t, []))
        rows.append({"target": t, "other_custodians": len(holders),
                     "sole_route": not holders, "holders": holders[:4]})
    return rows


def profile(subject: str = SUBJECT) -> dict:
    text = read(subject)
    all_tracked = tracked()
    if not all_tracked:
        raise Floor("git ls-files returned nothing — not a repository checkout?")
    paths = set(all_tracked)
    dirs = {os.path.dirname(p) for p in all_tracked}
    dirs |= {d for p in all_tracked for d in _ancestors(p)}
    dirs.discard("")

    preamble, sections = split_on(text, SECTION_RE)
    if not sections:
        raise Floor(f"{subject} yielded 0 top-level sections — the splitter is broken")
    if rebuild(preamble, sections) != text:
        raise Floor(f"{subject}'s sections do not reproduce the file — the split is lossy")

    routed = routed_homes(text, paths, dirs, subject)
    book = [p for p in all_tracked if p.startswith("book/src/") and p.endswith(".md")]
    everything = [p for p in all_tracked
                  if p != subject and p.endswith((".md", ".rs", ".py", ".sh", ".json", ".toml"))]

    rows = []
    for heading, body in sections:
        sub_pre, blocks = split_on(body, BLOCK_RE)
        if blocks and rebuild(sub_pre, blocks) != body:
            raise Floor(f"section {heading!r} does not reproduce from its blocks — lossy split")
        units = [(heading, body, None)] if not blocks else \
            ([(heading, sub_pre, "(lead)")] if sub_pre.strip() else []) + \
            [(heading, b, h) for h, b in blocks]
        for sec_head, unit_body, block_head in units:
            rows.append(_row(sec_head, block_head, unit_body, paths, dirs,
                             routed, book, everything, subject))
    return {"subject": subject, "file": measure(text),
            "preamble_bytes": len(preamble.encode()),
            "routed_homes": routed, "blocks": rows,
            "custody": custody(text, subject, all_tracked, paths, dirs)}


def _ancestors(p: str) -> list[str]:
    out, cur = [], os.path.dirname(p)
    while cur:
        out.append(cur)
        cur = os.path.dirname(cur)
    return out


def _row(section: str, block: str | None, body: str, paths: set[str], dirs: set[str],
         routed: list[str], book: list[str], everything: list[str],
         rel: str = "") -> dict:
    kind, shape = classify(body, paths, dirs)
    w = words(body)
    if not w:
        raise Floor(f"block {section!r}/{block!r} yielded 0 words — the tokenizer is broken")
    linked = link_targets(body, paths, dirs, rel)
    corpora = build_corpora(linked, routed, book, everything)
    per = {name: len(w - corpus_words(ps)) for name, ps in corpora.items()}
    if per["none"] != len(w):
        raise Floor("the `none` corpus covered something — the endpoint is not empty")
    surviving = sorted(w - corpus_words(everything))
    return {"section": section, "block": block, "kind": kind, "shape": shape,
            "linked": linked, "words": len(w), "residue": per,
            "surviving": surviving, "anatomy": anatomy(set(surviving)), **measure(body)}


# ------------------------------------------------------------------------------ report


def report(prof: dict) -> None:
    f = prof["file"]
    print(f"SUBJECT   {prof['subject']}  {f['bytes']:,} B / {f['lines']:,} lines / "
          f"{f['max_line_bytes']:,} B widest line")
    print()
    print("COMPOSITION   class DERIVED from each block's own content lines; the split is "
          "floored to reproduce the file")
    print(f"  {'BLOCK':<44} {'CLASS':<11} {'LINES':>6} {'BYTES':>7} {'SHARE':>7} {'WIDEST':>7}")
    for r in prof["blocks"]:
        name = r["section"] if not r["block"] else f"{r['section']} › {r['block']}"
        print(f"  {name[:44]:<44} {r['kind']:<11} {r['lines']:>6} {r['bytes']:>7,} "
              f"{100 * r['bytes'] / f['bytes']:>6.1f}% {r['max_line_bytes']:>7,}")
    print()
    print("RESIDUE   distinct words surviving each widening corpus; the subject is in NONE of "
          "them")
    print(f"  {'BLOCK':<44} {'WORDS':>6} " + " ".join(f"{l:>9}" for l in LAYERS))
    for r in prof["blocks"]:
        name = r["section"] if not r["block"] else f"{r['section']} › {r['block']}"
        cells = " ".join(f"{r['residue'][l]:>9,}" for l in LAYERS)
        print(f"  {name[:44]:<44} {r['words']:>6,} {cells}")
    print()
    print("  a percentage answers HOW MUCH; only an anatomy answers WHAT WOULD BE LOST, and "
          "only\n  the second licenses an operation — so each block's `tracked` survivors are "
          "bucketed:")
    for r in prof["blocks"]:
        if not r["surviving"]:
            continue
        name = r["section"] if not r["block"] else f"{r['section']} › {r['block']}"
        a = r["anatomy"]
        print(f"    {name[:56]:<56} identifier={len(a['identifier'])} "
              f"numeric={len(a['numeric'])} prose={len(a['prose'])}")
        print(f"      {', '.join(r['surviving'][:14])}")
    print()
    sole = [c for c in prof["custody"] if c["sole_route"]]
    print(f"LINK CUSTODY   {len(prof['custody'])} tracked target(s) linked from the subject; "
          f"{len(sole)} with NO other tracked custodian")
    for c in sole:
        print(f"  SOLE ROUTE  {c['target']}")
    if not sole:
        print("  every target is also linked from at least one other tracked document, so no "
              "row here\n  is the only route to its surface (that is `-3.9`'s class, measured "
              "rather than assumed)")
    print()
    print("NOT A GATE: exit 0 is instrument health, never repository compliance. This sizes a "
          "candidate;\nit does not rule on one — the ORDER of a list and the SELECTION of what "
          "a table names are\nproperties of the sequence and of no word.")


# ------------------------------------------------------------------------------ self-test


FIXTURE = """# fixture

## Paths

- `src/main.rs` — entry point
- `src/lib.rs` — library root

## Routes

| Thing | Home |
| --- | --- |
| detail | [`USER_GUIDE.md`](USER_GUIDE.md) |
| status | [`ROADMAP.md`](ROADMAP.md) |

## Words

Ordinary authored sentences about the project and nothing else at all.
"""


def self_test() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(name, ok, note=""):
        rows.append((name, bool(ok), note))

    # S0 — THE LIVE TREE FIRST (TOOLBOX.md §7's saturated-instrument trap): every floor must
    # be clear on the real subject before any constructed row is readable.
    try:
        live = profile()
        row("S0  the LIVE subject clears every floor",
            bool(live["blocks"]) and live["file"]["bytes"] > 0,
            f"{len(live['blocks'])} block(s), {len(live['routed_homes'])} routed home(s)")
    except Floor as exc:
        live = None
        row("S0  the LIVE subject clears every floor", False, str(exc)[:80])

    # S1 — the split is a PARTITION. Asserted against the live file, not the fixture: a
    # constructed input the splitter was written for cannot show a real lossy split.
    if live:
        text = read(SUBJECT)
        pre, secs = split_on(text, SECTION_RE)
        row("S1  sections + preamble reproduce the file", rebuild(pre, secs) == text,
            f"{len(rebuild(pre, secs))} vs {len(text)} chars")
    else:
        row("S1  sections + preamble reproduce the file", False, "S0 floored")

    # S2 — CLASSIFICATION is derived from the block's lines, and all three verdicts are
    # reachable on one constructed input.
    all_tracked = tracked()
    paths = set(all_tracked)
    dirs = {d for p in all_tracked for d in _ancestors(p)}
    got = [classify(b, paths, dirs)[0] for _, b in split_on(FIXTURE, SECTION_RE)[1]]
    row("S2  classify reaches all three verdicts", got == ["inventory", "navigation", "prose"],
        str(got))

    # S3 — a lossy split FLOORS rather than shrinking a denominator silently.
    real = split_on

    def lossy(text, pattern):
        pre, parts = real(text, pattern)
        return (pre, parts[:-1]) if pattern is SECTION_RE else (pre, parts)

    globals()["split_on"] = lossy
    try:
        profile()
        row("S3  a lossy split FLOORS", False, "no Floor raised")
    except Floor as exc:
        row("S3  a lossy split FLOORS", "lossy" in str(exc), str(exc)[:60])
    finally:
        globals()["split_on"] = real

    # S4 — LINK CUSTODY RESOLVES A RELATIVE LINK. This row exists because the leg's first cut
    # did not: it compared the root-relative string, so `docs/TASK_TREE_INDEX.md`'s
    # `tasks/<TREE>.md` routes were invisible and 34 task files were reported as SOLE ROUTES
    # of `README.md` when that index routes to every one of them. The subject is derived from
    # the tree rather than named here.
    a_task = next((p for p in all_tracked
                   if p.startswith("docs/tasks/") and p.endswith(".md")), None)
    if a_task:
        rel = f"[tree]({os.path.relpath(a_task, 'docs')})"
        got = resolved_links("docs/TASK_TREE_INDEX.md", rel, paths, dirs)
        row("S4  custody resolves a link against ITS OWN directory", got == {a_task},
            f"{sorted(got)} from {rel!r}")
        naive = {t for t in [a_task] if t in rel}
        row("S4b …and the root-relative string alone would have missed it", not naive,
            "the defect this row was written against")
    else:
        row("S4  custody resolves a link against ITS OWN directory", False, "no task file")
        row("S4b …and the root-relative string alone would have missed it", False, "no task file")

    # S5 — the leg CAN report a sole route, and can also NOT report one (`0047`: a census that
    # reports nothing must prove its predicate can fire, and a census that reports everything
    # must prove it can stay silent). Both verdicts on one constructed world, reached by the
    # same in-process rebinding S3 uses.
    world = {"README.md": "[a](docs/a.md) [b](docs/b.md)",
             "docs/x.md": "[a](a.md)", "docs/a.md": "", "docs/b.md": ""}
    real_read = read
    globals()["read"] = lambda rel: world[rel]
    try:
        w_paths = set(world)
        c = {r["target"]: r for r in custody(world["README.md"], "README.md",
                                             sorted(world), w_paths, {"docs"})}
        row("S5  a target another file links to is NOT sole",
            c["docs/a.md"]["other_custodians"] == 1 and not c["docs/a.md"]["sole_route"],
            "docs/x.md reaches it as `a.md`, a RELATIVE link")
        row("S5b …and a target nothing links to IS sole",
            c["docs/b.md"]["sole_route"], "constructed target, zero custodians")
    except (KeyError, AssertionError) as exc:
        row("S5  a target another file links to is NOT sole", False, str(exc)[:60])
        row("S5b …and a target nothing links to IS sole", False, str(exc)[:60])
    finally:
        globals()["read"] = real_read

    # E1 — THE SUBJECT'S EXCLUSION IS LIVE, not assumed. Put `README.md` back into the widest
    # corpus and every residue must collapse to zero, because a surface always covers itself.
    if live:
        with_self = [p for p in all_tracked
                     if p.endswith((".md", ".rs", ".py", ".sh", ".json", ".toml"))]
        blob = corpus_words(with_self)
        text = read(SUBJECT)
        left: set[str] = set()
        for _, body in split_on(text, SECTION_RE)[1]:
            left |= words(body) - blob
        row("E1  including the subject collapses residue to 0", not left,
            f"{len(left)} word(s) survived a corpus containing the subject")
    else:
        row("E1  including the subject collapses residue to 0", False, "S0 floored")

    # E2 — the `none` endpoint covers NOTHING, which is what makes every other column a
    # comparison rather than a coincidence.
    if live:
        row("E2  the `none` corpus covers nothing",
            all(r["residue"]["none"] == r["words"] for r in live["blocks"]),
            f"{len(live['blocks'])} block(s) checked")
    else:
        row("E2  the `none` corpus covers nothing", False, "S0 floored")

    # E3 — the corpora WIDEN: residue is monotonic non-increasing along the rungs, which is
    # what makes a drop between two columns readable as coverage rather than as noise.
    if live:
        bad = [r["section"] for r in live["blocks"]
               if any(r["residue"][a] < r["residue"][b]
                      for a, b in zip(LAYERS, LAYERS[1:]))]
        row("E3  residue is monotonic across widening corpora", not bad, str(bad[:3]))
    else:
        row("E3  residue is monotonic across widening corpora", False, "S0 floored")

    print("readme-section-residue --self-test: rung-R1 rows (constructed input and in-process "
          "rebinding, so `exit 9` cannot occur)")
    failed = 0
    for name, ok, note in rows:
        if not ok:
            failed += 1
        print(f"  {'PASS' if ok else 'FAIL'}  {name:<48} {note}")
    print(f"readme-section-residue --self-test: {len(rows)} row(s), {failed} failed")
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
        print(f"readme-section-residue: FLOOR: {exc}", file=sys.stderr)
        print("readme-section-residue: exit 2 — the instrument is broken and its numbers "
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
