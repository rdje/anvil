#!/usr/bin/env python3
"""**A `reverify:` that only runs after an unescape nobody performs** — measured.

THE CLASS, AND HOW IT WAS FOUND. `REVERIFY-EXECUTABILITY.1` was registered to repair one
producer that ran a deleted script. While repairing it, the field turned out to be
unrunnable for a *second*, independent reason that no leaf had named: the published text
of `0051`'s `reverify:` was

    reverify: "bash -c \\"grep -qE '…' MEMORY.md && … \\""

and those `\\"` escapes are only correct if something applies **YAML double-quoted-scalar
unescaping** before the text reaches a shell. **Nothing in this repository does.** Every
consumer of the field is line- or regex-based: `knowledge-map/scripts/gen_knowledge_map.sh`
strips **one** leading and **one** trailing `"` and nothing else (`strip()`),
`knowledge-map/scripts/check_knowledge_map.sh` is awk and only asserts the key is
**present**, and no script in the tree imports a YAML parser for front matter. So the
transformation a reader can actually perform is *strip the outer quotes*, and under that
reading a `\\"` is a **literal quote character** rather than a delimiter: the reader's
shell splits `bash -c \\"grep` into `bash`, `-c`, `"grep`, and the command is destroyed
before the first program runs.

WHY THIS IS NOT THE SAME DEFECT AS `.0`'s. `.0` measured producers whose **paths** had gone
missing — a command that runs and then fails. This one **never becomes a command at all**,
and it fails identically on the day it is written, so no retirement, deletion or drift is
needed to break it and no `git` interval bounds it.

THE TWO LEGS, AND WHY BOTH. Each is *sufficient* to prove non-pasteability and neither is
necessary, so the reported number is their **union**:

  * `PARSE`   — `bash -n` on the stripped text **fails outright**. Loud, and cheap.
  * `WRAPPER` — the stripped text contains `-c` followed by an escaped quote, so the
    escape was certainly meant as a **delimiter**. This leg exists because `PARSE` alone
    under-counts, and `0051` is the proof: its published field **parses** — the nested
    `bash -c` defers the breakage to run time — and still cannot run.

A BUCKET SAYS HOW A FIELD WAS CAUGHT; A CAUSE SAYS WHAT IS WRONG WITH IT — and they are
not the same question. `REVERIFY-EXECUTABILITY.4` was registered on the assumption that
every unpasteable field carries the escape defect above. Measured at `.4a` over the 13 that
survive `.9`: **6** do, and the other **7** carry no escape anywhere — they fail because
unquoted PROSE sits in the region the shell executes, which is the mirror of `.6`'s class
(there, commands after the first `#` are never reached; here, prose before it is run). The
two take different repairs, so the census reports the partition rather than leaving a reader
to infer one cause from one headline. See the CAUSE PARTITION block below.

THE HEADLINE IS A LOWER BOUND AND IS PRINTED AS ONE. `UNFLAGGED` does **not** mean *runs*;
it means *neither cheap leg fired*. The only sound test is **executing** the command, which
is `REVERIFY-EXECUTABILITY.3`'s open question and is deliberately not attempted here — 157
arbitrary commands build corpora and write files.

**NOT A GATE, and it must not become one without `.3` ruling first.** Exit status is
INSTRUMENT health, never the repository's: `0` it ran, `2` a floor tripped or `bash` is
unavailable — never a silent skip, because a census that quietly stops measuring keeps
printing a headline.

Usage:
    python3 scripts/reverify_paste_fidelity_census.py [--json]
    python3 scripts/reverify_paste_fidelity_census.py --self-test
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys

from reverify_field import cards, command_region, field, strip_outer_quotes

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SCAN_DIRS = ["docs/knowledge", "docs/decisions"]

EXIT_OK = 0
EXIT_FLOOR = 2

# `-c` then whitespace then an escaped quote. The escape can only have been intended as the
# opening delimiter of the wrapped command, so the reader's shell mis-parses it.
WRAPPER_RE = re.compile(r"-c\s+\\\"")








def parses(text: str) -> bool:
    """`bash -n` — a syntax check. It never executes the text."""
    r = subprocess.run(["bash", "-n"], input=text, text=True, capture_output=True)
    return r.returncode == 0


def classify(value: str) -> str:
    s = strip_outer_quotes(value)
    bad_parse = not parses(s)
    # THE WRAPPER LEG READS ONLY THE COMMAND REGION (`REVERIFY-EXECUTABILITY.7`). It searched the
    # WHOLE line until `2026-08-28`, so an escape sitting in the trailing COMMENT — prose quoting a
    # command, which the shell never parses — counted as a broken wrapper. Measured: 4 of the 17
    # WRAPPER/BOTH rows were that, and the published headline was 30 where it should read 26.
    wrapper = bool(WRAPPER_RE.search(command_region(value)))
    if bad_parse and wrapper:
        return "BOTH"
    if bad_parse:
        return "PARSE"
    if wrapper:
        return "WRAPPER"
    return "UNFLAGGED"


VERDICTS = ["BOTH", "PARSE", "WRAPPER", "UNFLAGGED"]
NOT_PASTEABLE = {"BOTH", "PARSE", "WRAPPER"}


# ---------------------------------------------------------------------------
# THE CAUSE PARTITION — added at `REVERIFY-EXECUTABILITY.4a`.
#
# WHY A HEADLINE IS NOT ENOUGH HERE. The buckets above say *how the field was caught*
# (`PARSE`, `WRAPPER`, `BOTH`); they do not say *what is wrong with it*, and `.4` was
# registered on the assumption that the answer is always the same one — an escape written
# for a YAML unescape no consumer performs. Measured over the 13 that survive `.9`, that
# assumption holds for **6**: the other **7** carry no escape at all and fail because
# unquoted PROSE sits in the region the shell executes. Two causes, two repairs, and a
# leaf ordering that assumed one.
#
# THE LABEL IS EARNED BY AN EXPERIMENT RATHER THAN BY A PATTERN. `ESCAPE` is not *"the
# command region contains a `\"`"* — that is a shape. It is *"replacing every `\"` with a
# real quote makes the stripped text parse"*, which is the claim the label makes. A field
# carrying an escape that is NOT the reason it fails therefore lands `MIXED`, not `ESCAPE`,
# and cannot be silently attributed to the class `.4b` repairs. `MIXED` reads 0 today; that
# is a MEASUREMENT, not a branch designed out of existence, and row `S9` keeps it reachable.
# ---------------------------------------------------------------------------

CAUSES = ["ESCAPE", "PROSE", "MIXED"]


def unescape(text: str) -> str:
    """Apply the YAML double-quoted-scalar unescape that NOTHING in this repository does.

    Used only to ask a counterfactual — *would this field parse if the escape layer the
    author assumed had actually been applied?* — never to transform a field for a reader.
    """
    return text.replace('\\"', '"')


def cause(value: str) -> str | None:
    """Why an unpasteable field is unpasteable, or None if it is pasteable."""
    s = strip_outer_quotes(value)
    if classify(value) == "UNFLAGGED":
        return None
    escaped = '\\"' in command_region(value)
    healed = parses(unescape(s))
    if escaped and healed:
        return "ESCAPE"
    if escaped:
        return "MIXED"
    return "PROSE"


def tally_causes(rows: list[dict], not_pasteable: int, floors: bool = True) -> dict[str, int]:
    """The cause partition, summed against the headline it sits beneath.

    A SUB-TALLY UNDER A RIGHT TOTAL IS THIS TREE'S OWN RECURRING ERROR — `.0` published
    `10/2/2/1` for a partition that measured `12/2/1/1` while its headline stayed correct,
    which is exactly why nobody looked. So the partition is summed here rather than in a
    reader's head.

    AND THE FLOOR HAS A REAL FIRING PATH, which is what separates it from the
    by-construction pass `TOOLBOX.md` §10 refuses to print as `fits`: the tally counts
    **only** the labels declared in `CAUSES`, so a `cause()` that ever returns an unlisted
    label — or `None` for a field the buckets already called unpasteable — drops a row here
    and the sum stops matching. Row `S12` fires it on a constructed row list, so the floor
    is demonstrably live rather than merely present.
    """
    causes = {c: sum(1 for r in rows if r["cause"] == c) for c in CAUSES}
    if floors and sum(causes.values()) != not_pasteable:
        raise SystemExit(f"paste-fidelity: FLOOR: causes sum to {sum(causes.values())} "
                         f"against {not_pasteable} unpasteable field(s) — a row carries a "
                         f"cause outside {CAUSES}, or none at all")
    return causes


def collect(corpus: list[tuple[str, str]], floors: bool = True) -> dict:
    if floors and len(corpus) < 100:
        raise SystemExit(f"paste-fidelity: FLOOR: only {len(corpus)} fact card(s) parsed — "
                         "the front-matter extractor is broken, not the corpus")
    rows = []
    for path, fm in corpus:
        rv = field(fm, "reverify")
        if not rv:
            continue
        rows.append({"card": path, "verdict": classify(rv), "cause": cause(rv),
                     "escaped": '\\"' in strip_outer_quotes(rv)})
    if floors and not rows:
        raise SystemExit("paste-fidelity: FLOOR: 0 reverify: field parsed across "
                         f"{len(corpus)} cards — the field extractor is broken")
    buckets = {v: 0 for v in VERDICTS}
    for r in rows:
        buckets[r["verdict"]] += 1
    # THE DENOMINATOR IS ASSERTED, never inferred: an empty comparison reports agreement.
    if sum(buckets.values()) != len(rows):
        raise SystemExit(f"paste-fidelity: FLOOR: buckets sum to {sum(buckets.values())} "
                         f"against {len(rows)} fields — a row was lost")
    not_pasteable = sum(buckets[v] for v in NOT_PASTEABLE)
    causes = tally_causes(rows, not_pasteable, floors)
    return {
        "facts": len(corpus),
        "carrying_reverify": len(rows),
        "not_pasteable": not_pasteable,
        "escaped": sum(1 for r in rows if r["escaped"]),
        "escaped_unflagged": sum(1 for r in rows
                                 if r["escaped"] and r["verdict"] == "UNFLAGGED"),
        "buckets": buckets,
        "causes": causes,
        "rows": rows,
    }


def require_bash() -> None:
    if shutil.which("bash") is None:
        raise SystemExit("paste-fidelity: FLOOR: no bash on PATH, so the PARSE leg cannot "
                         "run. This is exit 2 and NOT a clean census — a half-measured "
                         "corpus reported as a headline is the failure this file exists for.")


def main() -> int:
    ap = argparse.ArgumentParser(description="census of reverify: fields that cannot be "
                                             "pasted verbatim")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    require_bash()
    if args.self_test:
        return self_test()

    res = collect(cards())
    if args.json:
        print(json.dumps(res, indent=2, sort_keys=True))
        return EXIT_OK

    print(f"paste-fidelity: {res['facts']} fact card(s); {res['carrying_reverify']} carry a "
          f"reverify:; {res['not_pasteable']} CANNOT be pasted verbatim")
    print("paste-fidelity: that figure is a LOWER BOUND. UNFLAGGED means neither cheap leg "
          "fired, NOT that the command runs — only executing it proves that, which is "
          "REVERIFY-EXECUTABILITY.3's open question.")
    print("paste-fidelity: buckets — " + "  ".join(f"{v} {res['buckets'][v]}" for v in VERDICTS))
    print("paste-fidelity: causes  — " + "  ".join(f"{c} {res['causes'][c]}" for c in CAUSES)
          + "   (a bucket says how it was CAUGHT; a cause says what is WRONG with it — "
            "ESCAPE is repaired by dropping the escape layer, PROSE by moving prose behind "
            "the single trailing #, and they are different repairs)")
    print(f"paste-fidelity: {res['escaped']} field(s) carry an escaped quote at all; "
          f"{res['escaped_unflagged']} of those are UNFLAGGED and therefore UNCLASSIFIED")
    for r in sorted((x for x in res["rows"] if x["verdict"] in NOT_PASTEABLE),
                    key=lambda x: (VERDICTS.index(x["verdict"]), x["card"])):
        print(f"  [{r['verdict']:8s}] [{r['cause']:6s}] {r['card']}")
    return EXIT_OK


def self_test() -> int:
    """Twelve rows. S3 and S6 are the load-bearing pair for the BUCKETS: S3 proves the
    WRAPPER leg catches what PARSE cannot, and S6 pins this tree's own repair to the
    producer rather than to a sentence about it. S9 is the load-bearing row for the CAUSES:
    it keeps `MIXED` reachable on a corpus where it reads 0, so a later field carrying both
    defects cannot be absorbed into `ESCAPE` without anything saying so."""
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:70s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    live = collect(cards())
    row("S1 the live corpus parses and the extractor is not empty",
        live["facts"] >= 100 and live["carrying_reverify"] > 0,
        f"{live['facts']} cards, {live['carrying_reverify']} with a reverify")

    # S2 — the FLOOR fires. A one-card corpus must refuse rather than report a headline.
    try:
        collect([("docs/decisions/fake.md", "answers:\n  - q\nreverify: \"true\"\n")])
        floored = False
    except SystemExit:
        floored = True
    row("S2 a corpus too small to be real is a FLOOR, not a clean census", floored)

    # S3 — THE ROW THAT DECIDES IT. A wrapped field that PARSES cleanly and is still
    # unrunnable. If this ever reads PARSE or UNFLAGGED, the two legs have collapsed into
    # one and the headline has silently become the parse count.
    wrapped = '"bash -c \\"echo hello\\""'
    row("S3 a -c wrapper that PARSES is still caught (the leg PARSE cannot see)",
        classify(wrapped) == "WRAPPER" and parses(strip_outer_quotes(wrapped)),
        f"verdict={classify(wrapped)}")

    # S4 — the PARSE leg fires on its own subject.
    broken = '"echo \'unbalanced"'
    row("S4 an unbalanced quote is PARSE", classify(broken) == "PARSE",
        f"verdict={classify(broken)}")

    # S5 — the classifier is NOT constant: a clean field must come back UNFLAGGED.
    clean = "\"grep -q foo README.md && echo 'ok: present'\""
    row("S5 a clean single-quoted field is UNFLAGGED (the classifier is not constant)",
        classify(clean) == "UNFLAGGED", f"verdict={classify(clean)}")

    # S6 — this tree's own repair, asserted by the producer. `0051`'s field was the
    # motivating instance; after REVERIFY-EXECUTABILITY.1 it must be UNFLAGGED, and a
    # later edit that re-wraps it goes RED here rather than passing unnoticed.
    target = "docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md"
    hit = [(p, fm) for p, fm in cards() if p == target]
    verdict = classify(field(hit[0][1], "reverify")) if hit else "MISSING"
    row("S6 0051's repaired field is pasteable (the leaf this census was built by)",
        verdict == "UNFLAGGED", f"card={'found' if hit else 'MISSING'} verdict={verdict}")

    # --- the cause partition (REVERIFY-EXECUTABILITY.4a) -------------------------------
    # Every row below is a CONSTRUCTED fixture (`0047` rung R1), never a live card: `.1` had
    # to repair a sibling probe whose row was pinned to a live defect and went red the day
    # the defect was fixed, and `.4b`/`.4c` exist precisely to empty these classes.

    # S7 — ESCAPE. The escape is the whole defect: unescaping it makes the text parse.
    esc = '"python3 -c \\"print(1)\\""'
    row("S7 an escape that is the WHOLE defect is ESCAPE (unescaping heals it)",
        cause(esc) == "ESCAPE" and parses(unescape(strip_outer_quotes(esc))),
        f"cause={cause(esc)}")

    # S8 — PROSE. No escape anywhere, and the reason it fails is unquoted prose sitting in
    # the region the shell executes. This is the class `.4`'s registration did not name.
    pro = '"bash scripts/hygiene.sh   (the lint pair, on CI\'s toolchain)"'
    row("S8 unquoted prose in the command region is PROSE (no escape involved)",
        cause(pro) == "PROSE" and '\\"' not in command_region(pro),
        f"cause={cause(pro)}")

    # S9 — MIXED, AND IT IS THE ROW THAT KEEPS THE THIRD CLASS HONEST. `MIXED` reads 0 on
    # the live corpus, so without this row the branch would be unreachable and `ESCAPE`
    # would silently absorb any future field carrying both defects — the vacuous pass
    # `DOCTRINE_ENFORCEMENT.md` §9 measures. Deleting the subject must change the verdict.
    mix = '"python3 -c \\"print(1)\\"   (and then read the report)"'
    row("S9 an escape PLUS prose is MIXED, not ESCAPE (the third class is reachable)",
        cause(mix) == "MIXED" and not parses(unescape(strip_outer_quotes(mix))),
        f"cause={cause(mix)}")

    # S10 — a pasteable field has NO cause, so the partition cannot quietly become a
    # relabelling of the whole corpus.
    row("S10 a pasteable field carries no cause (the partition is scoped to the defects)",
        cause(clean) is None, f"cause={cause(clean)}")

    # S11 — the live partition sums to the live headline, so the floor is REACHED on the
    # real corpus rather than only defined.
    row("S11 the live causes sum to the live unpasteable count",
        sum(live["causes"].values()) == live["not_pasteable"],
        f"{live['causes']} sum to {sum(live['causes'].values())} "
        f"against {live['not_pasteable']}")

    # S12 — AND THE FLOOR FIRES. Without this row S11 is a by-construction pass: `cause()`
    # returns None on exactly the fields the buckets call pasteable, so today the two sides
    # cannot disagree. A constructed row list carrying a label outside `CAUSES` is the
    # firing path, and it is what makes S11 a floor instead of a restatement.
    try:
        tally_causes([{"cause": "SOMETHING-ELSE"}], 1)
        fired = False
    except SystemExit:
        fired = True
    row("S12 a cause outside the declared set trips the floor (S11 can fail)", fired)

    print(f"paste-fidelity --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_FLOOR


if __name__ == "__main__":
    sys.exit(main())
