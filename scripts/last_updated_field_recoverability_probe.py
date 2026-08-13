#!/usr/bin/env python3
"""Measure how much of `docs/tasks/*.md`'s `Last updated` field exists ONLY there.

`LIVE_DOCUMENT_SIZE_CONTAINMENT.md`, "choose the storage topology from the information
role", rule 5: content already present in a richer canonical source is PROVED duplicate
before the rule that produces it is changed. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3b`
may not delete or rewrite a landed field -- that is retro-editing layer B (`0038`, `0031`)
-- so the only operation available is to stop the NEXT commit from extending one. That is
still an operation on information, and rule 5 still asks for the proof first.

WHAT THE CONTRACT ACTUALLY ASKS FOR. `docs/TASK_TREE.md` *Required Task File Sections*
asks Metadata for a *"last updated date"*. A date. What 91 files carry instead is a
completion journal in that cell, and it is `MEMORY_ARCHITECTURE.md` §12's *re-narrating git
history into prose docs* one layer below where `0042` and `.10c2` already found and
repaired it in `docs/TASK_TREE.md`'s index rows.

THE SHAPE IS NOT WHAT `.16b3b`'s ACCEPTANCE SAYS IT IS, and this probe reports the
difference rather than inheriting the sentence. That acceptance describes one thing --
*"an append-only `Previously ... Previously ...` chain that holds the collection's WIDEST
CONTENT LINE at 33,890 B"* -- and it is two things that are not the same file:

  * the widest content line IS a `Last updated` field, 33,890 B, in
    `SEMANTIC-INTROSPECTION-EXPANSION` -- and it contains **no** `Previously` at all. It is
    ONE dated entry that grew into a journal by `+` and `;` accretion;
  * the `Previously ... Previously ...` chain is a DIFFERENT file's field -- this adoption
    tree's own, 21,782 B over 27 links.

Both are the same defect wearing two syntaxes, which is exactly why the distinction is
load-bearing: a rule written against the word `Previously` would leave the WIDEST instance
in the collection untouched while reporting the class closed. So this probe measures the
FIELD, and the shape it happens to have is reported beside the number rather than assumed.

METHOD. Normalize each field to a word set, then subtract every word available in its
canonical sources, cumulatively over five widening layers. What remains exists ONLY in
that cell. Word-level rather than line-level because a field and its Verification Log
legitimately rephrase the same fact, so a line diff would report a total loss on fields
that are in fact fully covered.

THE LAYERS ARE ORDERED BY WHERE THE CONTRACT SAYS THE CONTENT BELONGS, not by
convenience -- `evidence` first, because `COMMIT.md` step 2 and `DOCTRINE_ENFORCEMENT.md`
§6 make the leaf `Verification:` fields and the tree `## Verification Log` the sole
live-doc evidence surface since `0053`. If a field's content is already there, the field
is restating the evidence leg rather than holding it, and stopping the restatement costs
nothing. `git_log` is layer D, which `MEMORY_ARCHITECTURE.md` §3 says is queried and not
loaded -- a commit body is a canonical source even though no live document holds it.

THE LAST LAYER IS NOT DECORATION, AND ITS ABSENCE IS WHAT WENT WRONG BEFORE. The sibling
probe for `CHANGES.md` scored against a CURATED source list at `.8a2`, closed with *"src/
was NOT in the coverage set"*, and `.8b` had to re-run it against `git ls-files` -- moving
the headline from 15.4 % to 9.8 %. The fix was not a longer curated list, because the next
omission would be as invisible as this one; it was to stop curating and ask the tree.

THE RESIDUE IS AN UPPER BOUND, stated here rather than discovered later. `words()` matches
exact tokens, so a fact recorded elsewhere in a different inflection counts as residue; and
every subtraction below is a set operation over a whole corpus, so a word covered anywhere
counts as covered everywhere. The first error over-states what would be lost, the second
under-states it -- which is why the ANATOMY, not the percentage, is what licenses an
operation (`.8a` read 37.1 % and concluded *seal*; `.8a2` bucketed the same residue and
REVERSED it to *delete*).

Deterministic: no clock, no randomness, sorted output. Reads the repository and git;
mutates nothing (`DOCTRINE_ENFORCEMENT.md` §4). Exit `2` means a FLOOR tripped -- the
instrument is broken and its numbers mean nothing -- never a finding.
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

# ONE word normalizer in the repository, not two (`feedback_full_factorization`). The
# SUBJECT is new -- a metadata field, not a changelog or an index table -- so this is a new
# instrument; the primitive it measures with is imported rather than forked.
from changes_recoverability_probe import words  # noqa: E402

TASKS_DIR = "docs/tasks"
FIELD_PREFIX = "- Last updated:"
# The two sections `COMMIT.md` step 2 names as where this content is contractually kept.
EVIDENCE_HEADINGS = ("## verification log", "## commit log")
CHAIN_LINK = re.compile(r"\bPreviously\b")

LAYERS = ("none", "evidence", "own_tree", "git_log", "tracked")


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def read(rel: str) -> str:
    with open(os.path.join(ROOT, rel), encoding="utf-8") as fh:
        return fh.read()


def members() -> list[str]:
    """Every tracked task file. `git ls-files` is the authority, never a glob typed here."""
    out = []
    for rel in sh("git", "ls-files", TASKS_DIR).splitlines():
        if rel.endswith(".md") and os.path.basename(rel) != "TEMPLATE.md":
            out.append(rel)
    return out


def split_sections(text: str) -> dict[str, str]:
    """`## `-delimited sections, lower-cased keys. Fence-aware: a ``` block is content."""
    out: dict[str, list[str]] = {}
    cur = "(preamble)"
    in_fence = False
    for line in text.split("\n"):
        if line.lstrip().startswith("```"):
            in_fence = not in_fence
        elif not in_fence and line.startswith("## "):
            cur = line.strip().lower()
        out.setdefault(cur, []).append(line)
    return {k: "\n".join(v) for k, v in out.items()}


