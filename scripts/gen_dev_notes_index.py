#!/usr/bin/env python3
"""Generate `DEVELOPMENT_NOTES_INDEX.md` — the COMPLETE front door of the rationale ledger.

WHY THIS EXISTS, and it is a doctrine clause failing rather than a navigation nicety.
`LIVE_DOCUMENT_SIZE_CONTAINMENT.md` requires a `rolling_ledger` to carry a *"bounded index"*,
and states what a front door must prove:

    "A collection front door must state what completeness means. A literal table of
     contents proves every member, a generated index names its reproducible source, or
     an explicit query contract defines the complete target expansion. Presence of an
     index file alone proves none of these."

`DEVELOPMENT_NOTES.md` had **none of the three**. Its only declared reader route was
`SESSION_BOOTSTRAP.md`'s Tier-3 row, *"grep by topic"* — a route, not a contract: it proves no
member and defines no expansion, so a reader could not know what the ledger holds without
reading 1.4 MB of it. This file is the missing artefact and
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4c2` owns it.

WHY IT IS A TRIE AND NOT A LIST, measured before it was designed. The ledger declares 300
top-level sections whose heading text alone is 34,478 B. The barest possible rendering — one
`- <name>` line per member and nothing else — is **35,378 B**, already **2,610 B past** the
32,768 B one-call bound `0070` derived and `0076` §(2) transfers to any shard. So a flat index
was never available: this is a root plus a trie of bounded shards, the shape
[`0080`](../docs/decisions/0080-a-monotone-front-door-sheds-its-lookup-set-first.md) rules and
`scripts/gen_task_index.py` already emits. The split itself lives in
`scripts/shard_planner.py`, shared with that generator rather than forked
(`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4c1`).

THE KEY IS `0090`'s RULING RATHER THAN A NEW IDEA. That record ruled PARTITION for the entry
class on the boundary already in the file — an ISO date carried by 279 of 300 headings — so the
trie keys on exactly that: `YYYY`, `MM`, `DD` for a dated section, the single token `undated`
otherwise, then the heading's own alphanumeric tokens, then the FULL heading, which is what
makes the sequence TOTAL. Two consequences worth stating: the top levels read
**chronologically**, because that is what the key is; and `undated` is a **closed, shrinking**
bucket, because `COMMIT.md` step 4's entries carry dates.

THE MEMBER SET IS THE REGISTRY'S OWN PART SELECTOR, RE-RUN — never a pattern typed here. That
is `gen_task_index.py`'s rule, and on this surface it carries extra weight:
[`0091`](../docs/decisions/0091-a-part-is-bounded-at-the-depth-its-own-structure-already-has.md)
ruled that `-3.4b` will re-depth that selector to level 3 inside non-dated sections, taking
parts 300 → 462. A generator that reads the selector absorbs that as a **regeneration**; one
that typed its own pattern would have to be rewritten. The parity extractor in
`scripts/check_enumeration_parity.sh` re-derives the same set INDEPENDENTLY, so it must be
taught the same re-depth in that same commit — the identical named cost pairs 8 and 9 already
carry for an archive transition, and the identical fail-closed direction.

HOW COMPLETENESS IS PROVED, mechanically and on every commit. `ENUMERATION-PARITY` pair 10
holds the union of every emitted fenced set against `DEVELOPMENT_NOTES.md`'s own headings at
EXACT parity in BOTH directions, count-floored. The reverse direction is the one that matters
for a projection: an index naming a section the ledger no longer holds is exactly the stale
front door this artefact exists to prevent. `--check` below is the same question at whole-file
strength for an author or a hook. A declaration of completeness that nothing re-derives is the
self-tick `DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies.

Deterministic: sorted input, no clock, no randomness, repo-relative paths only. In its default
and `--stdout` modes it reads the repository and writes the index plus its shard directory;
`--check` and `--json` mutate nothing.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

# IMPORTED from the modules that own them. `_parts` is the registry's part selector executed —
# the same function `--debt`, `--operations` and `--partitions` measure parts with — so this
# projection and the limits that govern it can never disagree about what a member IS. A forked
# section splitter would have to be re-taught fence masking, heading stripping and the
# selector's shape, and would drift from the authority the moment `-3.4b` re-depths it.
import shard_planner  # noqa: E402
from live_doc_inventory import REGISTRY, _parts, sh  # noqa: E402

INDEX = "DEVELOPMENT_NOTES_INDEX.md"
SURFACE = "DEVELOPMENT_NOTES.md"
SURFACE_ID = "development-notes"

# The fenced set id ENUMERATION-PARITY pair 10 reads. Named here and in
# `scripts/check_enumeration_parity.sh`; the fence is what stops that check degrading back to
# whole-file matching, which decision `0037` measured as vacuous.
SECTION_SET = "dev-notes-sections"

# THE ROW SYNTAX, and it is chosen for the EXTRACTOR rather than for the eye. A member's name
# is a heading that frequently contains backticks — 279 of 300 carry a backticked leaf id — so
# any delimiter-quoted shape would need escaping and would lose bytes the day a name contained
# the delimiter. A bare prefix is losslessly reversible with a single `sed 's/^- Section: //'`,
# whatever the name holds.
ROW_PREFIX = "- Section: "

# BOUND HERE, DEFINED ONCE IN `scripts/shard_planner.py`. The name stays a module-level global
# of THIS module so a control can rebind it in process to prove the over-bound floor fires —
# the property `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.4c1` measured on the sibling
# generator and recorded in `DEVELOPMENT_NOTES.md`.
SHARD_BOUND = shard_planner.SHARD_BOUND
PLAN_MARGIN = shard_planner.PLAN_MARGIN

# The anti-vacuity floor, MEASURED and shrink-coupled rather than fitted to today's count —
# which is what keeps it from being the shadow `0033` classifies. Re-derived over all 460
# revisions that ever touched this file, fence-masked exactly as `_parts` masks: the minimum
# top-level section count the ledger has ever had is **6**, at its first revision `5f6022f46`.
# A growth in the ledger never requires touching this number; only a loss would.
MEMBER_FLOOR = 6

# Prose is hard-wrapped so the widest content line in an emitted file stays a member row.
# Maximum content-line bytes is an independent pressure axis the doctrine names in its own
# words, and `0040` called it "the axis nobody measures".
WRAP = 92

# THE DATE KEY READS BOTH POSITIONS THE LEDGER ACTUALLY WRITES, and the second one was added
# at `DEV-NOTES-INDEX-DATE-SEAM.2` after the first cost 78 sections their route. This file
# used to key on a leading ISO date alone and send everything else to `undated`, while telling
# its reader that key held *"the early-era topical sections that predate that convention"* and
# was *"a closed, shrinking bucket."* Measured at `.0`: **78 of the 89** members of that bucket
# carried a date, **68** of them from `2026-08` — so the current era was being routed to the
# key that says it predates the current era, and a reader descending BY DATE could not reach
# 17.8 % of the ledger. The reason the seam was declared closed is the root: `-3.4b` argued it
# *"because `COMMIT.md` step 4's entries carry dates"*, and step 4 mandates no date, in no
# position. An explanation resting on a rule nobody wrote cannot fail loudly.
#
# THE TRAILING FORM MATCHES A PARENTHESISED GROUP THAT *STARTS* WITH A DATE, not a bare
# `(YYYY-MM-DD)`, and that is measured rather than generous: one heading ends
# `(2026-04-15 → 2026-04-16)`. A key that demanded a lone date would leave that one member in
# `undated` while the seam floor below flagged it — the fix would have shipped with a live
# false positive. A heading dated by a RANGE is dated; its key is the range's start.
LEADING_DATED = re.compile(r"^(\d{4})-(\d{2})-(\d{2})\b")
TRAILING_DATED = re.compile(r"\((\d{4})-(\d{2})-(\d{2})[^)]*\)\s*$")

# THE SEAM FLOOR'S OWN DETECTOR, DELIBERATELY INDEPENDENT OF THE KEY ABOVE. It asks a weaker
# question — *does this heading carry an ISO date at either EDGE?* — so a THIRD convention
# nobody has invented yet (`[2026-09-01] …`, a trailing date without parentheses) trips it
# instead of silently joining `undated`. It is anchored to the edges rather than matching
# anywhere, because a date quoted mid-sentence is not a heading's date and flagging one would
# be the cry-wolf that gets a floor deleted. Verified silent on all 439 live members.
#
# WHAT THIS FLOOR IS NOT: it does not require a heading to carry a date. `COMMIT.md` step 4
# mandates none, and minting that rule is the owner's call, not this generator's —
# `DEV-NOTES-INDEX-DATE-SEAM.1` refused it explicitly and surfaced it instead. The floor fires
# only on the CONTRADICTION: a heading that looks dated at an edge and that the key could not
# date. An undated heading is still a legal heading and still routes to `undated`.
SEAM_DATED = re.compile(r"^\W*\d{4}-\d{2}-\d{2}|\d{4}-\d{2}-\d{2}\W*$")

UNDATED_KEY = "undated"


def date_of(name: str) -> tuple[str, str, str] | None:
    """`(YYYY, MM, DD)` for a heading dated at either edge, else `None`."""
    m = LEADING_DATED.match(name) or TRAILING_DATED.search(name)
    return (m.group(1), m.group(2), m.group(3)) if m else None


def shard_dir() -> str:
    """Where the emitted shards live, derived from the index path — resolved at CALL time.

    Written as a default argument it would bind `INDEX` once at import, so a control that
    repoints the generator at a fixture would get the REAL shard directory back and compare
    against files it never asked about — the trap `gen_task_index.shard_dir` documents.
    """
    return shard_planner.shard_dir(INDEX)


def part_selector() -> dict:
    """The ledger's part selector, read from the registry that declares it.

    Never a pattern typed here: the registry is the local authority for what a member IS, and
    `-3.4b` is already ruled to change it (`0091`). Re-typing the shape would fork that
    decision into two places and silently outlive it.
    """
    with open(os.path.join(ROOT, REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    for rec in reg["surfaces"]:
        if rec.get("path") == SURFACE:
            return rec["limits"]["part_selector"]
    raise SystemExit(
        f"dev-notes-index: FLOOR: {REGISTRY} declares no record for {SURFACE} — the registry "
        "reader is broken, not the repository"
    )


def members() -> list[str]:
    """Every member's name, from the declared selector executed by its own owner."""
    return [p["name"] for p in _parts(part_selector())]


