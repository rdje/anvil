#!/usr/bin/env python3
"""Measure how much of `docs/TASK_TREE.md`'s index table exists ONLY there.

LIVE_DOCUMENT_SIZE_CONTAINMENT.md, "choose the storage topology from the information
role", rule 5: "Content already present in a richer canonical source is proved
duplicate, then removed with a link rather than copied into another store."

PROVED, not assumed -- and the proof decides which operation is legal, not merely how
confident the author feels:

  * a row whose content is genuinely present in the `docs/tasks/<TREE>.md` file it links
    to is a DUPLICATE, and rule 5 removes it WITH A LINK. It is not copied into a sealed
    second index, because copying a proved duplicate into another store is the one thing
    that clause forbids by name;
  * a row carrying content that exists nowhere else is UNIQUE, and removing it destroys
    information. The doctrine's answer there is not deletion but retention -- the content
    goes to its canonical layer-B home, or the bytes leave under an archive descriptor.

Decision 0042 already measured the shape of this surface: the *"Current frontier"* column,
a field whose contract is ONE value, re-states 416 of the 508 leaves (81.9 %) that the tree
files it indexes already own. That measurement is about LEAF IDS. It says nothing about the
prose beside them, and 0042 says so itself -- *"'duplicate' is a claim about location, and
.9 must prove it per row before moving anything"*. This probe is that per-row proof.

METHOD. For each row of the index table: normalize to a word set, then subtract every word
available in its canonical sources, cumulatively over three widening layers -- the tree
file the row's own File cell links to, then every tree file, then every tracked file in the
repository. What remains is content that exists ONLY in the index. Word-level rather than
line-level because a row and its tree file legitimately rephrase the same fact, so a line
diff would report a total loss on rows that are in fact fully covered.

THE THIRD LAYER IS NOT DECORATION, AND ITS ABSENCE IS WHAT WENT WRONG LAST TIME. The
sibling probe for CHANGES.md (`scripts/changes_recoverability_probe.py`) scored against a
CURATED list of sources at .8a2, closed with "src/ was NOT in the coverage set, so even
those are over-counted", and .8b had to re-run it against `git ls-files` -- moving the
headline from 15.4 % to 9.8 %. The fix was not a longer curated list, because the next
omission would be as invisible as this one; it was to stop curating and ask the tree. That
lesson is inherited here rather than re-paid.

Deterministic: no clock, no randomness, sorted output. Reads the repository and git;
mutates nothing (DOCTRINE_ENFORCEMENT.md §4).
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

# ONE word normalizer in the repository, not two. `feedback_full_factorization` forbids a
# second mechanism for a job that already has one, and "reduce prose to comparable content
# words" is that job: the STOP list encodes which tokens carry no information about WHAT a
# record says, and a forked copy would have to be re-taught every entry of it. The SUBJECT
# is new (an index table, not a changelog) so this is a new instrument; the primitive it
# measures with is imported.
from changes_recoverability_probe import words  # noqa: E402

SUBJECT = "docs/TASK_TREE.md"
TABLE_HEADING = "## Active Task Trees"
# A GFM row splits on every UNESCAPED pipe -- a code span gives a pipe no protection, which
# is the whole subject of the TABLE-RENDER-FIDELITY doctrine. Split the same way that
# doctrine does, or a row carrying `a \| b` is silently mis-parsed.
CELL_SPLIT = re.compile(r"(?<!\\)\|")
CLOSED_STATUSES = ("done", "closed", "deferred", "superseded", "sealed")
# A fenced block is an EXAMPLE, not content -- the lesson check_book_link_targets.sh and
# check_markdown_tables.sh each paid for separately. The heading's own section holds a
# ```bash derivation snippet, so this mask is load-bearing here and not defensive habit.
FENCE = re.compile(r"^\s*```")
# A GFM table row may be indented by at most 3 spaces; 4+ makes it an indented code block.
# Same anchor `scripts/check_markdown_tables.sh` uses for its orphan-row scan.
ROW_SHAPED = re.compile(r"^ {0,3}\|")


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def read(rel: str) -> str:
    with open(os.path.join(ROOT, rel), encoding="utf-8") as fh:
        return fh.read()


def parse_rows(text: str) -> tuple[list[dict], list[str]]:
    """The index table's data rows, plus every line inside the table that did NOT parse.

    THE UNPARSED LIST IS THE ANTI-VACUITY FLOOR AND IS RETURNED RATHER THAN DROPPED. An
    extractor that silently skips a row it cannot read reports a smaller residue and calls
    it better coverage -- the failure mode DOCTRINE_ENFORCEMENT.md §9 calls a check that
    passes because it matched nothing. Every line inside the table is either a row or a
    reported defect.

    THE SCOPE IS THE TABLE, NOT THE SECTION, AND THAT DISTINCTION IS A REPAIR (.10c1). The
    first form treated every line under the heading as table content, so when .10b's step-5
    protocol wrote an explanatory note and a ```bash derivation fence into that section --
    the current view a reader needs, and a required product of the atomic-partition protocol
    -- this floor reported 15 lines of correct prose as rows that failed to parse and the
    probe exited 1. A floor that fires on correct input is indistinguishable from one firing
    on a defect, and TOOLBOX.md §6 records what happens next: a gate that cries wolf gets
    argued with instead of obeyed.

    The fix is NOT "skip anything that is not a row" -- that would silence the malformed row
    this floor exists to catch, trading a cry-wolf for a miss, which is the worse direction.
    It is to use the scope GFM itself defines and `TABLE-RENDER-FIDELITY` already relies on:
    a table begins at its header row and ENDS at the first line that is not a row. Hence
    three regions and three different answers:

      * BEFORE the table -- prose, blanks and fences are not table content. Silent.
      * INSIDE the table -- a line is a row or a reported defect. Unchanged.
      * AFTER the table has ended -- a row-shaped line is a NEW floor, because a GFM table
        does not resume: that content sits in the source and reaches no rendered page,
        which is the second assertion `TABLE-RENDER-FIDELITY` was extended to catch.
    """
    lines = text.split("\n")
    try:
        start = next(i for i, l in enumerate(lines) if l.strip() == TABLE_HEADING)
    except StopIteration:
        return [], ["FLOOR: no '%s' heading in %s" % (TABLE_HEADING, SUBJECT)]

    rows: list[dict] = []
    unparsed: list[str] = []
    seen_header = False
    in_fence = False
    region = "before"  # before -> inside -> after; the table ends at its first non-row line
    for line in lines[start + 1:]:
        if line.startswith("## "):
            break
        if FENCE.match(line):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        is_row = ROW_SHAPED.match(line) is not None
        if region == "before":
            if not is_row:
                continue  # prose ahead of the table is not a row that failed to parse
            region = "inside"
        elif region == "inside":
            if not is_row:
                region = "after"
                continue
        else:  # region == "after"
            if is_row:
                unparsed.append("orphan row after the table ended: %s" % line.strip()[:100])
            continue
        cells = [c.strip() for c in CELL_SPLIT.split(line)]
        # TWO ROW SHAPES, and both must parse. `-2.27` (decision 0069) removed the
        # Status / Roadmap lane / File cells from the live table -- they are held at exact
        # ENUMERATION-PARITY in the generated docs/TASK_TREE_INDEX.md, so they were a 0033
        # shadow -- leaving `Tree | Current frontier`. The HISTORICAL five-cell shape stays
        # supported because this probe's own control (control_task_tree_index_probe.py row M)
        # replays a PRE-SEAL revision through `git show`, and a parser that only understood
        # today's table would floor on that replay and take the control's strongest row with
        # it. Reading both is what keeps the measurement comparable ACROSS the repair.
        if len(cells) == 7:
            _, tree, status, lane, frontier, filecell, _ = cells
        elif len(cells) == 4:
            _, tree, frontier, _ = cells
            status, lane, filecell = "", "", ""
        else:
            unparsed.append("wrong cell count (%d): %s" % (len(cells), line[:100]))
            continue
        if not seen_header:  # the header row, then its --- separator
            seen_header = True
            continue
        if set(tree) <= set("- :"):
            continue
        # THE FILE TARGET IS DERIVED WHEN THE CELL IS GONE, and that derivation is the
        # whole reason the cell was removable: a tree's file is `docs/tasks/<TREE>.md` by
        # the layout docs/TASK_TREE.md itself fixes, so the link was never carrying a fact.
        # Deriving it here keeps the `own_tree` corpus -- the strictest one -- measurable
        # after `-2.27`, which a None target would have silently turned into 100 % residue.
        link = re.search(r"\]\(([^)]+)\)", filecell) if filecell else None
        rows.append(
            {
                "tree": tree.strip("`"),
                "status": status,
                "closed": any(s in status for s in CLOSED_STATUSES),
                "bytes": len(line.encode()),
                "frontier_bytes": len(frontier.encode()),
                "file_target": (
                    os.path.join("docs", link.group(1))
                    if link
                    else os.path.join("docs", "tasks", tree.strip("`") + ".md")
                ),
                "words": words(lane + " " + frontier),
                "row_text": line,
            }
        )
    return rows, unparsed


