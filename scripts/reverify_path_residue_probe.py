#!/usr/bin/env python3
"""A **REFUTED** gate candidate, kept runnable so the refutation is not a claim.

THE QUESTION IT WAS BUILT FOR. A fact card's `reverify:` is the one command a reader
runs instead of re-deriving the fact (`knowledge-map/KNOWLEDGE_MAP_ARCHITECTURE.md` §3).
`KNOWLEDGE-MAP` asserts the field is **PRESENT**; nothing asserts it **RUNS**, and
`TOOLBOX.md` §8 states that limit in the abstract. `BOOTSTRAP-READ-CONTRACT.3` found it
concretely: `0049`'s producer had raised `FileNotFoundError` across **269 commits**
(`e0a71bd..9c684b2^`) because it sized a list containing `CHANGES.md`, retired at `0053`.

THE CHEAP PREDICATE, AND WHY IT DOES NOT WORK. *Does every repo-relative path a
`reverify:` names still exist?* Measured over the live fact set, it fires on **16** cards
of the **157** carrying a `reverify:`, and exactly **one** of those is a defect. The other
fifteen are three kinds of false positive, none of them a tuning problem — `classify()`
below partitions them, and **the counts come from the run, not from this docstring**:

  * `CREATED` — an **output** the command makes on its way (`anvil --out
    .cache/anvil-sandbox/c.json`, `git show … > scripts/.baseline.py`);
  * `DELIBERATE` — a path that must **not** exist, because the reverify's own negative
    control points a tool at it and requires it to floor (`…-GONE.md`);
  * `PROSE_ONLY` — named in the reverify's trailing commentary rather than in its command,
    where the comment is explaining that the file was deleted;
  * `UNEXPLAINED` — the residual, and the only class that is a defect.

**THE BUCKET COUNTS WERE HAND-TALLIED THE FIRST TIME THIS PROBE WAS CITED, AND TWO OF THE
FOUR WERE WRONG** (`10/2/2/1` published against `12/2/1/1` measured). The headline — 16
fires, 1 real — survived, which is what makes the error worth recording rather than
embarrassing: a wrong sub-tally under a right headline is invisible. Run the probe.

AND THE PART THAT DECIDES IT: **the predicate does not catch `0049`**, the case it was
built for. `CHANGES.md` carries no `/`, and a path pattern that does not require a
directory separator matches ordinary prose everywhere. A predicate that is one-for-sixteen
*and* blind to its motivating case is measuring something other than its subject —
[`0055`](../docs/decisions/0055-km-evidence-citations-measured-and-the-blind-universe.md)
§(c)'s *"a predicate that passes the one case it was built for is measuring nothing"*, and
the cry-wolf shape `0075` declines a gate on.

**SO THIS IS NOT A GATE AND MUST NEVER BECOME ONE.** It is kept because the refutation is
the evidence for `REVERIFY-EXECUTABILITY`'s ruling, and a refutation nobody can re-run is
the unfalsifiable claim `0073` names. The only sound detector for this class **executes**
the command — the question `.3` owns.

Exit status is INSTRUMENT health, never the repository's: `0` it ran, `2` a floor tripped.
The fire count is printed, not returned.

Usage:
    python3 scripts/reverify_path_residue_probe.py [--json]
    python3 scripts/reverify_path_residue_probe.py --self-test
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SCAN_DIRS = ["docs/knowledge", "docs/decisions"]

EXIT_OK = 0
EXIT_FLOOR = 2

FRONT_MATTER_RE = re.compile(r"\A---\r?\n(.*?)\r?\n---\r?\n", re.S)
# A repo-relative path. REQUIRES a directory separator, and that requirement is the
# blindness documented above rather than an oversight: without it the pattern matches
# every bare `Something.md` in ordinary prose. Both choices are wrong, which is the
# finding — see the module docstring.
PATH_RE = re.compile(
    r"(?<![\w/.-])((?:[A-Za-z0-9_.-]+/)+[A-Za-z0-9_.-]+\.(?:md|sh|py|rs|json|toml|txt))"
)


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True,
                          text=True, check=False).stdout


def field(front_matter: str, key: str) -> str:
    m = re.search(rf"^{key}:\s*(.*?)(?=^\S|\Z)", front_matter, re.S | re.M)
    return m.group(1).strip() if m else ""


def facts() -> list[tuple[str, str]]:
    """Every fact card: a tracked `.md` under the scan dirs with a non-empty `answers:`."""
    out = []
    for d in SCAN_DIRS:
        full = os.path.join(ROOT, d)
        if not os.path.isdir(full):
            continue
        for name in sorted(os.listdir(full)):
            if not name.endswith(".md"):
                continue
            rel = f"{d}/{name}"
            text = open(os.path.join(ROOT, rel), encoding="utf-8").read()
            m = FRONT_MATTER_RE.match(text)
            if m and field(m.group(1), "answers"):
                out.append((rel, m.group(1)))
    return out


# The four ways a fire is explained. Vocabulary REUSED from scripts/measure_km_evidence.py,
# whose classified-citation census draws the same distinction and whose residual class is
# likewise the only one that is a defect — one meaning of "unexplained", not two.
#
# THIS CLASSIFIER IS A READING AID OVER AN ALREADY-REFUTED PREDICATE, NOT A GATE, and it
# exists for one reason: the bucket counts were HAND-TALLIED when this probe was first cited
# and TWO OF THE FOUR WERE WRONG. A number a human counts off a listing is a number that will
# be wrong; the producer emits them now.
def classify(reverify: str, missing: str) -> str:
    if missing.endswith("-GONE.md"):
        # The reverify's own negative control: it points a tool at a path that must NOT exist
        # and requires it to floor. The absence is the assertion.
        return "DELIBERATE"
    if re.search(r"(>\s*|--out\s+|--log\s+|-o\s+)" + re.escape(missing), reverify) or \
       re.search(r"--out\s+\S*" + re.escape(os.path.dirname(missing)), reverify):
        return "CREATED"          # an output the command makes on its way
    if missing not in reverify.split("#", 1)[0]:
        return "PROSE_ONLY"       # named in the trailing commentary, not in the command
    return "UNEXPLAINED"          # the only class that is a defect


def collect(cards: list[tuple[str, str]], tracked: set[str], floors: bool = True) -> dict:
    if floors and len(cards) < 100:
        raise SystemExit(f"reverify-residue: FLOOR: only {len(cards)} fact card(s) parsed — "
                         "the front-matter extractor is broken, not the corpus")
    carrying, rows = 0, []
    for path, fm in cards:
        rv = field(fm, "reverify")
        if not rv:
            continue
        carrying += 1
        missing = sorted({q for q in PATH_RE.findall(rv)
                          if q not in tracked and not os.path.exists(os.path.join(ROOT, q))})
        if missing:
            rows.append({"card": path, "missing": missing,
                         "verdict": classify(" ".join(rv.split()), missing[0])})
    if floors and not carrying:
        raise SystemExit("reverify-residue: FLOOR: 0 reverify: field parsed across "
                         f"{len(cards)} cards — the field extractor is broken")
    buckets: dict[str, int] = {}
    for r in rows:
        buckets[r["verdict"]] = buckets.get(r["verdict"], 0) + 1
    # THE DENOMINATOR IS ASSERTED, never inferred: an empty comparison reports agreement, and
    # a bucket table that does not sum to the fire count has silently dropped a row.
    if sum(buckets.values()) != len(rows):
        raise SystemExit("reverify-residue: FLOOR: buckets sum to "
                         f"{sum(buckets.values())} against {len(rows)} fires — a row was lost")
    return {"facts": len(cards), "carrying_reverify": carrying,
            "fires": len(rows), "buckets": buckets, "rows": rows}


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    tracked = set(git("ls-files").split())
    if args.self_test:
        return self_test(tracked)

    res = collect(facts(), tracked)
    if args.json:
        print(json.dumps(res, indent=2, sort_keys=True))
        return EXIT_OK
    print(f"reverify-residue: {res['facts']} fact card(s); {res['carrying_reverify']} carry a "
          f"reverify:; {res['fires']} name a path that does not exist")
    print("reverify-residue: THIS IS A REFUTED PREDICATE — hand-classified, 1 of the fires is a "
          "real dead producer and it does NOT include 0049, the case it was built for. "
          "Read the module docstring before citing this number.")
    order = ["UNEXPLAINED", "PROSE_ONLY", "DELIBERATE", "CREATED"]
    print("reverify-residue: buckets — " + "  ".join(
        f"{k} {res['buckets'].get(k, 0)}" for k in order)
        + "   (UNEXPLAINED is the only class that is a defect)")
    for r in sorted(res["rows"], key=lambda x: order.index(x["verdict"])):
        print(f"  [{r['verdict']:11s}] {r['card']}\n      missing: {', '.join(r['missing'])}")
    return EXIT_OK


def self_test(tracked: set[str]) -> int:
    """Five rows. S3 is the one that matters: the refutation must reproduce."""
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:66s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    live = collect(facts(), tracked)
    row("S1 the live corpus parses and the extractor is not empty",
        live["facts"] >= 100 and live["carrying_reverify"] > 0,
        f"{live['facts']} facts, {live['carrying_reverify']} with a reverify")

    # S2 — the FLOOR fires. A corpus of one card must refuse rather than report a
    # comfortable zero, which is the failure mode this whole class is about.
    try:
        collect(facts()[:1], tracked)
        row("S2 a starved corpus trips the floor", False, "no floor raised")
    except SystemExit as e:
        row("S2 a starved corpus trips the floor", "FLOOR" in str(e), str(e)[:60])

    # S3 — THE REFUTATION REPRODUCES, and it is the reason this file is tracked. The
    # predicate must stay blind to a bare `CHANGES.md`: that blindness is the finding,
    # so a future edit that "fixes" the pattern here has changed the claim, not a bug.
    bare = PATH_RE.findall("L=['README.md','ROADMAP.md','CHANGES.md']")
    row("S3 the predicate is blind to a bare filename (the 0049 case)",
        bare == [], f"matched {bare!r}, expected []")

    # S4 — the buckets are DERIVED and sum to the fire count. Added because the first citation
    # of this probe HAND-TALLIED them and got two of four wrong.
    row("S4 the buckets are derived and sum to the fire count",
        sum(live["buckets"].values()) == live["fires"],
        f"{live['buckets']} = {live['fires']}")

    # S5 — the classifier is not a constant, and the discriminating half is asserted on a
    # CONSTRUCTED fixture rather than on a live card.
    #
    # THIS ROW USED TO PIN `0051` AS THE UNEXPLAINED INSTANCE, AND THE REPAIR THIS TREE EXISTS
    # TO MAKE IS WHAT INVALIDATED IT (`REVERIFY-EXECUTABILITY.1`). That is not a bug in the
    # classifier — `0051` now names the deleted script only in its trailing amendment note, so
    # `PROSE_ONLY` is the CORRECT verdict — it is `.2`'s severity class, a control whose
    # EXPECTATION was superseded, landing inside `.0`'s own control. A row pinned to a live
    # defect goes red the day the defect is fixed, which trains a reader to ignore it. So the
    # discrimination is asserted where a repair cannot reach it, and only the shape of the live
    # partition is read off the corpus.
    gone = "docs/nowhere/absent.md"
    in_command = f"python3 tool.py {gone}   # a note that says nothing about it"
    in_comment = f"python3 tool.py --check   # {gone} was deleted at 0053"
    row("S5 a missing path INSIDE the command is UNEXPLAINED (constructed fixture)",
        classify(in_command, gone) == "UNEXPLAINED", classify(in_command, gone))
    row("S5b the same path ONLY in the comment is PROSE_ONLY, not a defect",
        classify(in_comment, gone) == "PROSE_ONLY", classify(in_comment, gone))
    verdicts = {r["card"]: r["verdict"] for r in live["rows"]}
    row("S5c the live partition is not constant",
        len(set(verdicts.values())) > 1,
        f"{len(set(verdicts.values()))} distinct verdict(s) over {len(verdicts)} fire(s); "
        f"UNEXPLAINED={sum(1 for v in verdicts.values() if v == 'UNEXPLAINED')}")

    print(f"\nreverify_path_residue_probe: {passed}/{passed + failed} PASS")
    return EXIT_OK if failed == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
