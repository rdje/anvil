#!/usr/bin/env python3
"""Census every tracked instrument for an assertion PINNED to a git-derived count.

LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.25, second half. `.20` deleted three git-derived
tallies from `docs/live-doc-registry.json` on decision
[`0051`](../docs/decisions/0051-the-resume-pointer-is-updated-when-resumable-state-changes.md):
a count of commits is a property of *history*, and the commit that writes it is one of the
commits it counts, so the literal is **stale on arrival**. `.25` found the same shape alive
in a control — `control_task_collection_seal_probe.py` row `L4`, pinned at 222, re-pinned
to 455, red one commit later at 576 — and asks the wider question this script answers:

    ONE INSTANCE IS A BUG; A CLASS IS A FINDING. Which other tracked instruments assert a
    literal against a number that git history moves?

METHOD, and its two halves are deliberately different in kind.

  * REACH is DERIVED and transitive. A file reaches git if it runs `git` itself, or if it
    imports (Python) or invokes (shell) a tracked script that does. The closure is
    computed, not listed — the `.8a2`/`.8b` lesson that a curated source set hides exactly
    the omission nobody thought of.
  * PINS are EXTRACTED, and their SIGN is what matters. A literal `0`/`1`/`True`/`False`
    in an assertion is almost always a STRUCTURAL claim ("this costs nothing", "these
    partition") — the shape row `M` and rows `H`/`L` legitimately use. A literal >= 2 is a
    MAGNITUDE, and a magnitude asserted inside a git-reaching instrument is the candidate
    this census exists to surface.

WHAT THIS SCRIPT DOES NOT DO, and the boundary is the point. It does not decide that a
candidate is wrong: a magnitude can be pinned to something git reports but history cannot
move (a frozen revision's own line count, an archive digest). Classification is a human
judgement recorded in the owning leaf; this script bounds the set that judgement has to
cover, and fails closed if it cannot read its own universe.

ITS ONE BLIND SPOT, STATED RATHER THAN DISCOVERED LATER. An assertion is recognised by
shape: a Python `assert` statement, a call whose function name contains `assert`, or one
of the shell test/`expect` forms. A future control that asserts through a helper named
something else — `expect_eq`, `must_be` — is invisible here. That is a naming convention
this repository already follows everywhere (`assert_eq`), not a guarantee; widen the
predicate rather than trusting a clean run if the convention ever changes.

Deterministic: no clock, no randomness, no network. Reads the repository and git;
mutates nothing (DOCTRINE_ENFORCEMENT.md §4). Paths are repository-root-relative.
"""

from __future__ import annotations

import argparse
import ast
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# A magnitude, not a structural claim. 0/1 assert "nothing" / "exactly one" and are the
# shape a partition or an emptiness proof legitimately uses; 2+ is a tally.
MAGNITUDE_FLOOR = 2

# `git` as a command, not as a word: `git log`, `subprocess.run(["git", ...])`, `sh("git",
# ...)`. The trailing boundary keeps `git_message_brief` and `.githooks` out.
GIT_CALL = re.compile(r"""(?:^|[\s"'(\[/])git(?:[\s"',)\]]|$)""")

# Shell assertion shapes. `-eq`/`-ne`/`-gt`/`-lt`/`-ge`/`-le` are test(1); `expect N` and
# `!= N` cover the row-table style the repository's shell controls use.
SH_PIN = re.compile(r"(?:-(?:eq|ne|gt|lt|ge|le)\s+|expect\s+|[!=]=\s*)(\d+)\b")

# A local import in a tracked script: `import foo`, `from foo import bar`.
PY_IMPORT = re.compile(r"^\s*(?:from|import)\s+([A-Za-z_][A-Za-z0-9_]*)", re.M)


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True,
                          text=True).stdout


def tracked_scripts() -> list[str]:
    """The universe: EVERY tracked executable-shaped file in the repository — `.py`, `.sh`,
    or anything carrying a shebang — wherever it lives.

    NOT `scripts/`, and not a list of controls. `.8a2` scored a recoverability probe
    against a curated source set, closed with *"src/ was NOT in the coverage set"*, and
    `.8b` had to re-run it against `git ls-files`, moving the headline from 15.4 % to
    9.8 %. The fix was not a longer curated list — the next omission is as invisible as
    the last — it was to stop curating and ask the tree. So this universe reaches
    `.githooks/`, `.github/`, and anywhere else a future instrument is written.
    """
    out = []
    for path in sh("git", "ls-files").splitlines():
        if not path:
            continue
        if path.endswith((".py", ".sh")):
            out.append(path)
            continue
        full = os.path.join(ROOT, path)
        try:
            with open(full, "rb") as fh:
                if fh.read(2) == b"#!":
                    out.append(path)
        except OSError:
            continue
    return sorted(out)