def keys_of(name: str) -> list[str]:
    """The ordered discriminator sequence for one member — `0090`'s boundary, tokenized.

    Date components first, so the trie's own order IS the ledger's order at the levels a
    reader descends; then the heading's alphanumeric tokens; then the FULL name, which is what
    makes the sequence TOTAL. Without that terminal key two members sharing a date and a word
    sequence would be undividable, and an undividable node is an unbounded file wearing a
    bound (`0076` §(3)).
    """
    d = date_of(name)
    head = list(d) if d else [UNDATED_KEY]
    body = [t for t in re.split(r"[^0-9A-Za-z]+", name.lower()) if t]
    # TWO TERMINAL KEYS, and the second is not redundant: every key before it is
    # case-folded, so two headings differing ONLY in case share the whole folded sequence
    # and would reach the undividable floor with a message claiming they are equal. The
    # EXACT name separates them. Reached only after the folded one, so grouping is
    # unchanged wherever names already differ.
    return head + body + [name.lower(), name]


def rows_of(names) -> list[str]:
    return [f"{ROW_PREFIX}{n}" for n in names]


def entry_line(keypath: tuple[str, ...], count: int) -> str:
    """One index entry, as a reader descends it: the label, the full key path, the file.

    Rendered the way `KNOWLEDGE_MAP.md` and `docs/TASK_TREE_INDEX.md` render theirs, so the
    three generated collections read the same way to a human.

    THE LINK IS RELATIVE TO THE FILE THAT CARRIES IT, which is not a detail: a depth-1 entry
    is written into the ROOT and needs the shard directory, while a deeper entry is written
    into a shard that already lives in that directory and needs a bare filename. A single
    spelling is correct in exactly one of the two places, and the wrong one only appears once
    a node nests — i.e. long after it is written. `knowledge-map/scripts/gen_knowledge_map.sh`
    makes the same distinction; `scripts/gen_task_index.py` does not, and carries the latent
    form of this defect at depth 1 where nothing can see it
    (`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-3.65`).
    """
    prefix = f"{os.path.basename(shard_dir())}/" if len(keypath) == 1 else ""
    return (f"- **{keypath[-1]}** → [{' '.join(keypath)}]"
            f"({prefix}{shard_planner.shard_name(keypath)}) · {count} section(s)")


