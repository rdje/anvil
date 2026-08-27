#!/usr/bin/env python3
"""Whether the commit-subject shape gate can FIRE on a filename — and stays SILENT on every id.

`.githooks/commit-msg` is the E3 half of the work-unit-id join key: it asserts a commit subject
*starts with* one. Until decision
[`0106`](../docs/decisions/0106-a-registration-is-a-node-and-an-id-segment-starts-with-a-digit.md)
its segment class was `[0-9A-Za-z]+`, which reads `MEMORY.md` as tree `MEMORY`, segment `md` — so
a **filename** passed the shape gate and then resolved against nothing. `0106` §(b) states the
grammar as it is actually used: **a segment is a digit followed by zero or more alphanumerics.**

This control is what makes that claim re-runnable. Its rows are built to fail in both directions:

* **it FIRES** on the filename shape, on a bare `<TREE>` subject (which is what direction (b) of
  `WORK-UNIT-ID-DOMAIN-GAP.1` would have admitted, and the reason that direction was refused), and
  on a subject with no id at all;
* **it stays SILENT** on an ordinary leaf id, on the `.0` registration id `0106` §(a) reserves,
  and on every letter-suffixed form this repository actually mints — `.1b.6`, `.3b3c2`, `.66a`,
  `.4b2a`. A gate that rejected those would block most of this repository's own history.

**TWO CARRIERS, AND THE SECOND IS THE ORACLE.** The rows run twice: once against the pattern
`scripts/live_doc_inventory._hook_subject_pattern()` extracts — which is the string the
**resolution** leg also reads, so this proves the two cannot disagree — and once by **executing
the hook itself** on a real message file, because the extracted regex is a Python translation of
a bash `[[ =~ ]]` with a POSIX class and a translation is a proxy. A row that passes the proxy and
fails the oracle is the interesting failure, so both verdicts are printed per case.

**AND THE LIVE CORPUS IS THE FLOOR.** Before any case runs, the pattern is swept over every
governed-era commit subject: it must accept all but the single pinned member of
`class_limits.maintained_reference.authority_grandfathered`. A tightening that quietly rejected
real history would trip that floor rather than read as a clean control run.

**DELETE THE SUBJECT** (`0047` rung R1): the last row relaxes the leading-digit requirement back
out of the extracted pattern and requires the filename subject to be accepted again. If it is not,
the digit is not what is doing the work and every PASS above is measuring something else. No file
is mutated at any point, so `negative_control.sh`'s *the mutation did not land* cannot occur here.

Exit `0` when every row holds, `1` when a row fails, `2` when a floor trips.
"""
from __future__ import annotations

import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.join(ROOT, "scripts"))
os.chdir(ROOT)

import live_doc_inventory as L  # noqa: E402

EXIT_OK, EXIT_FAIL, EXIT_FLOOR = 0, 1, 2
HOOK = ".githooks/commit-msg"
SCRATCH = os.path.join(ROOT, ".cache", "scratch")

# (id, subject, must_be_accepted, what the row is for)
CASES: list[tuple[str, str, bool, str]] = [
    ("C1", "MEMORY.md — correct the resume pointer's closed-tree list", False,
     "a FILENAME must be rejected — the class-3 defect, and the one commit still pinned"),
    ("C2", "README — fix a typo", False,
     "a BARE tree-shaped word must be rejected — the shape direction (b) would have admitted"),
    ("C3", "fix a typo", False, "a subject with no id at all must be rejected"),
    ("C4", "WORK-UNIT-ID-DOMAIN-GAP.1c — the mechanism", True,
     "an ordinary leaf id is SILENT"),
    ("C5", "WORK-UNIT-ID-DOMAIN-GAP.0 — register the tree", True,
     "the `.0` registration id `0106` §(a) reserves is SILENT"),
    ("C6", "STRUCTURED-EMISSION-EXPANSION-2.1b.6 — three claims", True,
     "a multi-segment letter-suffixed id is SILENT"),
    ("C7", "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.3b3c2 — a class target", True,
     "a long alphanumeric segment is SILENT"),
    ("C8", "LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-5.66a — the window", True,
     "a two-digit-plus-letter segment is SILENT"),
    ("C9", "CI-GATE-HEALTH.5b : a colon separator", True,
     "the separator class is unchanged — `:` still separates when spaced"),
    ("C9b", "CI-GATE-HEALTH.5b: a colon with no space before it", False,
     "PRE-EXISTING and untouched by `0106`: the pattern requires whitespace BEFORE the "
     "separator, so an unspaced colon was already rejected — recorded here because a "
     "control that does not distinguish what a leaf changed from what it inherited will "
     "credit the leaf with the wrong property"),
    ("C10", "TT.1x.2y — a segment that starts with a digit and ends in a letter", True,
     "the grammar is a SHAPE, not a list of the ids that happen to exist"),
    ("C10b", "T.1 — a single-letter tree id", False,
     "PRE-EXISTING and untouched: `^[A-Z][A-Z0-9-]+` needs at least TWO characters of "
     "tree, so a one-letter tree was never admissible — again inherited, not gained"),
    ("C11", "MEMORY-ARCHITECTURE-DOC.4 — install enforcement", True,
     "the hook's own printed example is accepted by the hook — a message that names a "
     "rejected shape as the fix is worse than no message"),
]