def read(path: str) -> str:
    with open(os.path.join(ROOT, path), encoding="utf-8", errors="replace") as fh:
        return fh.read()


def direct_git(text: str) -> bool:
    return any(GIT_CALL.search(line) for line in text.splitlines()
               if not line.lstrip().startswith("#"))


def edges(path: str, text: str, universe: set[str]) -> set[str]:
    """Tracked scripts this one reaches: python imports by module name, shell by path."""
    out: set[str] = set()
    if path.endswith(".py"):
        for mod in PY_IMPORT.findall(text):
            cand = "scripts/%s.py" % mod
            if cand in universe and cand != path:
                out.add(cand)
    for cand in universe:
        if cand != path and cand in text:
            out.add(cand)
    return out


def reaches_git(universe: list[str], bodies: dict[str, str]) -> dict[str, str]:
    """Transitive closure. Value is 'direct', or the reached script for an indirect hit."""
    uset = set(universe)
    verdict = {p: "direct" for p in universe if direct_git(bodies[p])}
    graph = {p: edges(p, bodies[p], uset) for p in universe}
    changed = True
    while changed:                      # tiny graph; a fixpoint loop beats a topo sort
        changed = False
        for p in universe:
            if p in verdict:
                continue
            for q in sorted(graph[p]):
                if q in verdict:
                    verdict[p] = "via %s" % q
                    changed = True
                    break
    return verdict


def py_pins(path: str, text: str) -> list[dict]:
    """Integer literals sitting in an assertion position, via the AST (never a regex over
    source: a regex cannot tell an assertion's argument from a slice index)."""
    try:
        tree = ast.parse(text)
    except SyntaxError as exc:
        raise SystemExit("census: %s does not parse: %s" % (path, exc))
    hits: list[dict] = []

    def literals(node: ast.AST) -> list[int]:
        """Integer literals that are part of the CLAIM, pruning two shapes that are not.

        FOUND BY THIS CENSUS RUNNING ON ITSELF, which is the only reason it is here: the
        first run reported `control_task_collection_seal_probe.py` row `L4` as carrying a
        pinned `2`, and the `2` was the subscript in `{live[2]}` inside the row's own
        description — the exact confusion this file's docstring accuses a regex of, in the
        AST version that was supposed to be immune. So:
          * a SUBSCRIPT INDEX (`live[2]`, `[:42]`) addresses a value, it does not assert one;
          * an F-STRING or plain string argument is the row's PROSE. A number a human wrote
            into a sentence is reported to a reader, never compared to anything.
        Pruning both is what keeps a candidate list worth classifying by hand.
        """
        found: list[int] = []
        stack = [node]
        while stack:
            cur = stack.pop()
            if isinstance(cur, (ast.JoinedStr, ast.Str if hasattr(ast, "Str") else ast.JoinedStr)):
                continue
            if isinstance(cur, ast.Constant):
                if isinstance(cur.value, int) and not isinstance(cur.value, bool):
                    found.append(cur.value)
                continue
            for name, value in ast.iter_fields(cur):
                if isinstance(cur, ast.Subscript) and name == "slice":
                    continue
                for item in (value if isinstance(value, list) else [value]):
                    if isinstance(item, ast.AST):
                        stack.append(item)
        return found

    for node in ast.walk(tree):
        site = None
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) \
                and "assert" in node.func.id:
            # arg 0 is the row id, the remaining args carry the claim
            site = [a for a in node.args[1:]]
        elif isinstance(node, ast.Assert):
            site = [node.test]
        if site is None:
            continue
        vals = [v for a in site for v in literals(a)]
        big = sorted({v for v in vals if v >= MAGNITUDE_FLOOR})
        if big:
            hits.append({"line": node.lineno, "literals": big})
    return hits


def sh_pins(text: str) -> list[dict]:
    hits = []
    for i, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("#"):
            continue
        big = sorted({int(m) for m in SH_PIN.findall(line) if int(m) >= MAGNITUDE_FLOOR})
        if big:
            hits.append({"line": i, "literals": big})
    return hits