def render_shard(keypath: tuple[str, ...], body: list[str], leaf: bool) -> str:
    """One emitted shard: a header naming its regenerator, then its rows or its children.

    THE BANNER IS NOT DECORATION. `live_doc_inventory._paged_index_shape` recognises a page of
    a generated index by its own banner plus the generator path TOGETHER — *a mention is not a
    declaration* — so a shard without it would be invisible to any completeness walk.
    """
    what = "section(s)" if leaf else "child shard(s)"
    return "\n".join([
        f"# Development-notes section index — `{' '.join(keypath)}`",
        "",
        "<!-- GENERATED FILE — DO NOT EDIT.",
        f"     Source:     {SURFACE} (via `{REGISTRY}`'s part selector)",
        "     Regenerate: python3 scripts/gen_dev_notes_index.py",
        f"     Front door: ../{os.path.basename(INDEX)}",
        "     Gated by:   ENUMERATION-PARITY (scripts/check_enumeration_parity.sh) -->",
        "",
        f"One node of the section trie — {len(body)} {what}. Reach it by descending the front",
        "door's index with the heading's own tokens; do not bookmark this path, which moves",
        "when a node splits.",
        "",
        f"<!--enum:{SECTION_SET}-->",
        *body,
        f"<!--/enum:{SECTION_SET}-->",
        "",
    ])


