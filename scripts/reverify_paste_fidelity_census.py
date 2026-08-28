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

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SCAN_DIRS = ["docs/knowledge", "docs/decisions"]

EXIT_OK = 0
EXIT_FLOOR = 2

FRONT_MATTER_RE = re.compile(r"\A---\r?\n(.*?)\r?\n---\r?\n", re.S)
# `-c` then whitespace then an escaped quote. The escape can only have been intended as the
# opening delimiter of the wrapped command, so the reader's shell mis-parses it.
WRAPPER_RE = re.compile(r"-c\s+\\\"")


def field(front_matter: str, key: str) -> str:
    """The repository's own front-matter extractor (shared with the `.0` probe)."""
    m = re.search(rf"^{key}:\s*(.*?)(?=^\S|\Z)", front_matter, re.S | re.M)
    return m.group(1).strip() if m else ""


def cards() -> list[tuple[str, str]]:
    """Every fact card: a `.md` under the scan dirs with a non-empty `answers:`."""
    out = []
    for d in SCAN_DIRS:
        full = os.path.join(ROOT, d)
        if not os.path.isdir(full):
            continue
        for name in sorted(os.listdir(full)):
            if not name.endswith(".md"):
                continue
            rel = f"{d}/{name}"
            with open(os.path.join(ROOT, rel), encoding="utf-8") as fh:
                text = fh.read()
            m = FRONT_MATTER_RE.match(text)
            if m and field(m.group(1), "answers"):
                out.append((rel, m.group(1)))
    return out


def strip_outer_quotes(value: str) -> str:
    """The ONE transformation every consumer in this repository performs — no more."""
    s = value
    if s.startswith('"'):
        s = s[1:]
    if s.endswith('"'):
        s = s[:-1]
    return s


def parses(text: str) -> bool:
    """`bash -n` — a syntax check. It never executes the text."""
    r = subprocess.run(["bash", "-n"], input=text, text=True, capture_output=True)
    return r.returncode == 0


def classify(value: str) -> str:
    s = strip_outer_quotes(value)
    bad_parse = not parses(s)
    wrapper = bool(WRAPPER_RE.search(s))
    if bad_parse and wrapper:
        return "BOTH"
    if bad_parse:
        return "PARSE"
    if wrapper:
        return "WRAPPER"
    return "UNFLAGGED"


VERDICTS = ["BOTH", "PARSE", "WRAPPER", "UNFLAGGED"]
NOT_PASTEABLE = {"BOTH", "PARSE", "WRAPPER"}


def collect(corpus: list[tuple[str, str]], floors: bool = True) -> dict:
    if floors and len(corpus) < 100:
        raise SystemExit(f"paste-fidelity: FLOOR: only {len(corpus)} fact card(s) parsed — "
                         "the front-matter extractor is broken, not the corpus")
    rows = []
    for path, fm in corpus:
        rv = field(fm, "reverify")
        if not rv:
            continue
        rows.append({"card": path, "verdict": classify(rv),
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
    return {
        "facts": len(corpus),
        "carrying_reverify": len(rows),
        "not_pasteable": sum(buckets[v] for v in NOT_PASTEABLE),
        "escaped": sum(1 for r in rows if r["escaped"]),
        "escaped_unflagged": sum(1 for r in rows
                                 if r["escaped"] and r["verdict"] == "UNFLAGGED"),
        "buckets": buckets,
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
    print(f"paste-fidelity: {res['escaped']} field(s) carry an escaped quote at all; "
          f"{res['escaped_unflagged']} of those are UNFLAGGED and therefore UNCLASSIFIED")
    for r in sorted((x for x in res["rows"] if x["verdict"] in NOT_PASTEABLE),
                    key=lambda x: (VERDICTS.index(x["verdict"]), x["card"])):
        print(f"  [{r['verdict']:8s}] {r['card']}")
    return EXIT_OK


def self_test() -> int:
    """Six rows. S3 and S6 are the load-bearing pair: S3 proves the WRAPPER leg catches
    what PARSE cannot, and S6 pins this tree's own repair to the producer rather than to a
    sentence about it."""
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

    print(f"paste-fidelity --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_FLOOR


if __name__ == "__main__":
    sys.exit(main())