def floor(msg: str) -> None:
    print(f"control-commit-msg: FLOOR: {msg}", file=sys.stderr)
    raise SystemExit(EXIT_FLOOR)


def by_pattern(pattern: re.Pattern, subject: str) -> bool:
    return bool(pattern.match(subject))


def by_hook(subject: str, path: str) -> bool:
    """Run the REAL hook on a real message file — the oracle the regex only proxies."""
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(subject + "\n\nbody\n")
    return subprocess.run(["bash", HOOK, path], capture_output=True).returncode == 0


def corpus_floor(pattern: re.Pattern) -> tuple[int, list[str]]:
    """Every governed-era subject: accepted, and the rejected ones by hash."""
    era = L._hook_era()
    governed = set(L.sh("git", "rev-list", f"{era}..HEAD").split()) | {era}
    accepted, rejected = 0, []
    for line in L.sh("git", "log", "--format=%H%x1f%s", "HEAD").splitlines():
        if not line.strip():
            continue
        h, subject = line.split("\x1f", 1)
        if h not in governed:
            continue
        if pattern.match(subject):
            accepted += 1
        else:
            rejected.append(h)
    if accepted == 0:
        floor("the hook pattern accepts 0 governed-era subjects — the extractor or the "
              "pattern is broken, not the repository")
    return accepted, rejected


def main() -> int:
    os.makedirs(SCRATCH, exist_ok=True)
    msg_path = os.path.join(SCRATCH, "control_commit_msg_subject.txt")
    if not os.access(os.path.join(ROOT, HOOK), os.X_OK):
        floor(f"{HOOK} is not executable — a mode-only regression makes every row below "
              "meaningless (NEGATIVE-CONTROL-MODE-FIDELITY)")
    pattern, ere = L._hook_subject_pattern()
    if "[0-9][0-9A-Za-z]*" not in ere:
        floor(f"{HOOK}'s segment class is {ere!r} — this control asserts the leading-digit "
              "grammar `0106` §(b) rules, and it is not there")
    print(f"control-commit-msg: pattern read from {HOOK}: {ere}")

    # ---- FLOOR: the live corpus, before any fixture --------------------------------
    accepted, rejected = corpus_floor(pattern)
    grandfathered = set(
        (L.json.load(open(os.path.join(ROOT, "docs/live-doc-registry.json"), encoding="utf-8"))
         ["class_limits"]["maintained_reference"]["authority_grandfathered"]["commits"]))
    stray = sorted(set(rejected) - grandfathered)
    print(f"control-commit-msg: governed era — {accepted} subject(s) accepted, "
          f"{len(rejected)} rejected, {len(stray)} of them NOT pinned")
    if stray:
        floor("the pattern rejects governed-era subjects that are not in the pinned "
              f"historical set: {[h[:8] for h in stray]} — a tightening that rejects real "
              "history is a defect, not a control finding")

    failed = 0
    width = max(len(c[3]) for c in CASES)
    for rid, subject, want, desc in CASES:
        got_p, got_h = by_pattern(pattern, subject), by_hook(subject, msg_path)
        ok = got_p == want and got_h == want
        failed += 0 if ok else 1
        verdict = "accepted" if want else "REJECTED"
        print(f"{'PASS' if ok else 'FAIL'}  {rid:<4} expects {verdict:<8} "
              f"pattern={'accept' if got_p else 'reject':<6} hook={'accept' if got_h else 'reject':<6} "
              f"{desc:<{width}}")
        if got_p != got_h:
            print(f"      NOTE: the extracted pattern and the hook DISAGREE on {subject!r} — "
                  "the regex translation is not faithful to the bash test")

    # ---- DELETE THE SUBJECT: relax the digit back out ------------------------------
    relaxed = re.compile(ere.replace("[0-9][0-9A-Za-z]*", "[0-9A-Za-z]+")
                            .replace("[[:space:]]", r"\s"))
    assert relaxed.pattern != pattern.pattern, "the relaxation did not land"
    revived = by_pattern(relaxed, CASES[0][1])
    failed += 0 if revived else 1
    print(f"{'PASS' if revived else 'FAIL'}  C12  expects accepted "
          f"pattern={'accept' if revived else 'reject':<6} hook=n/a    "
          "delete the subject — with the leading digit relaxed back out, the filename is "
          "accepted again, so the digit is what is doing the work")

    try:
        os.remove(msg_path)
    except OSError:
        pass
    print(f"\n{len(CASES) + 1} row(s), {failed} failed")
    return EXIT_OK if not failed else EXIT_FAIL


if __name__ == "__main__":
    try:
        sys.exit(main())
    except SystemExit:
        raise
    except Exception as exc:  # a broken control must never read as a clean run
        print(f"control-commit-msg: BROKEN: {type(exc).__name__}: {exc}", file=sys.stderr)
        sys.exit(EXIT_FLOOR)