def shard_header_bytes(keypath: tuple[str, ...], count: int) -> int:
    """A shard's non-body bytes, MEASURED by rendering the header rather than estimated.

    `0076`'s cost model declared itself a lower bound because per-file headers were not
    modelled, and `-2.6a` measured that the omission changes the answer rather than shading it
    when a node sits near the bound. So this measures.
    """
    return len(render_shard(keypath, [], leaf=True).encode("utf-8"))


def _wrap(text: str) -> list[str]:
    return shard_planner.wrap(text, WRAP)


def _root_prose(names: list[str], sharded: bool) -> list[str]:
    """Everything in the root except the index body — measured, never estimated."""
    out = [
        "# Development-notes section index",
        "",
        "<!-- GENERATED FILE — DO NOT EDIT.",
        f"     Source:     {SURFACE} (via `{REGISTRY}`'s part selector)",
        "     Regenerate: python3 scripts/gen_dev_notes_index.py",
        "     Verify:     python3 scripts/gen_dev_notes_index.py --check",
        "     Gated by:   ENUMERATION-PARITY (scripts/check_enumeration_parity.sh) -->",
        "",
    ]
    out += _wrap(
        f"**What completeness means here.** This file is the *complete* front door of "
        f"[`{SURFACE}`]({SURFACE}) — a **generated index naming its reproducible source**, the "
        "second of the three proofs "
        "[`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`](LIVE_DOCUMENT_SIZE_CONTAINMENT.md) accepts. "
        f"Every one of the ledger's {len(names)} sections is named here or in a shard below. "
        "The member set is the registry's own part selector "
        f"([`{REGISTRY}`]({REGISTRY})) re-run against the file, so this index cannot fall "
        "behind the ledger without failing a gate."
    )
    out.append("")
    out += _wrap(
        "**What it is not.** Not a summary and not a second copy of any entry: one identity "
        "row per section, holding the heading its author wrote and nothing else. Open the "
        "ledger for the rationale — that is the only place it lives."
    )
    out.append("")
    out += _wrap(
        "**How to reach one section.** The key is the heading's own ISO date — `YYYY`, then "
        "`MM`, then `DD` — read at EITHER edge of the heading, because this ledger writes "
        "the date both as a prefix and as a trailing parenthetical, and neither is "
        "mandated: `COMMIT.md` step 4 asks for an entry and says nothing about a date. "
        "The single key "
        "`undated` holds the sections that carry no date at all, and a heading that LOOKS "
        "dated at an edge but that the key cannot read is a hard floor in the generator "
        "rather than a silent arrival here. So the levels below read chronologically for "
        "every dated section, whichever convention it was written in. Descend by those "
        "tokens and scan the shard you land on. **Do not bookmark a shard path:** the split "
        "is a pure recomputation, so a path moves when a node divides."
        if sharded else
        "**How to reach one section.** The set is small enough to sit in this file, which is "
        "the same rule as the sharded case with nothing to split: every emitted file stays "
        "inside one read, and this one does."
    )
    out += ["", f"## Sections ({len(names)})", ""]
    if sharded:
        out += _wrap(
            "One entry per top-level trie node. The section names themselves are in the "
            "shards, in the same `- Section: ` syntax, and `ENUMERATION-PARITY` holds the "
            f"union of every fenced set against [`{SURFACE}`]({SURFACE})'s own headings at "
            "exact parity in both directions."
        )
        out.append("")
    return out