def field_of(text: str) -> str | None:
    """The `- Last updated:` line, or None. One per file by the Metadata contract."""
    for line in text.split("\n"):
        if line.startswith(FIELD_PREFIX):
            return line
    return None


def commit_words(tree_id: str) -> set[str]:
    """Layer D: every commit body whose subject carries this tree's work-unit id.

    `--grep` on the TREE id rather than a leaf id, because `MEMORY_ARCHITECTURE.md` §8
    makes the id the join key and every leaf of the tree shares its prefix. `--all` is
    deliberately NOT passed: a commit unreachable from HEAD is not a canonical source a
    reader can be sent to.
    """
    out = sh("git", "log", "--format=%B%x01", f"--grep={tree_id}")
    return words(out.replace("\x01", "\n"))


def tracked_words_without_subject(self_rel: str) -> set[str]:
    """Every word in every tracked file, with the SUBJECT excised from each task file.

    THE EXCISION IS THE WHOLE POINT AND IS NOT AN APPROXIMATION. The fields live inside
    tracked files, so a naive `git ls-files` corpus contains them and the residue is 0 by
    construction -- proving the operation safe by assuming its conclusion. Only the field
    LINES are removed; the rest of each task file stays, because that content genuinely is
    an alternative home.

    Two further exclusions, each stated rather than silent:

      * THIS FILE -- a docstring describing the search for a word is not a durable home for
        it. Measured in the sibling probe at `.8b`: adding its own prose to its own
        denominator moved the residue with no clean attribution available;
      * `docs/archive/` -- a descriptor quotes the analysis that justified the sealing it
        describes, so it holds this measurement's own vocabulary. Excluding it keeps the
        reported residue an UPPER BOUND, the conservative direction.
    """
    acc: set[str] = set()
    for rel in sh("git", "ls-files").splitlines():
        if rel == self_rel or rel.startswith("docs/archive/"):
            continue
        try:
            with open(os.path.join(ROOT, rel), encoding="utf-8", errors="ignore") as fh:
                text = fh.read()
        except (OSError, UnicodeDecodeError):
            continue
        if rel.startswith(TASKS_DIR + "/"):
            text = "\n".join(l for l in text.split("\n") if not l.startswith(FIELD_PREFIX))
        acc |= words(text)
    return acc


