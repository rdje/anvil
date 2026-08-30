#!/usr/bin/env python3
"""What does a pre-commit check that shells out to `cargo` actually cost?

`STRUCTURED-EMISSION-EXPANSION-2.4f`. `DOCTRINE_ENFORCEMENT.md` §4(7) says a check is
*"fast, or deferred"*, and `PASS-ORDER-CLAIMS` was kept at pre-commit on **two** timings —
1.08 s warm and 3.52 s "when the crate must relink". `.4d` then observed a rebuild after a
real source edit at **97.56 s**, four times the whole driver, and registered this leaf.

**THE TWO FIGURES ARE NOT THE SAME EVENT, AND CONFLATING THEM IS WHAT PRODUCED THE ORIGINAL
ERROR.** There are three regimes, not two, and only one of them is what a developer running
`git commit` actually pays:

  * `cold`        — no build cache for this source path at all. A fresh clone, a new
                    worktree, a `cargo clean`. Pays a full build.
  * `edited`      — a warm cache, then a REAL `src/` edit lands. Pays an incremental
                    rebuild plus a link. **This is the pre-commit case**, because a
                    developer committing a source change has been building all along.
  * `warm`        — a warm cache and no source change since. Pays process start-up.

This instrument measures all three against the SAME cargo invocation the check makes, so
the three numbers are comparable to each other and to the driver.

**THE `edited` REGIME IS REPLAYED FROM REAL COMMITS, NEVER SIMULATED BY TOUCHING A FILE.**
`touch src/config.rs` re-links but recompiles nothing, which is a fourth regime and is
roughly what the original 3.52 s measured. The edits here are the diffs this repository
actually made: for each commit `C` that touched `src/`, the worktree is settled at `C^`
with a warm cache, `C` is then checked out, and the invocation is timed. One worktree and
one target directory are reused across the series, walking forward — which is also what a
developer's cache does.

**WALL-CLOCK IS NONDETERMINISTIC AND IS LABELLED.** Every figure here is a property of the
machine and its load at the moment of the run, so the report prints the sample count and
the spread rather than one number, and this is an INSTRUMENT and not a gate
(`DOCTRINE_ENFORCEMENT.md` §4(3) forbids a nondeterministic verdict). **Quiesce the machine
first**: `TOOLBOX.md` §6 records a denominator timed while two other repositories' drivers
were running, published as `31.02 s` against a true `21.48 s`, and `.4d` had to withdraw it.

FLOORS at exit 2, because a plausible-looking number is the failure mode here:

  * fewer commits touching the path than requested — the distribution would be narrower
    than it claims to be;
  * a replayed invocation that FAILS, in any regime. A `cargo run` that exits nonzero
    returns fast, and a fast failure is exactly what a cost measurement wants to be told
    about rather than to average in;
  * a measured `edited` sample that recompiled NOTHING. If `C` and `C^` differ in `src/`
    and the rebuild is indistinguishable from `warm`, the replay is not exercising the
    regime it claims to — the checkout did not land, or the cache was already warm for
    that revision.

Deterministic in its corpus (a git range) and its floors; the timings are not, and say so.
Scratch and the replay worktree live under `.cache/` (decision 0031).
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import statistics
import subprocess
import sys
import time

ROOT = subprocess.run(["git", "rev-parse", "--show-toplevel"],
                      capture_output=True, text=True, check=True).stdout.strip()
WORKTREE = os.path.join(ROOT, ".cache", "precommit-cost-replay", "wt")
TARGET = os.path.join(ROOT, ".cache", "precommit-cost-replay", "target")

# The invocation `scripts/pass_order_census.py` makes, verbatim. Read from that file
# rather than re-typed, so a change there cannot leave this measuring a stale command.
CENSUS = os.path.join(ROOT, "scripts", "pass_order_census.py")


class Floor(SystemExit):
    def __init__(self, msg: str) -> None:
        super().__init__(2)
        self.msg = msg


def derive_argv() -> list[str]:
    """The cargo command under measurement, EXTRACTED from the census that issues it.

    A hand-typed copy here would measure whatever it was when this file was written —
    the shadow `0033` classifies, in a timing instrument, where the symptom is a number
    that stays plausible forever.
    """
    try:
        with open(CENSUS, encoding="utf-8") as fh:
            src = fh.read()
    except OSError as exc:
        raise Floor(f"cannot read {CENSUS}: {exc}")
    start = src.find('subprocess.run(\n            [\n                "cargo",')
    if start < 0:
        raise Floor(
            "could not find the `cargo` argument vector in scripts/pass_order_census.py — "
            "it was reshaped, and a timing taken against a guessed command measures nothing")
    end = src.find("]", start)
    argv = [tok.strip().strip('",') for tok in src[start:end].splitlines()
            if tok.strip().startswith('"')]
    argv = [a for a in argv if a]
    if not argv or argv[0] != "cargo":
        raise Floor(f"extracted a vector that does not start with cargo: {argv!r}")
    return argv


def git(*args: str, cwd: str | None = None, check: bool = True) -> str:
    return subprocess.run(["git", *args], cwd=cwd or ROOT, capture_output=True,
                          text=True, check=check).stdout


def commits_touching(path: str, count: int) -> list[str]:
    revs = [r for r in git("log", "--format=%H", f"-{count}", "--", path).splitlines() if r]
    if len(revs) < count:
        raise Floor(f"only {len(revs)} commit(s) touch {path}, {count} requested — the "
                    "distribution would be narrower than the report claims")
    return revs


def open_worktree(rev: str) -> None:
    if os.path.exists(WORKTREE):
        subprocess.run(["git", "worktree", "remove", "--force", WORKTREE],
                       cwd=ROOT, capture_output=True)
    os.makedirs(os.path.dirname(WORKTREE), exist_ok=True)
    git("worktree", "add", "--detach", "--quiet", WORKTREE, rev)


def close_worktree() -> None:
    subprocess.run(["git", "worktree", "remove", "--force", WORKTREE],
                   cwd=ROOT, capture_output=True)


def timed(argv: list[str], env_extra: dict | None = None) -> tuple[float, int, str]:
    env = {**os.environ, "CARGO_TARGET_DIR": TARGET, **(env_extra or {})}
    t0 = time.monotonic()
    proc = subprocess.run(argv, cwd=WORKTREE, capture_output=True, text=True, env=env)
    return round(time.monotonic() - t0, 2), proc.returncode, proc.stderr[-400:]


def settle(argv: list[str]) -> None:
    """Build until the invocation is warm, so the next timing is the regime we mean."""
    timed(argv)
    timed(argv)


def replay(count: int, argv: list[str]) -> dict:
    revs = commits_touching("src/", count)          # newest first
    out: dict[str, list] = {"cold": [], "edited": [], "warm": []}

    # --- cold: a target directory that does not exist yet.
    shutil.rmtree(TARGET, ignore_errors=True)
    open_worktree(revs[0])
    secs, rc, err = timed(argv)
    if rc != 0:
        raise Floor(f"the cold invocation FAILED (exit {rc}) — a failing run returns fast "
                    f"and would be averaged in as though it were cheap:\n{err}")
    out["cold"].append({"rev": revs[0][:7], "seconds": secs})

    # --- warm: same tree, nothing changed.
    secs, rc, err = timed(argv)
    if rc != 0:
        raise Floor(f"the warm invocation FAILED (exit {rc}):\n{err}")
    out["warm"].append({"rev": revs[0][:7], "seconds": secs})
    warm_ref = secs

    # --- edited: settle at C^, land C's real diff, time it.
    for rev in revs:
        parent = git("rev-parse", f"{rev}^").strip()
        git("checkout", "--quiet", "--detach", parent, cwd=WORKTREE)
        settle(argv)
        git("checkout", "--quiet", "--detach", rev, cwd=WORKTREE)
        secs, rc, err = timed(argv)
        if rc != 0:
            raise Floor(f"the edited invocation at {rev[:7]} FAILED (exit {rc}) — a fast "
                        f"failure is not a cheap check:\n{err}")
        stat = git("diff", "--shortstat", f"{parent}..{rev}", "--", "src/").strip()
        if secs <= warm_ref * 1.2:
            raise Floor(
                f"the edited sample at {rev[:7]} took {secs}s against a warm {warm_ref}s — "
                "indistinguishable from no edit at all, so this replay is not exercising "
                f"the regime it reports. src/ diff was: {stat or '(none)'}")
        out["edited"].append({"rev": rev[:7], "seconds": secs, "src_diff": stat})
    return out


def report(data: dict, argv: list[str]) -> None:
    print(f"precommit-cargo-cost: invocation under measurement (extracted from "
          f"scripts/pass_order_census.py):\n  {' '.join(argv)}")
    print("precommit-cargo-cost: WALL-CLOCK IS NONDETERMINISTIC — quiesce the machine; "
          "TOOLBOX.md §6 records a denominator timed under load and later withdrawn.\n")
    for regime in ("cold", "edited", "warm"):
        rows = data[regime]
        vals = [r["seconds"] for r in rows]
        if not vals:
            continue
        med = statistics.median(vals)
        print(f"=== {regime}: n={len(vals)}  median {med:.2f}s  "
              f"min {min(vals):.2f}s  max {max(vals):.2f}s ===")
        for r in rows:
            extra = f"   [{r['src_diff']}]" if r.get("src_diff") else ""
            print(f"    {r['rev']}  {r['seconds']:>7.2f}s{extra}")
        print()


def self_test() -> int:
    status = 0

    def row(rid, ok, desc):
        nonlocal status
        print(f"  {'ok  ' if ok else 'FAIL'} {rid}  {desc}")
        if not ok:
            status = 1

    argv = derive_argv()
    row("S1", argv[0] == "cargo" and "--dump-config" in argv,
        f"the measured invocation is EXTRACTED, not typed ({' '.join(argv[:4])}…)")
    row("S2", "--profile" in argv and "structured-emission-max" in argv,
        "…and carries the profile whose resolution is the reason for the cargo call")

    # The extractor must FAIL LOUDLY on a census that no longer issues that vector,
    # rather than fall back to a plausible default.
    import types
    global CENSUS
    keep = CENSUS
    try:
        tmp = os.path.join(ROOT, ".cache", "precommit-cost-replay", "fake_census.py")
        os.makedirs(os.path.dirname(tmp), exist_ok=True)
        with open(tmp, "w", encoding="utf-8") as fh:
            fh.write("# a census that shells out to nothing\n")
        CENSUS = tmp
        try:
            derive_argv()
            row("S3", False, "a census with no cargo vector must FLOOR")
        except Floor:
            row("S3", True, "a census with no cargo vector FLOORS (no plausible default)")
    finally:
        CENSUS = keep

    try:
        commits_touching("src/", 10_000)
        row("S4", False, "an impossible sample size must FLOOR")
    except Floor:
        row("S4", True, "asking for more commits than exist FLOORS rather than narrowing")

    row("S5", len(commits_touching("src/", 3)) == 3,
        "the corpus is a git range over the path, newest first")

    print("precommit-cargo-cost --self-test: "
          + ("all rows pass" if status == 0 else "FAILURES above"))
    return status


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--commits", type=int, default=6,
                    help="how many src/-touching commits to replay (default 6)")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()
    try:
        argv = derive_argv()
        data = replay(args.commits, argv)
    except Floor as f:
        print(f"precommit-cargo-cost: FLOOR: {f.msg}", file=sys.stderr)
        return 2
    finally:
        close_worktree()
    if args.json:
        print(json.dumps(data, indent=2, sort_keys=True))
    else:
        report(data, argv)
    return 0


if __name__ == "__main__":
    sys.exit(main())