def render(names: list[str]) -> tuple[str, dict[str, str]]:
    """`(the root document, every emitted shard)`.

    TWO PASSES, because the root's own bytes decide whether the member set stays in it: the
    prose is rendered first so its size is MEASURED, then the members are planned against what
    is left of the bound. The wording differs between the two shapes, so the prose is rendered
    a second time once the shape is known — which is why `PLAN_MARGIN` exists and why the
    emitted files are asserted against the REAL bound at the end.
    """
    trial = "\n".join(_root_prose(names, True)) + "\n"
    overhead = len(trial.encode("utf-8")) + len(f"<!--/enum:{SECTION_SET}-->\n") + 1
    body, files = shard_planner.plan(
        sorted(names), (), 0, SHARD_BOUND - PLAN_MARGIN, overhead,
        keys_of=keys_of, rows_of=rows_of, entry_line=entry_line, render=render_shard,
        shard_path=lambda kp: f"{shard_dir()}/{shard_planner.shard_name(kp)}",
        header_bytes=shard_header_bytes, unit="section")
    sharded = bool(files)
    out = _root_prose(names, sharded)
    out += [f"<!--enum:{SECTION_SET}-->"] if not sharded else []
    out += body
    out += [f"<!--/enum:{SECTION_SET}-->", ""] if not sharded else [""]
    root = "\n".join(out)
    # `SHARD_BOUND` is read from THIS module, which is what keeps an in-process rebinding able
    # to prove the floor fires.
    shard_planner.assert_bounded([(INDEX, root), *sorted(files.items())], SHARD_BOUND)
    return root, files


def build() -> tuple[str, dict[str, str], list[str]]:
    """Render, with every floor asserted before a byte is written or compared."""
    names = members()
    if len(names) < MEMBER_FLOOR:
        raise SystemExit(
            f"dev-notes-index: FLOOR: the declared part selector produced {len(names)} "
            f"section(s) over {SURFACE} (floor {MEMBER_FLOOR}) — the selector is broken, not "
            "the repository"
        )
    # DUPLICATE NAMES ARE A HARD FLOOR, not a de-duplication. Both sides of the parity pair
    # compare SETS, so two identical headings would collapse into one row and the check would
    # be silent about a member it can no longer name. Refuse instead.
    if len(set(names)) != len(names):
        dupes = sorted({n for n in names if names.count(n) > 1})
        raise SystemExit(
            f"dev-notes-index: FLOOR: {SURFACE} declares {len(dupes)} duplicate heading(s) "
            f"({'; '.join(d[:60] for d in dupes[:3])}) — a set-based completeness proof cannot "
            "name a member twice, so the heading must be made unique rather than the floor "
            "relaxed"
        )
    # THE SEAM FLOOR (`DEV-NOTES-INDEX-DATE-SEAM.2`). A heading that looks dated at either
    # EDGE and that `date_of` could not key would land in `undated` — which is exactly how 78
    # sections lost their route for twelve days with three sentences asserting they had not.
    # It is a contradiction between two independent readings of the same string, so it is
    # assertable without minting any convention: the seam is what is watched, never the
    # presence of a date.
    #
    # ITS LIMIT, STATED WHERE IT LIVES: this fires when the GENERATOR runs, which
    # `.githooks/pre-commit` does with derive-and-stage on every commit — so it is E3-gated
    # and not E4-gated. Weaker than a registered doctrine; stronger than the nothing that
    # watched while the bucket took 68 entries in one month.
    seam = sorted(n for n in names if date_of(n) is None and SEAM_DATED.search(n))
    if seam:
        raise SystemExit(
            f"dev-notes-index: FLOOR: {len(seam)} heading(s) carry an ISO date at an edge "
            f"that the trie key cannot read, so they would route to `{UNDATED_KEY}` and be "
            f"unreachable by a date descent: {'; '.join(s[:70] for s in seam[:3])} — widen "
            "`LEADING_DATED` / `TRAILING_DATED` to the convention actually in use, or write "
            "the heading in one this key reads. An UNDATED heading is legal and is not what "
            "this floor is about."
        )
    try:
        root, files = render(names)
    except shard_planner.Floor as exc:
        raise SystemExit(f"dev-notes-index: FLOOR: {exc}") from exc
    return root, files, sorted(names)