def anatomy(residue: set[str]) -> dict[str, list[str]]:
    """Bucket a residue set into what it actually IS.

    THE SIZE OF A RESIDUE IS NOT ITS VERDICT. `.8a` reported 37.1 % of `CHANGES.md` unique
    and concluded *seal, do not delete*; `.8a2` bucketed the same residue, found ordinary
    English plus numbers plus a few identifiers with live homes, and REVERSED the
    conclusion. A percentage answers "how much"; only an anatomy answers "what would be
    lost", and only the second licenses an operation.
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
        description=__doc__.split("\n")[0], formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--worst", type=int, default=8, help="show N least-recoverable fields")
    ap.add_argument(
        "--corpus",
        choices=LAYERS,
        default=None,
        metavar="LAYER",
        help="report a SINGLE cumulative layer instead of all five. The sweep over "
        "{%s} is the rung-R1 control (decision 0047): it moves the answer with no "
        "mutation to mis-apply, so `none` must report 100 %% residue and `tracked` the "
        "least. A probe stuck on either end is measuring nothing." % ", ".join(LAYERS),
    )
    args = ap.parse_args()

    self_rel = os.path.relpath(os.path.abspath(__file__), ROOT)
    files = members()

    fields = []
    for rel in files:
        text = read(rel)
        line = field_of(text)
        if line is None:
            continue
        sections = split_sections(text)
        evidence = "\n".join(sections.get(h, "") for h in EVIDENCE_HEADINGS)
        rest = "\n".join(l for l in text.split("\n") if not l.startswith(FIELD_PREFIX))
        tree_id = os.path.basename(rel)[: -len(".md")]
        fields.append(
            {
                "tree": tree_id,
                "path": rel,
                "bytes": len(line.encode()),
                "chain_links": len(CHAIN_LINK.findall(line)),
                "words": words(line),
                "evidence_words": words(evidence),
                "own_tree_words": words(rest),
            }
        )

    corpus_tracked = tracked_words_without_subject(self_rel)

    # --- floors: each makes a vacuous pass impossible --------------------------------
    floors: list[str] = []
    if not files:
        floors.append("FLOOR: 0 tracked task files under %s/" % TASKS_DIR)
    if not fields:
        floors.append("FLOOR: 0 files carry a '%s' field" % FIELD_PREFIX)
    if fields and not any(f["words"] for f in fields):
        floors.append("FLOOR: every field normalized to zero content words")
    if not corpus_tracked:
        floors.append("FLOOR: the tracked corpus is empty")

    for f in fields:
        cum: set[str] = set()
        f["residue"] = {}
        for layer in LAYERS:
            if layer == "evidence":
                cum |= f["evidence_words"]
            elif layer == "own_tree":
                cum |= f["own_tree_words"]
            elif layer == "git_log":
                cum |= commit_words(f["tree"])
            elif layer == "tracked":
                cum |= corpus_tracked
            f["residue"][layer] = sorted(f["words"] - cum)

    total_words = sum(len(f["words"]) for f in fields)
    total_bytes = sum(f["bytes"] for f in fields)
    per_layer = {
        l: sum(len(f["residue"][l]) for f in fields) for l in LAYERS
    }
    if total_words and per_layer["none"] != total_words:
        floors.append(
            "FLOOR: the `none` layer covered %d of %d word(s) — it must cover nothing"
            % (total_words - per_layer["none"], total_words)
        )

    if args.json:
        print(json.dumps(
            {
                "files": len(files),
                "fields": len(fields),
                "total_bytes": total_bytes,
                "total_words": total_words,
                "residue_by_layer": per_layer,
                "floors": floors,
                "per_field": [
                    {k: v for k, v in f.items() if k not in ("evidence_words", "own_tree_words", "words")}
                    for f in fields
                ],
            },
            indent=2, sort_keys=True,
        ))
        return 2 if floors else 0

    print("SUBJECT   `%s` over %d tracked task file(s); %d carry the field"
          % (FIELD_PREFIX, len(files), len(fields)))
    print("          %d bytes, %d content word(s); %d field(s) carry a `Previously` chain"
          % (total_bytes, total_words, sum(1 for f in fields if f["chain_links"])))
    print()
    print("RESIDUE   cumulative — what survives every canonical source to its left")
    print("  %-10s %>9s" % ("LAYER", "") if False else "  LAYER        WORDS LEFT   OF TOTAL")
    layers = (args.corpus,) if args.corpus else LAYERS
    for l in layers:
        n = per_layer[l]
        pct = 100.0 * n / total_words if total_words else 0.0
        print("  %-12s %10d   %6.1f %%" % (l, n, pct))
    print()

    final = LAYERS[-1] if not args.corpus else args.corpus
    survivors: set[str] = set()
    for f in fields:
        survivors |= set(f["residue"][final])
    buckets = anatomy(survivors)
    print("ANATOMY   of the %d word(s) surviving `%s` — a percentage answers \"how much\","
          % (len(survivors), final))
    print("          only this answers \"what would be lost\"")
    for k in ("identifier", "numeric", "prose"):
        vals = buckets[k]
        print("  %-11s %4d   %s" % (k, len(vals), ", ".join(vals[:14]) + ("…" if len(vals) > 14 else "")))
    print()

    ranked = sorted(fields, key=lambda f: (-len(f["residue"][final]), -f["bytes"]))
    print("WORST     the %d least-recoverable field(s) at layer `%s`" % (args.worst, final))
    print("  %-46s %9s %7s %6s" % ("TREE", "BYTES", "CHAIN", "LEFT"))
    for f in ranked[: args.worst]:
        print("  %-46s %9d %7d %6d"
              % (f["tree"][:46], f["bytes"], f["chain_links"], len(f["residue"][final])))
    print()

    if floors:
        for msg in floors:
            print(msg, file=sys.stderr)
        return 2
    print("CANDIDATES, NOT A VERDICT. What an operation is licensed to do is the owning "
          "leaf's call;\nthis bounds the set that call has to cover.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
