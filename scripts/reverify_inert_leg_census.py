#!/usr/bin/env python3
"""**A `reverify:` leg written after the field's comment, which the shell never runs.**

THE MECHANISM, DEMONSTRATED BEFORE IT WAS COUNTED. A `reverify:` is **one line**, and a
shell comment runs to the end of a line. So in

    cmd1   # a note. Then: cmd2   # another note.

`cmd2` **never runs**. `--self-test` proves that with `bash` rather than asserting it.

WHY IT MATTERS MORE THAN A STALE FIGURE. Nothing fails. The reader pastes the field, sees
`cmd1`'s output, sees no error, and has every reason to believe the chain ran. `.1`'s
producers crashed; `.2`'s printed a number that disagreed with its annotation; this one
**succeeds at doing less than it claims**.

TWO PREDICATES, AND THE GAP BETWEEN THEM IS THE POINT, NOT AN ERROR BAR:

  * `STRICT`  — a continuation (*Then*, *Next*, *Finally*, *Now*) followed by something the
    author meant to be **run**.
  * `LOOSE`   — that, or any command token at all inside the comment region. This also
    catches a command **named in prose** (*"the check that cannot see this is
    `scripts/foo.sh`"*), which is not a defect.

Report both. `REVERIFY-EXECUTABILITY.6a` classified the difference; this file refuses to
collapse it into one number, because that number would be either an over-count or an
under-count depending on which reading a reader assumed.

EACH PREDICATE HAS TWO LEGS, AND THE SECOND ONE EXISTS BECAUSE THE FIRST WAS A PIN.
`.6a` measured what the ADJACENCY legs below — a continuation word immediately followed by
a token from the hand-written `CMD` alternation — actually do on the live corpus:

  * they MISS a continuation with prose between it and the command (*"Then prove it is the
    real gate and not a re-implementation of it: python3 scripts/control_….py"*) — **16**
    fields, every one a leg meant to run. `.6a` published **20** here and it was measured with
    `and` in the marker set — the set that leaf REJECTED five lines below, for admitting four
    prose-statement fields. Corrected at `.8` on the owner's challenge; `--json`'s
    `recovered_by_referent` was never affected, being the referent-vs-LOOSE figure;
  * they MISS any command whose name is simply absent from `CMD`, which has no `grep`, no
    `perl`, no `sed`, no `rustup`, no bare `scripts/…` and no `./target/…` — **4** fields
    that not even `LOOSE` reached, so the published `LOOSE 72` was **not an upper bound**;
  * and they FIRE on the ENGLISH words `for` and `git`, which `CMD` lists as commands.

So the alternation was `0114`-amendment-`.5c`'s *pin in disguise*, one level up: a pinned
**set** rather than a pinned value, failing the same way and just as silently. The REFERENT
leg replaces the question *"is this word a command?"* with *"does this token name something
`git ls-files` resolves?"* — a fact about the tree, which moves with it and cannot go stale
in place. `reverify_field.invocation_subjects()` owns it; the rows there are its controls.

The adjacency legs are KEPT, not replaced: they recover `Then: git grep … --
CODEBASE_ANALYSIS.md`, whose subject is a root-level file the referent leg deliberately
will not read (see that function's docstring for why the `/` is load-bearing).

THE THIRD BUCKET IS THE MAXIMAL CASE OF THE SAME DEFECT. `WHOLE_COMMAND_INERT` counts a
field whose *command region* opens a heredoc the one-line field can never terminate — a
multi-line program flattened into one YAML scalar with literal `\\n`. Nothing after the
first line runs, and that "nothing" is the entire program rather than a trailing leg.

**NOT A GATE.** The comment region is prose, which is `DOCTRINE_ENFORCEMENT.md` §9's named
blind spot, and `LOOSE` has a known false-positive class by construction. Exit status is
INSTRUMENT health: `0` it ran, `2` a floor tripped.

Usage:
    python3 scripts/reverify_inert_leg_census.py [--json] [--list]
    python3 scripts/reverify_inert_leg_census.py --self-test
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys

from reverify_field import (annotation, cards, command_region, field,
                            invocation_subjects, strip_outer_quotes)

import re

EXIT_OK = 0
EXIT_FLOOR = 2

# THE WORD-LIKE ALTERNATIVES CARRY A TRAILING WORD BOUNDARY, and the one that did not was
# reading a PREFIX of unrelated English. `for` matched `form`, `forbids`, `forbid`, `former`,
# `format`, `forty`, `forgotten`, `foreign`, `former_path` and `forbidden` — **24** non-keyword
# tokens against 45 real ones, measured over the live comment regions at
# `REVERIFY-EXECUTABILITY.14`. It put `0110` in STRICT on `forbidden-leg-exit=1`, so the ONE
# member the referent leg did not supply was a mis-tokenization.
#
# This is a LEXICAL repair and deliberately not a semantic one. `0115` documents the separate,
# larger class — the English preposition *"for"*, which really is the shell keyword as a token —
# and that stays flagged, because excluding it would mean reading intent out of a word list.
# Fixing where a token ENDS is not tuning; deciding what a token MEANS would be.
CMD = r"(?:(?:bash|python3|git|cargo|mdbook|for|env)\b|\./scripts/|[A-Z_]{4,}=)"
STRICT_RE = re.compile(r"\b(?:then|next|and then|finally|afterwards)\b[:,]?\s+"
                       r"(?:the\s+\w+\s+itself:\s*)?(" + CMD + r"\S*)", re.I)
LOOSE_RE = re.compile(r"(?:^|[\s;(])(" + CMD + r"\S*)")

# The continuation markers, kept deliberately TIGHT. `and` was measured and rejected: it
# admits four fields whose comment names a command only as a STATEMENT ("… proves it can
# fire") or cites one as provenance ("(git show 45cb334)"), which is the prose class this
# census exists to hold apart from a leg.
MARKER_RE = re.compile(r"\b(?:then|next|finally|afterwards|now)\b[:,]?\s", re.I)

# A heredoc opened in a ONE-LINE field can never be terminated: the terminator has to sit on
# a line of its own, and there is no second line.
HEREDOC_RE = re.compile(r"<<-?\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\1")


def referent_leg(ann: str) -> str | None:
    """The first subject a continuation marker points at, or None — the tree-resolved leg."""
    m = MARKER_RE.search(ann)
    if not m:
        return None
    subjects = invocation_subjects(ann[m.end():])
    return subjects[0] if subjects else None


def whole_command_inert(reverify: str) -> str | None:
    """The heredoc terminator this one-line field can never reach, or None."""
    m = HEREDOC_RE.search(command_region(reverify))
    if not m:
        return None
    body = strip_outer_quotes(reverify)
    terminator = m.group(2)
    if any(line.strip() == terminator for line in body.split("\n")[1:]):
        return None
    return terminator


def collect(corpus: list[tuple[str, str]], floors: bool = True) -> dict:
    if floors and len(corpus) < 100:
        raise SystemExit(f"inert-legs: FLOOR: only {len(corpus)} fact card(s) parsed — the "
                         "front-matter extractor is broken, not the corpus")
    rows, inert, carrying, with_comment = [], [], 0, 0
    reached_by_alternation = 0
    for path, fm in corpus:
        rv = field(fm, "reverify")
        if not rv:
            continue
        carrying += 1
        terminator = whole_command_inert(rv)
        if terminator is not None:
            inert.append({"card": path, "terminator": terminator})
        ann = annotation(rv)
        if ann is None:
            continue
        with_comment += 1
        s = STRICT_RE.search(ann)
        l = LOOSE_RE.search(ann)
        ref = referent_leg(ann)
        if s or l:
            reached_by_alternation += 1
        if s or l or ref:
            rows.append({"card": path,
                         "strict": bool(s) or bool(ref),
                         "loose": bool(s) or bool(l) or bool(ref),
                         "by_referent": bool(ref),
                         "by_adjacency": bool(s) or bool(l),
                         "first_inert": (ref or (s or l).group(1))[:48]})
    if floors and not carrying:
        raise SystemExit("inert-legs: FLOOR: 0 reverify: field parsed — the extractor is broken")
    strict = sum(1 for r in rows if r["strict"])
    # STRICT MUST BE A SUBSET OF LOOSE, or the two patterns have drifted apart and the gap
    # stops meaning what this file says it means.
    if floors and any(r["strict"] and not r["loose"] for r in rows):
        raise SystemExit("inert-legs: FLOOR: a STRICT hit is not a LOOSE hit — the predicates "
                         "have drifted and their difference no longer bounds anything")
    # THE ANTI-VACUITY FLOOR FOR THE REPAIR ITSELF. The referent leg was added because the
    # pinned alternation missed real legs; if it ever recovers nothing the alternation did
    # not already have, the repair has become inert and this file is back to reading a word
    # list while claiming to read the tree.
    recovered = sum(1 for r in rows if r["by_referent"] and not r["by_adjacency"])
    if floors and not recovered:
        raise SystemExit("inert-legs: FLOOR: the tree-resolved referent leg recovers 0 field(s) "
                         "the pinned CMD alternation missed — it is no longer doing anything")
    return {"facts": len(corpus), "carrying_reverify": carrying,
            "with_comment_region": with_comment, "strict": strict, "loose": len(rows),
            "reached_by_alternation": reached_by_alternation,
            "recovered_by_referent": recovered,
            "whole_command_inert": len(inert), "inert_commands": inert,
            "rows": rows}


def overlap(corpus: list[tuple[str, str]]) -> dict:
    """The join with `REVERIFY-EXECUTABILITY.4`'s census — DERIVED, not hand-counted.

    The two leaves ask different questions of the same line: `.4` asks *"can a reader paste
    this at all?"* and `.6` asks *"of what they paste, what does the shell reach?"* A field
    in both sets is ONE repair, and the leaf ordering exists to say so once.
    """
    import reverify_paste_fidelity_census as pf
    inert = collect(corpus)
    paste = pf.collect(corpus)
    strict = {r["card"] for r in inert["rows"] if r["strict"]}
    loose = {r["card"] for r in inert["rows"]}
    unpasteable = {r["card"] for r in paste["rows"] if r["verdict"] in pf.NOT_PASTEABLE}
    whole = {r["card"] for r in inert["inert_commands"]}
    # THE DENOMINATOR IS ASSERTED — and it is the DENOMINATOR, not the numerator. This floor
    # used to require both SETS to be non-empty, and that is a floor that FIRES ON SUCCESS:
    # `REVERIFY-EXECUTABILITY.4` repaired the pasteability class to `0 of 160`, so from
    # `.4c2` onward `--self-test` exited 1 on a repository where nothing was wrong. Measured
    # at `.14`: red at `HEAD` (`strict=15 unpasteable=0`) before this leaf changed a byte,
    # and `.4c2`'s own log recorded *"sibling censuses green"* — from the plain census, which
    # does not run this leg. **A red mode disables its own control**, and here it did so
    # silently for four commits.
    #
    # What the join actually needs is that both censuses LOOKED at a real corpus. An empty
    # numerator is then a fact about the repository — the classes are disjoint because one
    # was repaired away — and is reported rather than raised.
    if not inert["carrying_reverify"] or not paste["carrying_reverify"]:
        raise SystemExit("inert-legs: FLOOR: a census examined NOTHING — inert "
                         f"{inert['carrying_reverify']}, paste {paste['carrying_reverify']} "
                         "field(s). The extractor is broken; the join means nothing.")
    if not strict or not unpasteable:
        print(f"inert-legs: the join is EMPTY BY REPAIR, not by disjointness — strict "
              f"{len(strict)}, unpasteable {len(unpasteable)}, over "
              f"{inert['carrying_reverify']} field(s) both censuses examined.")
    return {"strict": len(strict), "unpasteable": len(unpasteable),
            "both": len(strict & unpasteable), "strict_only": len(strict - unpasteable),
            "unpasteable_only": len(unpasteable - strict),
            "union": len(strict | unpasteable), "loose_and_unpasteable": len(loose & unpasteable),
            "whole_command_inert": sorted(whole),
            "whole_command_inert_seen_by_paste_fidelity": sorted(whole & unpasteable),
            "both_cards": sorted(strict & unpasteable)}


def main() -> int:
    ap = argparse.ArgumentParser(description="census of reverify: legs written after the comment")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--list", action="store_true")
    ap.add_argument("--overlap", action="store_true",
                    help="the join with REVERIFY-EXECUTABILITY.4's paste-fidelity census")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()

    if args.overlap:
        ov = overlap(cards())
        if args.json:
            print(json.dumps(ov, indent=2, sort_keys=True))
            return EXIT_OK
        print(f"overlap: STRICT inert {ov['strict']}  ×  not-pasteable {ov['unpasteable']}")
        print(f"overlap: BOTH {ov['both']} — one repair, not two; {ov['strict_only']} inert-only, "
              f"{ov['unpasteable_only']} unpasteable-only, {ov['union']} fields to touch in all")
        print(f"overlap: WHOLE_COMMAND_INERT {len(ov['whole_command_inert'])}, of which "
              f"{len(ov['whole_command_inert_seen_by_paste_fidelity'])} is visible to .4's "
              f"parse leg — the other fails SILENTLY and is visible to neither census's "
              f"headline")
        for c in ov["whole_command_inert"]:
            seen = c in ov["whole_command_inert_seen_by_paste_fidelity"]
            print(f"    {c}   ({'flagged by .4' if seen else 'INVISIBLE to .4'})")
        return EXIT_OK

    res = collect(cards())
    if args.json:
        print(json.dumps(res, indent=2, sort_keys=True))
        return EXIT_OK
    print(f"inert-legs: {res['facts']} fact card(s); {res['carrying_reverify']} carry a "
          f"reverify:; {res['with_comment_region']} have a comment region")
    print(f"inert-legs: STRICT {res['strict']} — a continuation the author meant to be RUN, "
          f"and which the shell never reaches")
    print(f"inert-legs: LOOSE  {res['loose']} — that, or any command token in the comment, "
          f"which also catches a command merely NAMED in prose")
    print(f"inert-legs: the GAP is {res['loose'] - res['strict']} — REVERIFY-EXECUTABILITY.6a "
          f"read every one and classified it; see that leaf.")
    # THE VERDICT BESIDE THE NUMBER, because the number no longer means what its own label
    # says. `REVERIFY-EXECUTABILITY.14` read all 15 live STRICT members one at a time against
    # the definition and found **0** that a reader was meant to run: 15 of 15 carry a
    # `REVERIFY-EXECUTABILITY` amendment note, and 12 of 15 carry the literal sentence
    # *"EVERY LEG IS BEFORE THIS COMMENT"* — the sentence a repair writes to declare that
    # nothing after the marker is a leg. The predicate is flagging the assertion of its own
    # absence, because `0056` requires a repair to leave a non-silent note and the referent
    # leg reads a continuation marker plus a tracked path named in that note as prose.
    #
    # The marker set is NOT tuned to make this go away. Narrowing it to fit the corpus it is
    # measuring is the fit `.14`'s acceptance forbids, and `0075`'s precedent is to decline a
    # predicate and say why. So the count stays and the reading is printed with it.
    print("inert-legs: STRICT IS A POPULATION AT RISK, NOT A DEFECT LIST. .14 read the 15 "
          "members standing before its own lexical repair, one at a time: 0 are a leg a "
          "reader was meant to run, 15 of 15 are this tree's own repair notes, and 12 of 15 "
          "literally say 'EVERY LEG IS BEFORE THIS COMMENT' — the sentence a repair writes "
          "to declare that nothing after the marker is a leg. One of the 15 was a "
          "mis-tokenization and is gone, leaving the 14 above. The class this census exists "
          "for was EMPTIED by .6c and refilled by the notes those repairs had to write; the "
          "marker set is deliberately NOT narrowed to hide that.")
    print(f"inert-legs: PARTITION OF THE REPAIR — {res['reached_by_alternation']} field(s) "
          f"the pinned CMD alternation reaches, {res['recovered_by_referent']} it MISSED and "
          f"the tree-resolved referent leg recovers")
    print(f"inert-legs: WHOLE_COMMAND_INERT {res['whole_command_inert']} — a heredoc opened in "
          f"a one-line field, so the ENTIRE program is unreachable, not just a trailing leg:")
    for r in res["inert_commands"]:
        print(f"    {r['card']}   (waits forever for `{r['terminator']}`)")
    if args.list:
        for r in sorted(res["rows"], key=lambda x: (not x["strict"], x["card"])):
            how = "referent" if r["by_referent"] and not r["by_adjacency"] else "adjacency"
            print(f"  [{'STRICT' if r['strict'] else 'loose ':6s}] {r['card']}\n"
                  f"      first inert token: {r['first_inert']}   (found by {how})")
    return EXIT_OK


def self_test() -> int:
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:64s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    # S1 — THE MECHANISM, PROVED BY BASH RATHER THAN ASSERTED. This is the row the whole file
    # rests on: if a post-comment command DID run, there would be no class here at all.
    out = subprocess.run(["bash", "-c", "echo FIRST   # note. Then: echo SECOND"],
                         capture_output=True, text=True)
    row("S1 a command after the comment does NOT run (bash, not assertion)",
        "FIRST" in out.stdout and "SECOND" not in out.stdout,
        f"stdout={out.stdout.strip()!r}")

    live = collect(cards())
    row("S2 the live corpus parses and is not empty",
        live["facts"] >= 100 and live["carrying_reverify"] > 0,
        f"{live['facts']} cards, {live['carrying_reverify']} with a reverify")

    try:
        collect([("docs/decisions/fake.md", "answers:\n  - q\nreverify: \"true\"\n")])
        floored = False
    except SystemExit:
        floored = True
    row("S3 a corpus too small to be real is a FLOOR", floored)

    # S4 — the two predicates are not the same predicate, or reporting both is theatre.
    row("S4 STRICT is strictly smaller than LOOSE (the gap is real)",
        0 < live["strict"] < live["loose"], f"strict={live['strict']} loose={live['loose']}")

    # S5 — a command in the COMMAND region must not be counted; only the comment region is inert.
    ok_field = '"bash scripts/a.sh; bash scripts/b.sh   # both of these actually run"'
    row("S5 a second leg BEFORE the comment is not counted",
        not STRICT_RE.search(annotation(ok_field) or "")
        and not LOOSE_RE.search(annotation(ok_field) or ""),
        f"command_region={command_region(ok_field)[:40]!r}")

    # S6 — a `#` that is NOT a comment must not open a phantom region (the .7 defect).
    quoted = "\"sed -n 's/x/#/p' f; bash scripts/b.sh\""
    row("S6 a hash inside quotes opens no comment region (the .7 defect)",
        annotation(quoted) is None, f"annotation={annotation(quoted)!r}")

    # --- the tree-resolved referent leg (REVERIFY-EXECUTABILITY.6a) ---------------------

    # S7 — THE DEFECT THAT MOTIVATED THE LEG, on a constructed line rather than on one of
    # the live cards it exonerates. `perl` is not in CMD, so the adjacency legs are blind to
    # this and the referent leg must not be.
    missed = "# 0 — indistinguishable; then: perl -pi -e 's/x/y/' scripts/hygiene.sh"
    row("S7 a continuation naming a command CMD does not list is still caught",
        referent_leg(missed) == "scripts/hygiene.sh"
        and not LOOSE_RE.search(missed) and not STRICT_RE.search(missed),
        f"referent={referent_leg(missed)!r}, adjacency legs both silent")

    # S8 — and the prose it must NOT catch: a command named as a statement, with no
    # continuation marker in front of it. This is the whole reason `and` is not a marker.
    prose = "# names every tracked line; bash scripts/control_markdown_tables.sh proves it can fire"
    row("S8 a command NAMED in prose, with no continuation, is not a STRICT leg",
        referent_leg(prose) is None, f"referent={referent_leg(prose)!r}")

    # S9 — ANTI-VACUITY, in the live population: the leg must be recovering fields the pin
    # misses. `collect` floors on this too; the row is here so the sweep sees the number.
    row("S9 the referent leg recovers fields the pinned alternation missed",
        live["recovered_by_referent"] > 0,
        f"{live['recovered_by_referent']} recovered of {live['loose']} flagged")

    # S10 — the leg reads the TREE, not the wording. Starve the tracked set and it must go
    # silent; a leg that still fires is matching on shape and the claim above is false.
    import reverify_field
    saved, reverify_field._TRACKED = reverify_field._TRACKED, set()
    try:
        starved = referent_leg(missed)
    finally:
        reverify_field._TRACKED = saved
    row("S10 with the tracked set starved, the referent leg goes SILENT",
        starved is None and referent_leg(missed) == "scripts/hygiene.sh",
        "negative control: the predicate is reading git ls-files, not the string")

    # S11 — the maximal case, proved with bash rather than asserted: a heredoc opened in a
    # one-line field never terminates, so the whole program is unreachable.
    one_line = "\"python3 - <<'PY'  # note\\nprint('never runs')\\nPY\""
    out = subprocess.run(["bash", "-c", strip_outer_quotes(one_line)],
                         capture_output=True, text=True, stdin=subprocess.DEVNULL)
    row("S11 a one-line heredoc runs NOTHING and still exits 0 (bash, not assertion)",
        whole_command_inert(one_line) == "PY" and out.returncode == 0 and not out.stdout.strip(),
        f"terminator={whole_command_inert(one_line)!r} exit={out.returncode} "
        f"stdout={out.stdout.strip()!r}")

    # S12 — and a heredoc that IS terminated, on a genuinely multi-line field, is not one.
    ok_heredoc = "\"python3 - <<'PY'\nprint('runs')\nPY\""
    row("S12 a terminated heredoc in a multi-line field is NOT flagged",
        whole_command_inert(ok_heredoc) is None,
        f"terminator={whole_command_inert(ok_heredoc)!r}")

    # S13 — the join with `.4` is DERIVED and its arithmetic closes. The row used to say
    # *"and both sides are non-empty"* and the floor behind it enforced that, which made it
    # fire the moment `.4` repaired the pasteability class to zero — a floor that fails on
    # success. What has to be real is the DENOMINATOR both censuses examined; an empty
    # numerator is a fact about the repository and is reported, not raised (`.14`).
    ov = overlap(cards())
    row("S13 the overlap with .4 is derived, its arithmetic closes, and the corpus is real",
        ov["both"] + ov["strict_only"] == ov["strict"]
        and ov["both"] + ov["unpasteable_only"] == ov["unpasteable"]
        and ov["union"] == ov["strict"] + ov["unpasteable"] - ov["both"]
        and live["carrying_reverify"] > 0,
        f"both={ov['both']} union={ov['union']} over {live['carrying_reverify']} field(s)")

    # S14a — and the repaired floor must still FIRE on the thing it exists for: a census that
    # examined nothing. Without this the repair could have turned a false alarm into no alarm.
    try:
        overlap([("docs/decisions/f.md", "answers:\n  - q\nnoreverify: x\n")] * 120)
        floored_empty = False
    except SystemExit:
        floored_empty = True
    row("S14a the repaired join floor still fires when a census examined NOTHING",
        floored_empty, "a corpus of 120 cards, none carrying a reverify:")

    # S14 — THE WORD BOUNDARY, both halves. `for` must still match the shell keyword and must
    # NOT match the English words it was reading as one; the row fails if a later edit drops
    # the `\b` (the words come back) or over-tightens it (the keyword stops matching). Only
    # asserting the negative half would pass for a predicate that matches nothing at all.
    row("S14 `for` matches the keyword and NOT a longer word starting with it",
        bool(LOOSE_RE.search("; for f in a b; do echo $f; done"))
        and not LOOSE_RE.search("; form and format and forbidden-leg-exit=1 and former_path"),
        "the .14 lexical repair: 24 non-keyword tokens were being read as `for`")

    # S15 — and the same boundary in STRICT, which is where the mis-tokenization actually
    # cost a member: `0110` was STRICT on `then forbidden-leg-exit=1`.
    row("S15 STRICT does not fire on a continuation followed by a longer word",
        not STRICT_RE.search("; then forbidden-leg-exit=1, assertion 9 firing")
        and bool(STRICT_RE.search("; then git show HEAD:f")),
        "the one adjacency-only STRICT member was this accident")

    print(f"inert-legs --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_FLOOR


if __name__ == "__main__":
    sys.exit(main())