def tracked_words(exclusions: tuple[str, ...]) -> set[str]:
    """Every word in every tracked file except the declared exclusions.

    `git ls-files` is the authority, exactly as .1 replaced a hand-listed inventory with
    it. The exclusions are three distances of the same circularity and each is stated:

      * the SUBJECT itself -- a surface that covers itself makes the residue 0 by
        construction, which would prove the operation safe by assuming its conclusion;
      * THIS FILE -- a docstring describing the search for a word is not a durable home
        for it. Measured in the sibling probe at .8b: adding its own prose to its own
        denominator moved the residue by one word with no clean attribution available;
      * docs/archive/ -- a descriptor quotes the analysis that justified the sealing it
        describes, so it will hold this measurement's own vocabulary the moment .10b
        writes one. Excluding it makes the reported residue an UPPER BOUND, which is the
        conservative direction: it can only over-state what would be lost.
    """
    acc: set[str] = set()
    for rel in sh("git", "ls-files").splitlines():
        if rel in exclusions or rel.startswith("docs/archive/"):
            continue
        try:
            with open(os.path.join(ROOT, rel), encoding="utf-8", errors="ignore") as fh:
                acc |= words(fh.read())
        except (OSError, UnicodeDecodeError):
            continue
    return acc


def tree_file_words() -> dict[str, set[str]]:
    out = {}
    d = os.path.join(ROOT, "docs", "tasks")
    for f in sorted(os.listdir(d)):
        if f.endswith(".md"):
            out[os.path.join("docs", "tasks", f)] = words(read(os.path.join("docs", "tasks", f)))
    return out


