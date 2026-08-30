#!/usr/bin/env python3
"""Which tracked controls mutate a LIVE tracked file and put it back themselves?

`STRUCTURED-EMISSION-EXPANSION-2.4e1`. `scripts/negative_control.sh` exists because the
restore half of a negative control fails silently: `sed -i` and `perl -pi -e` exit `0`
whether or not the pattern matched, a hand-rolled backup can be skipped without anyone
noticing, and `cp` onto an existing path keeps the destination's mode. A control that
re-implements that half inherits every one of those defects — measured, at `.4a`:
`scripts/control_pass_order_claims.sh` mutated `src/config.rs` while backing up only three
files, the `cp` failed, the row still printed `ok`, and the mutation was left in the tree.

THIS CENSUS SIZES THAT POPULATION. It classifies nothing on its own authority: it reports
which executables touched which tracked files and whether they reached
`negative_control.sh` to do it. The ruling is `.4e1`'s, by reading.

WHY THE PREDICATE IS DYNAMIC, WHICH IS THE WHOLE DESIGN AND NOT AN IMPLEMENTATION CHOICE.
Three predicates over script TEXT were tried first and every one of them misses
`control_pass_order_claims.sh`, the script that demonstrably had the defect:

  * `cp <path>.orig`                       — 1 hit. The harness writes `cp "$(saved "$f")"`.
  * a TRANSPOSED COPY PAIR (`cp A B` and   — 2 hits. Needs no naming convention at all, and
    `cp B A` in one file), which needs no    still misses it: the save says `cp "$f" …` and
    suffix and no vocabulary                 the restore says `cp … "$file"`. Token identity
                                             is not structure.
  * the HAZARD (a mutation primitive +     — 26 of 90, and mostly FALSE: most controls here
    a literal tracked path − delegation)     copy the repository into a sandbox and mutate
                                             THERE, which is decision 0047 rung R1 — the
                                             shape being recommended, not the one counted.

One cause under all three: the mutation target reaches its site through a **variable and a
function parameter**, so it is decided at run time and no reading of the source can bound
it. The general test, worth carrying past this instrument: *can the property be changed
without changing what the text looks like?* Here a rename does it, so the measurement has
to observe the run.

HOW IT OBSERVES. Every executable runs inside an **isolated git worktree** detached at
HEAD — never the live tree. `TOOLBOX.md` §6 records what a sweep reading a tree somebody is
editing produces: named failures that look exactly like findings. The worktree is reset
between executables so one member's debris cannot be attributed to the next.

Per executable: stat every tracked file before and after. A file whose `st_mtime_ns` moved
was WRITTEN — which catches a mutation that was faithfully restored, the case `git status`
alone cannot see, because a restored file has HEAD's content again. `git status` then
separates `restored` from `left-dirty`.

DELEGATION IS AN INVOCATION, NEVER A MENTION. `grep -l negative_control.sh` over this
repository returns 42 files and `control_pass_order_claims.sh` is one of them — on the
strength of a COMMENT describing the tool it does not use. That is the 3.7x over-count
`TOOLBOX.md` §11 measured, with a live carrier. So the predicate reads the CALLER: an
interpreter or command position in shell, a `subprocess` argument vector in Python,
comment lines excluded. The matching line is printed beside every verdict, so a reader
checks the classification rather than trusting it.

FLOORS at exit 2, because a comfortable zero is the plausible answer here and
`TOOLBOX.md` §11 records what an unfloored walk published (`0 of 464`, from a recursion
that was never called):

  * the universe is empty, or a class of it is (inherited from `sweep_controls.classify`);
  * no tracked file was watched — the snapshot saw nothing, so nothing could be detected;
  * NO executable touched a tracked file. At least one demonstrably does, so a repository-
    wide zero is a broken harness, not a clean repository.

NOT A GATE, and absent from `scripts/check_doctrines.sh`. Its exit code reports INSTRUMENT
health: a run that finds ten hand-rollers exits `0` while a tripped floor exits `2`. The
population is expected to move as controls are added, and `DOCTRINE_ENFORCEMENT.md` §4(3)
forbids a gate whose verdict is a wall-clock-bounded execution of 90 subprocesses anyway.

Deterministic in its derivation and its buckets; the timing column is not, and is labelled.
Paths are repository-root-relative. Scratch goes under `.cache/` (decision 0031).
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import os
import re
import subprocess
import sys
import time

ROOT = subprocess.run(["git", "rev-parse", "--show-toplevel"],
                      capture_output=True, text=True, check=True).stdout.strip()
WORKTREE = os.path.join(ROOT, ".cache", "hand-rolled-restore-census", "wt")
DEFAULT_TIMEOUT = 300
ACTIVE_ENV = "HAND_ROLLED_RESTORE_CENSUS_ACTIVE"
DELEGATE = "negative_control.sh"


class Floor(SystemExit):
    """A precondition failed, so no number this run prints means anything."""

    def __init__(self, msg: str) -> None:
        super().__init__(2)
        self.msg = msg


# ---------------------------------------------------------------------------------
# THE UNIVERSE IS SWEEP_CONTROLS', IMPORTED RATHER THAN RESTATED
# ---------------------------------------------------------------------------------
# `scripts/sweep_controls.py` already derives it from `git ls-files` in three disjoint,
# precedence-ordered classes, and carries the floors for an empty one. A second derivation
# here would be the shadow decision 0033 classifies — and it would go stale in the
# direction that matters, by silently omitting a control somebody just added.
def _sweep():
    path = os.path.join(ROOT, "scripts", "sweep_controls.py")
    if not os.path.exists(path):
        raise Floor(f"{path} is missing — this census has no universe to derive, and a "
                    "roster typed here would be the shadow 0033 classifies")
    spec = importlib.util.spec_from_file_location("_sweep_controls", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


# ---------------------------------------------------------------------------------
# DELEGATION: THE CALLER, NOT THE STRING
# ---------------------------------------------------------------------------------
# A shell command position: line start, or after a separator / `then` / `do` / `{` / `(`,
# optionally through an interpreter, and optionally via a path variable or `./`.
_SH_INVOKE = re.compile(
    r"""(?:^|[;&|(`]|\bthen\b|\bdo\b|\belse\b|\bexec\b|\$\()\s*
        (?:(?:bash|sh|env)\s+(?:-\S+\s+)*)?
        "?(?:\$\{?[A-Za-z_][A-Za-z0-9_]*\}?/|\./|[\w./-]*/)?scripts/negative_control\.sh""",
    re.M | re.X,
)
# A Python argument vector: the path inside a list/tuple that a `subprocess` call receives.
# Scoped to a window after the `subprocess` token so a docstring mention cannot match —
# `sweep_controls.py`'s own docstring names this tool and invokes nothing.
_PY_INVOKE = re.compile(r"subprocess\.\w+\((?:[^()]|\([^()]*\)){0,400}?negative_control\.sh",
                        re.S)


def _uncommented(text: str) -> str:
    """Comment lines removed, positions preserved by blanking rather than deleting.

    Blanking keeps line numbers honest for the evidence line printed beside a verdict.
    It does NOT strip a Python docstring — the `subprocess` window above is what excludes
    those, and doing it here would need a parser for a predicate that does not want one.
    """
    return "\n".join("" if ln.lstrip().startswith("#") else ln
                     for ln in text.splitlines())


# A shell variable assigned the literal path, so `bash "$NC" apply …` is seen as the call
# it is. THIS WAS A BLIND SPOT THIS CENSUS SHIPPED WITH, and it is the leaf's own lesson
# arriving in the leaf's own instrument: `STRUCTURED-EMISSION-EXPANSION-2.4e2` rewired
# `control_pass_order_claims.sh` to delegate, through `NC="scripts/negative_control.sh"`,
# and the predicate still reported `delegates=False` — an indirection through a variable,
# exactly what defeated the three predicates this census was built to replace. Bounded on
# purpose: one hop, literal assignment, same file. It is not a dataflow solver, and a call
# assembled at run time stays invisible — which is why the bucket is a POPULATION for a
# reader to rule on and never a verdict.
_SH_ASSIGN = re.compile(
    r'^\s*(?:local\s+|export\s+|readonly\s+)?([A-Za-z_][A-Za-z0-9_]*)='
    r'"?([\w./${}-]*scripts/negative_control\.sh)"?\s*$', re.M)


def _resolve_path_vars(body: str) -> str:
    """Substitute `$VAR` / `${VAR}` where VAR is assigned the tool's literal path."""
    for m in _SH_ASSIGN.finditer(body):
        name, value = m.group(1), m.group(2)
        body = re.sub(r'\$\{?' + re.escape(name) + r'\}?(?![A-Za-z0-9_])', value, body)
    return body


def delegation(path: str, text: str) -> tuple[bool, str]:
    """`(invokes, evidence)` — the matching line, or the reason there is none."""
    # THIS FILE DEFINES THE PREDICATE, SO IT MATCHES ITSELF. `_PY_INVOKE`'s own source
    # contains `subprocess\.\w+\(` and `negative_control\.sh` inside one regex literal,
    # so scanning this census classifies it as a delegator. It has always been INERT —
    # the bucket needs a tracked-file touch as well, and this file's `--self-test`
    # mutates only its own nested worktree — but a latent false positive in a
    # just-shipped instrument is worth closing rather than remembering. Keyed on the
    # resolved path, not on a basename, so a rename cannot silently re-open it. This is
    # `sweep_controls.py`'s own membership guard, in a second instrument.
    if os.path.abspath(os.path.join(ROOT, path)) == os.path.abspath(__file__):
        return False, "this census's own source — a predicate's definition is not a call"
    body = _uncommented(text)
    if not path.endswith(".py"):
        body = _resolve_path_vars(body)
    rx = _PY_INVOKE if path.endswith(".py") else _SH_INVOKE
    m = rx.search(body)
    if m:
        # ANCHOR THE EVIDENCE ON THE PATH, NOT ON THE MATCH START. The separator
        # alternation is followed by `\s*`, which crosses newlines — so a call sitting on
        # its own line matches from the END of the line before it, and the first draft
        # printed that line. Where the preceding line was a comment (blanked above), the
        # evidence read `line 196: ` with nothing after it: an empty citation beside a
        # correct verdict, which is worse than none because it looks checked. Measured on
        # 3 of this repository's 4 delegating controls.
        at = body.index(f"scripts/{DELEGATE}", m.start())
        line_no = body.count("\n", 0, at) + 1
        line = body.splitlines()[line_no - 1].strip()
        return True, f"line {line_no}: {line[:120]}"
    if DELEGATE in text:
        return False, "names negative_control.sh but never invokes it (mention, not call)"
    return False, "does not name negative_control.sh"


# ---------------------------------------------------------------------------------
# THE ISOLATED TREE
# ---------------------------------------------------------------------------------
def _git(*args: str, cwd: str | None = None) -> str:
    return subprocess.run(["git", *args], cwd=cwd or ROOT, capture_output=True,
                          text=True, check=True).stdout


def open_worktree(rev: str = "HEAD") -> str:
    if os.path.exists(WORKTREE):
        subprocess.run(["git", "worktree", "remove", "--force", WORKTREE],
                       cwd=ROOT, capture_output=True, text=True)
    os.makedirs(os.path.dirname(WORKTREE), exist_ok=True)
    _git("worktree", "add", "--detach", "--quiet", WORKTREE, rev)
    return WORKTREE


def close_worktree() -> None:
    subprocess.run(["git", "worktree", "remove", "--force", WORKTREE],
                   cwd=ROOT, capture_output=True, text=True)


def reset(wt: str) -> None:
    """Back to HEAD, INCLUDING `.cache/` — and that exclusion was masking a real defect.

    The first draft preserved `.cache/` (`git clean -e .cache`) out of caution. It made the
    census ORDER-DEPENDENT and hid the exact class it exists to find: a control that writes
    its backup to `.cache/x.bak` without `mkdir -p` first fails that `cp` on a tree where
    `.cache/` does not exist, mutates its subject anyway, and cannot restore. Measured on
    `control_book_link_targets.sh` — under a preserved `.cache/` (an earlier member had
    created it) it exits `0` and restores; run against a tree that has none, it exits `1`
    and leaves `book/src/faq.md` mutated, printing `cp: cannot stat` three times.

    A FRESH CLONE HAS NO `.cache/`, so the masked state is the ordinary one and the
    convenient number was the artefact. Nothing here needs the directory to survive: the
    census's own logs and the shared cargo target live under the MAIN repository root, and
    every member that wants a sandbox creates it with `mkdir -p`.
    """
    subprocess.run(["git", "checkout", "--quiet", "--", "."], cwd=wt, capture_output=True)
    subprocess.run(["git", "clean", "-fdqx"], cwd=wt, capture_output=True)


def snapshot(wt: str, tracked: list[str]) -> dict[str, int]:
    """path -> st_mtime_ns for every tracked file that exists.

    A file that is WRITTEN gets a new mtime even when the bytes it ends up with are the
    ones it started with — which is the whole point: a faithful restore is invisible to
    `git status` and is exactly the case being counted.
    """
    out = {}
    for p in tracked:
        try:
            out[p] = os.stat(os.path.join(wt, p)).st_mtime_ns
        except OSError:
            continue
    return out


def run_one(wt: str, ex: dict, timeout: int, tracked: list[str], log_dir: str | None) -> dict:
    reset(wt)
    before = snapshot(wt, tracked)
    # THE WORKTREE SHARES THE REPOSITORY'S BUILD CACHE, and that is affordability rather
    # than a shortcut: it is checked out at the SAME revision, so the cache is valid, and
    # several members here shell out to `cargo run` (`check_pass_order_claims.sh` does it
    # once per row). Without this a fresh worktree rebuilds the crate from scratch for
    # each of them — `.4d` measured one such rebuild at 97.56 s — which would put the
    # whole census past any sane timeout and change no verdict it prints.
    env = {**os.environ, ACTIVE_ENV: "1",
           "CARGO_TARGET_DIR": os.environ.get("CARGO_TARGET_DIR",
                                              os.path.join(ROOT, "target"))}
    started = time.monotonic()
    try:
        proc = subprocess.run(ex["argv"], cwd=wt, capture_output=True, text=True,
                              timeout=timeout, env=env)
        code, out = proc.returncode, proc.stdout + proc.stderr
    except subprocess.TimeoutExpired as exc:
        code, out = 124, (exc.stdout or "") + (exc.stderr or "") + f"\n[timeout {timeout}s]\n"
    except OSError as exc:
        code, out = 126, f"[could not start: {exc}]\n"
    elapsed = time.monotonic() - started
    after = snapshot(wt, tracked)

    touched = sorted(p for p, m in after.items() if before.get(p) != m)
    gone = sorted(p for p in before if p not in after)
    dirty = sorted(ln[3:].strip().strip('"')
                   for ln in _git("status", "--porcelain", cwd=wt).splitlines())

    if log_dir:
        d = os.path.join(ROOT, log_dir)
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, ex["path"].replace("/", "_") + ".log"), "w",
                  encoding="utf-8") as fh:
            fh.write(f"$ {' '.join(ex['argv'])}\nexit {code}\n\n{out}")

    reset(wt)
    return {**ex, "exit": code, "seconds": round(elapsed, 1),
            "touched": touched, "removed": gone, "dirty": dirty}


def bucket(res: dict) -> str:
    if res["exit"] in (124, 126):
        return "COULD-NOT-RUN"
    if not res["touched"] and not res["removed"]:
        return "TOUCHES-NOTHING"
    return "DELEGATES" if res["delegates"] else "HAND-ROLLED"


ORDER = ("HAND-ROLLED", "DELEGATES", "COULD-NOT-RUN", "TOUCHES-NOTHING")


def census(timeout: int, only: str | None, log_dir: str | None) -> dict:
    sw = _sweep()
    execs = sw.classify(sw.tracked_files(), sw.read_text)   # raises Floor-alikes itself
    tracked = sw.tracked_files()
    if not tracked:
        raise Floor("no tracked file to watch — the snapshot would be empty, so nothing "
                    "could be detected and every executable would read as clean")

    selected = [e for e in execs if not only or only in e["path"]]
    if not selected:
        raise Floor(f"--only {only!r} selected nothing out of {len(execs)} executable(s)")

    wt = open_worktree()
    t0 = time.monotonic()
    try:
        results = []
        for i, ex in enumerate(selected, 1):
            text = sw.read_text(ex["path"])
            inv, why = delegation(ex["path"], text)
            print(f"  [{i:>3}/{len(selected)}] {ex['path']}", file=sys.stderr, flush=True)
            res = run_one(wt, {**ex, "delegates": inv, "delegation_evidence": why},
                          timeout, tracked, log_dir)
            res["bucket"] = bucket(res)
            results.append(res)
        wall = round(time.monotonic() - t0, 1)
    finally:
        close_worktree()

    ran = [r for r in results if r["bucket"] != "COULD-NOT-RUN"]
    if only is None and not any(r["touched"] or r["removed"] for r in ran):
        raise Floor(
            f"NO executable of {len(ran)} touched any of {len(tracked)} tracked files. At "
            "least one demonstrably does, so this is a broken harness — the worktree, the "
            "snapshot or the argv — and not a repository whose controls all sandbox.")
    return {"results": results, "universe": len(execs), "selected": len(selected),
            "tracked_watched": len(tracked), "wall_seconds": wall}


def report(data: dict) -> None:
    res = data["results"]
    by = {b: [r for r in res if r["bucket"] == b] for b in ORDER}
    print(f"hand-rolled-restore: {data['selected']} executable(s) of a "
          f"{data['universe']}-member universe, run in an isolated worktree at HEAD; "
          f"{data['tracked_watched']} tracked file(s) watched per run")
    # THE TOTAL IS PRINTED BECAUSE A COST NOBODY CAN CITE BECOMES AN ANECDOTE. Three runs
    # on 2026-08-30 measured 781 / 453 / 860 s, and the heaviest member 351.2 s against
    # 34.9 s, almost entirely on whether the shared cargo cache had been built for the
    # WORKTREE's path — so any single figure quoted without that context is the `.4d`/`.4f`
    # error again. The wall-clock is NONDETERMINISTIC and labelled as such, exactly as
    # `sweep_controls.py` labels its own.
    print(f"hand-rolled-restore:   {data['wall_seconds']} s wall-clock "
          f"(NONDETERMINISTIC — dominated by whether the shared cargo cache is warm for "
          f"the worktree path; three runs on 2026-08-30 spanned 453–860 s)")
    for cls in ("control", "probe", "selftest"):
        n = sum(1 for r in res if r["class"] == cls)
        print(f"hand-rolled-restore:   class {cls:<9} {n}")
    print()
    for b in ORDER:
        rows = by[b]
        print(f"=== {b}: {len(rows)} ===")
        for r in sorted(rows, key=lambda x: x["path"]):
            if b == "TOUCHES-NOTHING":
                print(f"  {r['path']}")
                continue
            marks = []
            if r["touched"]:
                marks.append(f"{len(r['touched'])} touched")
            if r["removed"]:
                marks.append(f"{len(r['removed'])} removed")
            if r["dirty"]:
                marks.append(f"{len(r['dirty'])} LEFT DIRTY")
            print(f"  {r['path']}  (exit {r['exit']}, {r['seconds']}s"
                  + (", " + ", ".join(marks) if marks else "") + ")")
            for p in (r["touched"] + r["removed"])[:6]:
                print(f"      touched: {p}")
            if len(r["touched"]) + len(r["removed"]) > 6:
                print(f"      ... and {len(r['touched']) + len(r['removed']) - 6} more")
            if r["dirty"]:
                print(f"      LEFT DIRTY: {', '.join(r['dirty'][:6])}")
            print(f"      delegation: {r['delegation_evidence']}")
        print()
    dirty = [r for r in res if r["dirty"]]
    print(f"hand-rolled-restore: {len(by['HAND-ROLLED'])} hand-rolled, "
          f"{len(by['DELEGATES'])} delegating, {len(by['COULD-NOT-RUN'])} could not run, "
          f"{len(by['TOUCHES-NOTHING'])} touch nothing tracked; "
          f"{len(dirty)} left the tree dirty")
    print("hand-rolled-restore: NOT A GATE — this exit code is instrument health. The "
          "population is input to a ruling, never a verdict on the repository.")


# ---------------------------------------------------------------------------------
# THE CONTROL ON THIS CENSUS
# ---------------------------------------------------------------------------------
def self_test() -> int:
    status = 0

    def row(rid: str, ok: bool, desc: str) -> None:
        nonlocal status
        print(f"  {'ok  ' if ok else 'FAIL'} {rid}  {desc}")
        if not ok:
            status = 1

    # --- The delegation predicate: an invocation is not a mention, and vice versa.
    row("D1", delegation("x.sh", 'bash scripts/negative_control.sh apply "$f" "$e"')[0],
        "a bare shell invocation is a call")
    row("D2", delegation("x.sh", '  "$ROOT/scripts/negative_control.sh" restore "$f"')[0],
        "…through a path variable, still a call")
    row("D3", delegation("x.sh", 'if [ x ]; then scripts/negative_control.sh probe a b; fi')[0],
        "…after `then`, still a call")
    row("D4", not delegation("x.sh", '# see scripts/negative_control.sh for the tool')[0],
        "a COMMENT naming the tool is NOT a call")
    row("D5", delegation("x.sh", '# scripts/negative_control.sh\nx=1')[1].startswith("names"),
        "…and the evidence line says so rather than staying silent")
    row("D6", delegation("x.py", 'subprocess.run(["bash", "scripts/negative_control.sh", "apply"])')[0],
        "a Python argv vector is a call")
    row("D7", not delegation("x.py", '"""Mentions scripts/negative_control.sh in prose."""')[0],
        "a Python DOCSTRING naming the tool is NOT a call")
    row("D8", not delegation("x.sh", 'echo hello')[0],
        "a script that never names it is not a call")
    # THE VARIABLE HOP — the blind spot this census shipped with, found by `.4e2`'s own
    # rewire reading `delegates=False` after it had started delegating.
    row("D12", delegation("x.sh", 'NC="scripts/negative_control.sh"\nbash "$NC" apply "$f" "$e"')[0],
        "a call through a variable assigned the literal path is a call")
    row("D13", delegation("x.sh", 'NC="scripts/negative_control.sh"\nbash "${NC}" restore "$f"')[0],
        "…in ${BRACE} form too")
    row("D14", not delegation("x.sh", 'NC="scripts/other_tool.sh"\nbash "$NC" apply "$f"')[0],
        "…and a variable holding a DIFFERENT tool is not a false positive")
    _self = os.path.relpath(os.path.abspath(__file__), ROOT)
    row("D15", not delegation(_self, open(__file__, encoding="utf-8").read())[0],
        "this census does not classify ITSELF as a delegator (its regex is not a call)")
    # THE CITATION, WHICH A CORRECT VERDICT HIDES. The separator alternation is followed
    # by `\s*` and that crosses newlines, so a call on its own line matches from the END
    # of the line before it. Where that line is a comment (blanked, not deleted), the
    # first draft cited an EMPTY line beside a correct verdict — measured on 3 of this
    # repository's 4 delegating controls. An empty citation is worse than none: it looks
    # checked. So the evidence is asserted, not just the boolean.
    _e = delegation("x.sh", '# a comment\n\nbash scripts/negative_control.sh restore "$f"')[1]
    row("D11", _e.startswith("line 3:") and "negative_control.sh restore" in _e,
        f"the evidence cites the CALL's line, not the blank before it ({_e[:34]})")

    # --- THE LIVE CARRIER, which is the row that matters: the script this leaf is about
    #     names the tool in a comment and does not invoke it. If this ever flips without
    #     `.4e2` landing, the predicate has started reading mentions.
    live = os.path.join(ROOT, "scripts", "control_pass_order_claims.sh")
    if os.path.exists(live):
        with open(live, encoding="utf-8") as fh:
            txt = fh.read()
        inv, why = delegation("scripts/control_pass_order_claims.sh", txt)
        row("D9", DELEGATE in txt,
            "the live carrier NAMES negative_control.sh (so the mention half is real)")
        # The DURABLE property, which stays true whichever side of `.4e2` this runs on:
        # stripping comments cannot change the verdict. A predicate that read mentions
        # would flip here, because this file's mentions live in comments.
        row("D10", inv == delegation("scripts/control_pass_order_claims.sh",
                                     _uncommented(txt))[0],
            "…and comments cannot change its verdict")
        print(f"       (live carrier today: delegates={inv} — {why[:80]})")
    else:
        row("D9", False, "the live carrier is missing — this row cannot discriminate")

    # --- The detector: an executable that writes a tracked file must be seen, one that
    #     does not must not. Constructed rather than mutated (decision 0047 rung R1).
    wt = open_worktree()
    try:
        tracked = _sweep().tracked_files()
        victim = "README.md"
        writer = {"path": "x", "class": "control",
                  "argv": ["bash", "-c", f"printf '\\n' >> {victim}"]}
        r = run_one(wt, {**writer, "delegates": False, "delegation_evidence": ""},
                    30, tracked, None)
        row("R1", victim in r["touched"], "a writer that APPENDS is detected as touching")
        row("R2", bucket(r) == "HAND-ROLLED", "…and buckets as HAND-ROLLED")

        # The case `git status` alone cannot see: written, then restored byte-for-byte.
        # The backup goes through a FILE, not through `$(cat …)` — command substitution
        # strips trailing newlines, so a "restore" built that way is not byte-faithful and
        # the row would fail for a reason that has nothing to do with the detector. That
        # is this instrument's own subject arriving in its own fixture.
        restorer = {"path": "x", "class": "control", "argv": ["bash", "-c",
                    f"mkdir -p .cache/hrr && cp {victim} .cache/hrr/bak && "
                    f"printf 'JUNK' >> {victim} && cp .cache/hrr/bak {victim}"]}
        r = run_one(wt, {**restorer, "delegates": False, "delegation_evidence": ""},
                    30, tracked, None)
        row("R3", victim in r["touched"],
            "a mutation that is RESTORED is still detected (the mtime moved)")
        row("R4", not r["dirty"], "…and is reported as restored, not as left-dirty")

        reader = {"path": "x", "class": "control",
                  "argv": ["bash", "-c", f"cat {victim} > /dev/null"]}
        r = run_one(wt, {**reader, "delegates": False, "delegation_evidence": ""},
                    30, tracked, None)
        row("R5", not r["touched"] and bucket(r) == "TOUCHES-NOTHING",
            "a READER is silent — the detector does not fire on every executable")

        sandbox = {"path": "x", "class": "control", "argv": ["bash", "-c",
                   "mkdir -p .cache/x && printf 'a' > .cache/x/f && cat .cache/x/f >/dev/null"]}
        r = run_one(wt, {**sandbox, "delegates": False, "delegation_evidence": ""},
                    30, tracked, None)
        row("R6", not r["touched"] and bucket(r) == "TOUCHES-NOTHING",
            "a SANDBOX writer is silent — the recommended shape is not counted")

        # THE ORDER-DEPENDENCE ROW. A control that backs up into `.cache/` without
        # `mkdir -p` restores fine on a tree that already has the directory and CANNOT on
        # one that does not — so a census that preserved `.cache/` between members would
        # report it clean purely because an earlier member happened to create it. The
        # fixture is that control in miniature; the row asserts the reset is thorough
        # enough to see it.
        naive = {"path": "x", "class": "control", "argv": ["bash", "-c",
                 f"cp {victim} .cache/bak; printf 'JUNK' >> {victim}; cp .cache/bak {victim}"]}
        r = run_one(wt, {**naive, "delegates": False, "delegation_evidence": ""},
                    30, tracked, None)
        row("R9", victim in r["touched"] and r["dirty"],
            "a backup into a MISSING .cache/ is caught, mutation and all (the reset is "
            "fresh-clone shaped, so this is not order-dependent)")
        reset(wt)

        slow = {"path": "x", "class": "control", "argv": ["bash", "-c", "sleep 5"]}
        r = run_one(wt, {**slow, "delegates": False, "delegation_evidence": ""},
                    1, tracked, None)
        row("R7", bucket(r) == "COULD-NOT-RUN",
            "a TIMEOUT is its own bucket, never folded into `touches nothing`")

        row("R8", len(tracked) > 0 and snapshot(wt, tracked) != {},
            f"the snapshot is non-empty ({len(tracked)} tracked file(s) watched)")
    finally:
        close_worktree()

    # --- The floor that catches a broken harness reporting a comfortable zero.
    try:
        census(timeout=5, only="\x00nothing-matches-this", log_dir=None)
        row("F1", False, "an empty selection must FLOOR")
    except Floor:
        row("F1", True, "an empty selection FLOORS rather than reporting 0 hand-rolled")

    print("hand-rolled-restore --self-test: " + ("all rows pass" if status == 0
                                                 else "FAILURES above"))
    return status


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--json", action="store_true", help="machine-readable result")
    ap.add_argument("--only", help="substring filter over executable paths (disables the "
                                   "repository-wide zero floor, which needs the full set)")
    ap.add_argument("--timeout", type=int, default=DEFAULT_TIMEOUT,
                    help=f"per-executable seconds (default {DEFAULT_TIMEOUT})")
    ap.add_argument("--log-dir", default=".cache/hand-rolled-restore-census/logs")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if os.environ.get(ACTIVE_ENV) and not args.self_test:
        print("hand-rolled-restore: refusing to recurse — this census is a member of the "
              "universe it derives, and a nested live run would not terminate",
              file=sys.stderr)
        return 2
    if args.self_test:
        return self_test()

    try:
        data = census(args.timeout, args.only, args.log_dir)
    except Floor as f:
        print(f"hand-rolled-restore: FLOOR: {f.msg}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(data, indent=2, sort_keys=True))
    else:
        report(data)
    return 0


if __name__ == "__main__":
    sys.exit(main())