def self_test() -> int:
    """Prove the two extractors FIRE on a planted pin and stay SILENT on every near miss.

    A census that has never been shown to detect anything is a clean-looking zero, which is
    the failure `TOOLBOX.md` §8 names — *"it prints a 0 and tells you the 0 is worthless"*.
    Rung R1 (`0047`): the carriers are constructed fixtures held in memory, so nothing on
    disk is mutated and `negative_control.sh`'s `exit 9` cannot occur.
    """
    rows: list[tuple[str, bool, str]] = []

    def check(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))
        print("  [%s] %-4s %s" % ("PASS" if ok else "FAIL", rid, desc))

    def py(src: str) -> list[int]:
        return sorted({v for h in py_pins("<fixture>", src) for v in h["literals"]})

    check("S1", py('assert_eq("X", 455, got, "d")') == [455],
          "a magnitude in an assertion argument is DETECTED")
    check("S2", py('assert_eq("X", True, live[455], "d")') == [],
          "a subscript INDEX is not a claim — silent (the false positive this census "
          "reported against itself on its first run)")
    check("S3", py('assert_eq("X", True, got, f"was {live[455]}")') == [],
          "a number inside the row's own PROSE is reported, not asserted — silent")
    check("S4", py('assert_eq("X", 0, got, "d")') == [],
          "0 is a structural claim, not a tally — below the magnitude floor, silent")
    check("S5", py('assert x == 455') == [455],
          "a bare `assert` statement is covered too, not only the row helpers")
    check("S6", py('x = data[455]\ny = f(455)') == [],
          "a literal outside any assertion position is silent")

    def shl(src: str) -> list[int]:
        return sorted({v for h in sh_pins(src) for v in h["literals"]})

    check("S7", shl('[ "$n" -eq 455 ] || die') == [455], "a shell equality pin is DETECTED")
    check("S8", shl('# [ "$n" -eq 455 ]') == [], "a commented-out pin is silent")
    check("S9", shl('[ "$n" -eq 1 ]') == [], "a shell 1 is below the magnitude floor — silent")

    uni = {"scripts/a.py", "scripts/b.py", "scripts/c.py"}
    bodies = {"scripts/a.py": 'subprocess.run(["git", "log"])',
              "scripts/b.py": "import a\n",
              "scripts/c.py": "x = 1\n"}
    reach = reaches_git(sorted(uni), bodies)
    check("S10", reach.get("scripts/a.py") == "direct", "a direct git call is DIRECT")
    check("S11", reach.get("scripts/b.py") == "via scripts/a.py",
          "reach is TRANSITIVE through a local import — the closure, not a list")
    check("S12", "scripts/c.py" not in reach,
          "a script that never reaches git is excluded — the reach leg discriminates")

    failed = [r for r, ok, _ in rows if not ok]
    print()
    print("%d row(s); %d failed%s" % (len(rows), len(failed),
                                      (": " + ", ".join(failed)) if failed else ""))
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--json", action="store_true", help="emit the census as JSON")
    ap.add_argument("--self-test", action="store_true",
                    help="negative control: prove the extractors fire and stay silent")
    args = ap.parse_args()

    if args.self_test:
        print(__doc__.split("\n")[0])
        print()
        return self_test()

    universe = tracked_scripts()
    if not universe:
        print("census: 0 tracked files under scripts/ — the universe is empty, which is an "
              "instrument failure, not a clean result", file=sys.stderr)
        return 1
    bodies = {p: read(p) for p in universe}
    reach = reaches_git(universe, bodies)

    records = []
    for path in universe:
        pins = py_pins(path, bodies[path]) if path.endswith(".py") else sh_pins(bodies[path])
        records.append({"path": path, "git_reach": reach.get(path),
                        "pin_sites": pins,
                        "pinned_magnitudes": sorted({v for h in pins for v in h["literals"]})})

    candidates = [r for r in records if r["git_reach"] and r["pin_sites"]]
    if args.json:
        print(json.dumps({"universe": len(universe),
                          "git_reaching": sum(1 for r in records if r["git_reach"]),
                          "candidates": candidates}, indent=2, sort_keys=True))
        return 0

    print(__doc__.split("\n")[0])
    print()
    print("universe: %d tracked executable-shaped file(s), repository-wide "
          "(git ls-files, not a curated list)" % len(universe))
    print("reaching git (direct or transitively): %d"
          % sum(1 for r in records if r["git_reach"]))
    print("of those, carrying a pinned magnitude >= %d in an assertion: %d"
          % (MAGNITUDE_FLOOR, len(candidates)))
    print()
    if not candidates:
        print("  (none)")
    for r in candidates:
        print("  %s   [%s]" % (r["path"], r["git_reach"]))
        for h in r["pin_sites"]:
            print("      line %-5d %s" % (h["line"], h["literals"]))
    print()
    print("CANDIDATES, NOT VERDICTS. A magnitude pinned to something git reports but "
          "history cannot move —")
    print("a frozen revision's own size, an archive digest's line count — is legitimate. "
          "This census bounds")
    print("the set a classification has to cover; the classification itself belongs to the "
          "owning task leaf.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