LAYERS = ("none", "own_tree", "all_trees", "tracked")


def anatomy(residue: set[str]) -> dict[str, list[str]]:
    """Bucket a residue set into what it actually IS.

    THE SIZE OF A RESIDUE IS NOT ITS VERDICT, and this repository has already paid for
    learning that. .8a reported 37.1 % of CHANGES.md as unique and concluded *seal, do not
    delete*; .8a2 was opened by an owner asking WHAT that residue is, bucketed it, found it
    was ordinary English plus numbers plus a handful of identifiers with live homes -- and
    REVERSED the conclusion to *delete*. A percentage answers "how much"; only an anatomy
    answers "what would be lost", and only the second one licenses an operation.

    Three buckets, ordered by how much an engineering fact could be hiding in them:
    identifiers (a symbol that might name something with no other home), numerics (a count
    or a measurement), and prose (ordinary English carrying no fact on its own).
    """
    out: dict[str, list[str]] = {"identifier": [], "numeric": [], "prose": []}
    for w in sorted(residue):
        if "_" in w:
            out["identifier"].append(w)
        elif any(c.isdigit() for c in w):
            out["numeric"].append(w)
        else:
            out["prose"].append(w)
    return out


def main() -> int:
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--worst", type=int, default=10, help="show N least-recoverable rows")
    ap.add_argument(
        "--corpus",
        choices=LAYERS,
        default=None,
        metavar="LAYER",
        help="report a SINGLE cumulative layer instead of all four. The sweep over "
        "{%s} is the rung-R1 control (decision 0047): it moves the answer with no "
        "mutation to mis-apply, so `none` must report 100 %% residue and `tracked` the "
        "least. A probe stuck on either end is measuring nothing." % ", ".join(LAYERS),
    )
    ap.add_argument(
        "--subject-rev",
        default=None,
        metavar="REV",
        help="read the index from this git revision instead of the worktree, so the "
        "measurement that justified a removal stays re-runnable after it lands",
    )
    args = ap.parse_args()

    text = sh("git", "show", f"{args.subject_rev}:{SUBJECT}") if args.subject_rev else read(SUBJECT)
    rows, unparsed = parse_rows(text)

    self_rel = os.path.relpath(os.path.abspath(__file__), ROOT)
    trees = tree_file_words()
    corpora = {
        "none": set(),
        "all_trees": set().union(*trees.values()) if trees else set(),
        "tracked": tracked_words((SUBJECT, self_rel)),
    }

    # --- floors: every one of these makes a vacuous pass impossible ------------------
    floors: list[str] = []
    if unparsed:
        floors += ["FLOOR: %d table line(s) did not parse as a row: %s" % (len(unparsed), unparsed[:3])]
    if not rows:
        floors.append("FLOOR: 0 rows extracted from %s" % SUBJECT)
    if not corpora["tracked"]:
        floors.append("FLOOR: the tracked corpus is empty")
    missing = [r["tree"] for r in rows if not r["file_target"] or not os.path.exists(os.path.join(ROOT, r["file_target"]))]
    if missing:
        floors.append("FLOOR: %d row(s) link to a File cell that does not resolve: %s" % (len(missing), missing[:5]))
    if not any(r["words"] for r in rows):
        floors.append("FLOOR: every row normalized to zero content words")

    for r in rows:
        own = trees.get(r["file_target"], set())
        cum: set[str] = set()
        r["residue"] = {}
        for layer in LAYERS:
            cum |= own if layer == "own_tree" else corpora.get(layer, set())
            rest = r["words"] - cum
            r["residue"][layer] = sorted(rest)

    wanted = [args.corpus] if args.corpus else list(LAYERS)

    def agg(subset: list[dict], layer: str) -> tuple[int, int, int, int]:
        w = sum(len(r["words"]) for r in subset)
        res = sum(len(r["residue"][layer]) for r in subset)
        full = sum(1 for r in subset if not r["residue"][layer])
        return len(subset), w, res, full

    closed = [r for r in rows if r["closed"]]
    live = [r for r in rows if not r["closed"]]

    if args.json:
        json.dump(
            {
                "subject": SUBJECT,
                "rows": len(rows),
                "closed_rows": len(closed),
                "live_rows": len(live),
                "floors": floors,
                "layers": {
                    layer: {
                        name: dict(zip(("rows", "words", "residue_words", "fully_recoverable"), agg(sub, layer)))
                        for name, sub in (("all", rows), ("closed", closed), ("live", live))
                    }
                    for layer in wanted
                },
                "per_row": [
                    {
                        "tree": r["tree"],
                        "status": r["status"],
                        "closed": r["closed"],
                        "bytes": r["bytes"],
                        "frontier_bytes": r["frontier_bytes"],
                        "words": len(r["words"]),
                        "residue": {layer: r["residue"][layer] for layer in wanted},
                    }
                    for r in sorted(rows, key=lambda x: x["tree"])
                ],
            },
            sys.stdout,
            indent=2,
            sort_keys=True,
        )
        print()
        return 1 if floors else 0

    tot_b = sum(r["bytes"] for r in rows)
    print(f"subject                       : {SUBJECT}")
    print(f"index rows                    : {len(rows)}  ({len(closed)} closed, {len(live)} live)")
    print(f"table bytes                   : {tot_b}  (closed {sum(r['bytes'] for r in closed)}, "
          f"live {sum(r['bytes'] for r in live)})")
    print(f"frontier-column bytes         : {sum(r['frontier_bytes'] for r in rows)}")
    print()
    print("residue = content words present ONLY in the index, by cumulative corpus")
    print(f"  {'corpus':<12} {'set':<8} {'rows':>5} {'words':>8} {'residue':>9} {'%':>7} {'fully rec.':>11}")
    for layer in wanted:
        for name, sub in (("all", rows), ("closed", closed), ("live", live)):
            n, w, res, full = agg(sub, layer)
            pct = 100 * res / w if w else 0.0
            print(f"  {layer:<12} {name:<8} {n:>5} {w:>8} {res:>9} {pct:>6.1f}% {full:>7}/{n}")
    print()
    print("ANATOMY of the residue -- what would actually be lost, not how much")
    for layer in wanted:
        for name, sub in (("closed", closed), ("live", live)):
            u: set[str] = set()
            for r in sub:
                u |= set(r["residue"][layer])
            a = anatomy(u)
            print(f"  {layer:<12} {name:<8} distinct {len(u):>5}  "
                  f"identifier {len(a['identifier']):>4}  numeric {len(a['numeric']):>4}  "
                  f"prose {len(a['prose']):>5}")
            if 0 < len(u) <= 40:
                for b in ("identifier", "numeric", "prose"):
                    if a[b]:
                        print(f"      {b:<11}: {', '.join(a[b])}")
    print()
    deep = wanted[-1]
    worst = sorted(rows, key=lambda r: -len(r["residue"][deep]))[: args.worst]
    print(f"LEAST recoverable {args.worst} rows at corpus={deep}:")
    for r in worst:
        rec = 100 * (1 - len(r["residue"][deep]) / len(r["words"])) if r["words"] else 100.0
        print(f"  {rec:>5.1f}%  {len(r['residue'][deep]):>4}w  {r['tree']}  [{r['status']}]")
        if r["residue"][deep]:
            print(f"          only-here: {', '.join(r['residue'][deep][:24])}")
    for f in floors:
        print(f, file=sys.stderr)
    return 1 if floors else 0


if __name__ == "__main__":
    sys.exit(main())
