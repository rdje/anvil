#!/usr/bin/env python3
"""**An exact-token residue cannot see its own prefix** — the card's claim, re-derived.

WHY THIS IS A SCRIPT AND NOT A YAML LINE. The proof needs a Python program whose string
literals sit inside a shell argument, and `reverify:` is **one line** of a document whose
fields are read by stripping a single pair of outer double quotes and nothing else. The
published field wrote the wrapper as `python3 -c \\"…\\"`, which is only correct if something
applies YAML double-quoted-scalar unescaping first — **nothing in this repository does**
(`REVERIFY-EXECUTABILITY.1`). Pasted as a reader gets it, `bash` reported a syntax error and
exited **2**, so the claim below had never been re-derivable from the field at all.
`REVERIFY-EXECUTABILITY.6b` already settled the remedy: *a proof that does not fit legibly on
a YAML line becomes `scripts/reverify_<id>`* — the convention `scripts/reverify_0054.sh`
states in its own header.

THE CLAIM. `scripts/changes_recoverability_probe.py`'s `words()` tokenises on `[a-z0-9_]+`,
so it yields **whole identifiers**. `CODEBASE_ANALYSIS.md` holds `width_parameterization_prob`
and does **not** hold the bare `width_parameterization` as a token — while the *substring*
`width_parameterization` is plainly in the file, inside the longer one. So a residue computed
by exact-token subtraction reports the shorter name as *missing* from a corpus that visibly
contains it. That is the trap: the residue cannot see its own prefix.

TWO LEGS, AND THE SECOND IS WHAT MAKES THE FIRST MEAN ANYTHING. Leg 1 alone ("the token is
absent") is also satisfied by a corpus that never mentions the string; leg 2 shows the
substring **is** there, so the absence is the tokeniser's and not the corpus's.

`--self-test` pins the MECHANISM on **constructed** input (`0072`): the live tokens are a
property of a document every commit edits, so a row asserting today's tokens would expire,
while a row asserting *a tokeniser that yields whole identifiers hides every proper prefix*
cannot. Row `S0` reads the live corpus first, so a saturated instrument is caught before any
fixture is believed (`TOOLBOX.md` §7).

Exit: `0` the claim reproduces; `1` it does not; `2` the instrument could not run.

Usage:
    python3 scripts/reverify_exact_token_residue.py
    python3 scripts/reverify_exact_token_residue.py --self-test
"""

from __future__ import annotations

import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.join(ROOT, "scripts"))

CORPUS = "CODEBASE_ANALYSIS.md"
LONG = "width_parameterization_prob"
SHORT = "width_parameterization"

EXIT_OK, EXIT_CLAIM_FAILED, EXIT_CANNOT_RUN = 0, 1, 2


def tokens_of(text: str) -> set[str]:
    from changes_recoverability_probe import words
    return set(words(text))


def corpus_text() -> str:
    with open(os.path.join(ROOT, CORPUS), encoding="utf-8") as fh:
        return fh.read()


def main() -> int:
    try:
        text = corpus_text()
        toks = tokens_of(text)
    except Exception as e:                                   # noqa: BLE001 — report, never skip
        print(f"exact-token-residue: CANNOT RUN: {e}", file=sys.stderr)
        return EXIT_CANNOT_RUN

    # THE ANTI-VACUITY FLOOR. An empty token set satisfies "the short name is absent" for the
    # most uninteresting reason there is, and would read exactly like the finding.
    if len(toks) < 100:
        print(f"exact-token-residue: CANNOT RUN: {len(toks)} token(s) from {CORPUS} — the "
              "tokeniser or the corpus is broken, not the claim", file=sys.stderr)
        return EXIT_CANNOT_RUN

    matching = sorted(w for w in toks if "width_param" in w)
    substring_hits = text.count(SHORT)
    print(f"exact-token-residue: {len(toks)} token(s) in {CORPUS}")
    print(f"  leg 1  tokens containing 'width_param': {matching}")
    print(f"  leg 2  occurrences of the SUBSTRING '{SHORT}' in the file: {substring_hits}")

    ok = True
    if matching != [LONG]:
        print(f"  FAIL leg 1: expected exactly ['{LONG}']", file=sys.stderr)
        ok = False
    if SHORT in toks:
        print(f"  FAIL leg 1: '{SHORT}' IS a token — the residue would see it", file=sys.stderr)
        ok = False
    if substring_hits < 1:
        print(f"  FAIL leg 2: the substring is absent, so leg 1's silence proves nothing",
              file=sys.stderr)
        ok = False
    print("exact-token-residue: " + ("the claim reproduces — an exact-token residue cannot see "
                                     "its own prefix" if ok else "THE CLAIM DID NOT REPRODUCE"))
    return EXIT_OK if ok else EXIT_CLAIM_FAILED


def self_test() -> int:
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:58s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    # S0 — the LIVE subject clears the floor before any constructed row is read.
    try:
        live = tokens_of(corpus_text())
    except Exception as e:                                   # noqa: BLE001
        print(f"exact-token-residue: CANNOT RUN: {e}", file=sys.stderr)
        return EXIT_CANNOT_RUN
    row("S0 the live corpus tokenises and is not empty", len(live) >= 100, f"{len(live)} tokens")

    # S1/S2 — THE MECHANISM, on constructed input, so it cannot expire with the document.
    t = tokens_of("the knob alpha_beta appears here")
    row("S1 a whole identifier IS a token", "alpha_beta" in t)
    row("S2 its proper PREFIX is not, though the substring is present",
        "alpha" not in t and "alpha" in "the knob alpha_beta appears here",
        "this is the residue trap, in one line")

    # S3 — the converse, so S2 is not passing because the tokeniser drops everything.
    t2 = tokens_of("alpha and alpha_beta both appear")
    row("S3 the prefix IS a token when it stands alone", "alpha" in t2 and "alpha_beta" in t2,
        "so S2's absence is about tokenisation, not about vocabulary")

    # S4 — the floor can fire. A probe whose anti-vacuity guard never trips is decoration.
    row("S4 an empty corpus yields a token set under the floor", len(tokens_of("")) < 100)

    print(f"exact-token-residue --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_CANNOT_RUN


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else main())