def committed_shards() -> dict[str, str]:
    """Every shard the TREE currently carries, so a comparison can run in BOTH directions.

    The second direction is the load-bearing one: the split is a pure recomputation, so a
    boundary change MOVES files, and a diff that only checked the files the generator emits
    would be silent on the stale one left behind. `git ls-files` rather than a directory walk,
    because an untracked stray is not part of the committed set (`0074`'s universe rule).
    """
    out: dict[str, str] = {}
    for p in sh("git", "ls-files", shard_dir()).splitlines():
        if p.endswith(".md"):
            with open(os.path.join(ROOT, p), encoding="utf-8") as fh:
                out[p] = fh.read()
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--check", action="store_true",
                    help="regenerate in memory and compare with the committed set; "
                         "exit 1 on any drift, mutating nothing")
    ap.add_argument("--stdout", action="store_true", help="write the root to stdout")
    ap.add_argument("--json", action="store_true", help="emit the member data as JSON")
    args = ap.parse_args()

    text, files, names = build()

    if args.json:
        json.dump({"index": INDEX, "surface": SURFACE, "sections": names,
                   "shards": sorted(files)}, sys.stdout, indent=2, sort_keys=True)
        print()
        return 0

    if args.stdout:
        sys.stdout.write(text)
        return 0

    path = os.path.join(ROOT, INDEX)
    if args.check:
        if not os.path.exists(path):
            print(f"dev-notes-index: FAIL: {INDEX} does not exist — the ledger has no "
                  "complete front door. Run `python3 scripts/gen_dev_notes_index.py`.",
                  file=sys.stderr)
            return 1
        with open(path, encoding="utf-8") as fh:
            have = fh.read()
        have_shards = committed_shards()
        # THREE DIRECTIONS: a file the generator emits that the tree lacks, one the tree
        # carries that the generator no longer emits, and one present in both whose bytes
        # differ.
        missing = sorted(set(files) - set(have_shards))
        stale = sorted(set(have_shards) - set(files))
        differ = sorted(p for p in set(files) & set(have_shards)
                        if files[p] != have_shards[p])
        if have == text and not (missing or stale or differ):
            print(f"dev-notes-index: ok: {INDEX} + {len(files)} shard(s) reproduce from "
                  f"{len(names)} section(s) of {SURFACE}")
            return 0
        print(f"dev-notes-index: FAIL: the generated set is STALE — it does not reproduce "
              f"from {SURFACE}. Run `python3 scripts/gen_dev_notes_index.py` and commit the "
              "result in the same change.", file=sys.stderr)
        for p in missing:
            print(f"dev-notes-index:   MISSING (emitted, not committed): {p}", file=sys.stderr)
        for p in stale:
            print(f"dev-notes-index:   STALE (committed, no longer emitted): {p}",
                  file=sys.stderr)
        for p in differ:
            print(f"dev-notes-index:   DIFFERS: {p}", file=sys.stderr)
        if have != text:
            want_lines, have_lines = text.split("\n"), have.split("\n")
            shown = 0
            for n, (w, h) in enumerate(zip(want_lines, have_lines), 1):
                if w != h and shown < 5:
                    print(f"dev-notes-index:   {INDEX} line {n}: committed {h[:100]!r}",
                          file=sys.stderr)
                    print(f"dev-notes-index:   {INDEX} line {n}: derived   {w[:100]!r}",
                          file=sys.stderr)
                    shown += 1
            if len(want_lines) != len(have_lines):
                print(f"dev-notes-index:   line count: committed {len(have_lines)}, derived "
                      f"{len(want_lines)}", file=sys.stderr)
        return 1

    with open(path, "w", encoding="utf-8") as fh:
        fh.write(text)
    d = os.path.join(ROOT, shard_dir())
    os.makedirs(d, exist_ok=True)
    for p, body in sorted(files.items()):
        with open(os.path.join(ROOT, p), "w", encoding="utf-8") as fh:
            fh.write(body)
    # A BOUNDARY CHANGE DELETES FILES AS WELL AS ADDING THEM, so a stray from a previous shape
    # is removed here rather than left for the derive-and-diff to report forever. The hook
    # stages this directory with `-A` for the same reason.
    for name in sorted(os.listdir(d)) if os.path.isdir(d) else []:
        rel = f"{shard_dir()}/{name}"
        if name.endswith(".md") and rel not in files:
            os.remove(os.path.join(d, name))
    print(f"dev-notes-index: wrote {INDEX} + {len(files)} shard(s) under {shard_dir()}/: "
          f"{len(names)} section(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
