#!/usr/bin/env python3
"""Fire every control this repository tracks — `CLAIM_VERIFICATION.md` §7 item 4.

`CLAIM-VERIFICATION-ADOPTION.1c`. The standard's fourth adoption step is one instruction and
one verdict: *"run each control against a known-bad input and confirm it goes RED. Delete or
fix any that cannot."* This is that step, made re-runnable — and re-runnable is the whole
point, because the failure it catches is **a control that is RED on the unmutated tree and
that nothing re-runs**. This repository has met that class three times.

THE UNIVERSE IS DERIVED, NEVER LISTED — a typed roster is the shadow
[`0033`](../docs/decisions/0033-shadow-enumeration-classification.md) classifies, and it goes
stale on the next control added. Three classes, all from `git ls-files`:

  * `control`  — basename `control_*.{sh,py}`: a negative control written for one subject.
  * `probe`    — basename `probe_*.{sh,py}` / `reverify_*.{sh,py}`: the same job under this
                 repository's two older names.
  * `selftest` — any tracked `*.py` / `*.sh` whose TEXT contains `--self-test`: an instrument
                 carrying its own control inside it, which is this repository's dominant
                 shape since `0047` ranked rung R1 above a file mutation.

Classes are **disjoint and precedence-ordered** (`control` > `probe` > `selftest`), so a file
is executed exactly once and the three counts sum to the universe. That is arithmetic, not
tidiness: three classes that could double-count would let one executable pay for two.

THIS FILE IS A MEMBER OF THE UNIVERSE IT DERIVES, and the first draft was named
`control_sweep.py`, which put it in the `control` class — invoked with no mode flag, i.e. in
its **live** mode, sweeping itself forever. The derivation printed that before anything ran.
The repair is the name: outside `control_*`, it is a `selftest` declarer like every other
instrument here, so the sweep runs its **control** mode and terminates. A guard backs the
name up rather than replacing it (`CONTROL_SWEEP_ACTIVE`), because a later rename must fail
loudly at exit 2 instead of hanging. The honest consequence is stated rather than left
implicit: **this sweep exercises its own control mode, never its live mode** — the live mode
is exercised by the act of running the sweep at all.

THE EXIT CODE NORMALLY SUPPLIES THE VERDICT. `TOOLBOX.md` §6 records what a
row-counting sweep is worth here: `control_markdown_tables.sh` once reported four PASSes it
had not earned, because an unescaped backtick made bash exit **2** — a syntax error, not a
verdict — on every case. So this sweep discriminates:

  * `0` green — the control ran and every row held.
  * `1` RED — the control ran and something failed. An exit `1` from a Python
    member with a traceback on stderr is BROKEN because the member crashed.
  * `2` BROKEN — a floor tripped or the executable is malformed. Its numbers mean nothing.
  * `9` NO-RUN — `negative_control.sh`'s *the mutation never landed*: the experiment did not
    happen, which is neither a pass nor a failure.
  * anything else — UNKNOWN, with `124` and partial output for a timeout.

Row counts ARE parsed, and they are published as **lexical and supplementary**: a summary
line is prose, and no regex over prose can be an authority on a verdict. Their one load-
bearing use is the DISAGREEMENT check — an executable that prints a failing row and exits `0`
is exactly the *"failure mode indistinguishable from its verdict"* the owning leaf asks this
sweep to find, and it is reported by name rather than averaged away.

THE TREE IS CHECKED BEFORE AND AFTER EVERY EXECUTABLE. A control that mutates a real file is
supposed to restore it; `git status --porcelain` either side proves it did. A control that
leaves the tree dirty is a finding — the next commit would carry its debris — and it is the
one property no control can assert about itself.

FLOORS at **exit 2**: an empty tracked universe, an empty class, or a selection that leaves
nothing to run. A sweep that executes nothing prints the same comfortable silence as a sweep
where everything passed.

WHAT THIS SWEEP CANNOT OBSERVE, stated rather than left to be discovered (`CLAIM_VERIFICATION`
§4): it proves each control **runs and reports**, never that its rows exercise the subject —
a control whose fixture drifted away from what it models passes here exactly as it did
before. `DOCTRINE_ENFORCEMENT.md` §9's *delete the subject and re-run it* is the test for
that, and it is per-control work, not a sweep. It also says nothing about the controls'
**reach**: `0 of 27` control modes execute at E3 or E4 (measured at `.1a`, re-derived at
`.1b`), so every verdict here is a fact about the moment a human ran it.

NOT A GATE, and it is absent from `scripts/check_doctrines.sh`. Two reasons, both structural:
the wall-clock column is nondeterministic by construction, which `DOCTRINE_ENFORCEMENT.md`
§4(3) forbids in a registered check; and several members cost 30–80 s, which §4(7) defers.
Whether anything *should* watch this class is the owning tree's registered Open Question.

Deterministic in its derivation and its verdicts; the timing column is not, and is labelled.
Reads the repository and git, and executes the controls — which mutate only their own
sandboxes under `.cache/`. Paths are repository-root-relative.

QUIESCE THE TREE FIRST. Every member here reads the live repository, so an edit landing while
the sweep runs contaminates whichever control was reading that file at that moment — and the
contamination does not look like noise, it looks like a FINDING. Measured at
`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.5c2`: a sweep started before a slice's live-doc
edits reported **2 RED** and **4 LEFT THE TREE DIRTY**, and all six passed on re-run against a
quiescent tree. The `git status` leg is the one that misreports hardest, because it cannot tell
a control that failed to restore its own mutation from an author who saved a file mid-run.
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

SCRIPT_SUFFIXES = (".py", ".sh")
SELF_TEST_TOKEN = "--self-test"

# Set in the environment of every executable this sweep runs. A member that re-enters the
# live sweep is a RECURSION, and a hang is the one failure a timeout reports as a verdict.
ACTIVE_ENV = "CONTROL_SWEEP_ACTIVE"

CONTROL_RE = re.compile(r"(?:^|/)control_[^/]*\.(?:sh|py)$")
PROBE_RE = re.compile(r"(?:^|/)(?:probe_|reverify_)[^/]*\.(?:sh|py)$")

# Exit-code vocabulary. `TOOLBOX.md` §6: a nonzero exit is not automatically "it fired".
VERDICTS = {0: "GREEN", 1: "RED", 2: "BROKEN", 9: "NO-RUN"}
PYTHON_TRACEBACK = re.compile(
    r"^(?:Traceback|[ \t]*\+ Exception Group Traceback) \(most recent call last\):$",
    re.MULTILINE,
)

# Lexical row-summary shapes actually emitted in this repository, DERIVED FROM THE LIVE
# OUTPUT of all 31 members rather than guessed. Supplementary, never a verdict — see the
# module docstring. Each entry maps its two capture groups to `(rows, failed)`.
#
# The first cut carried three shapes and MISREAD TWO GREEN PROBES AS DISAGREEING: it had no
# `PASS=n FAIL=m` shape, so their summaries did not parse, the `fail_lines` fallback ran, and
# `PASS=34 FAIL=0` contains the token `FAIL`. A fallback that fires because the authority
# was not consulted is the vacuity trap one level up — so the summary now decides whenever
# one exists, and `fail_lines` is reached only in its absence.
#
# IT HAPPENED A SECOND TIME, AND THAT IS A PROPERTY RATHER THAN A BUG. This list is derived
# from the population as it stands, so a NEW member can bring a shape it does not carry:
# `CLAIM-VERIFICATION-ADOPTION.1f` promoted a control printing `passed=10 failed=0`, the
# parse missed it, and the fallback matched the word `FAIL` inside the section header *"a
# broken extractor must FAIL, not pass"*. The sweep reported it **DISAGREEING** — loudly, in
# its own report, in the direction that over-states a problem rather than hiding one. An
# unknown shape must always fail that way round; the repair is to add the shape here.
SUMMARY_RES = (
    (re.compile(r"(\d+)\s+row(?:s|\(s\))?[,;]\s+(\d+)\s+failed"), lambda a, b: (a, b)),
    (re.compile(r"(\d+)\s+passed\s*[,/]\s*(\d+)\s+failed"), lambda a, b: (a + b, b)),
    (re.compile(r"PASS=(\d+)\s+FAIL=(\d+)"), lambda a, b: (a + b, b)),
    (re.compile(r"passed=(\d+)\s+failed=(\d+)"), lambda a, b: (a + b, b)),
    (re.compile(r"(\d+)\s*/\s*(\d+)\s+PASS"), lambda a, b: (b, b - a)),
    (re.compile(r"(?m)^(\d+) row\(s\) PASS, (\d+) FAIL$"), lambda a, b: (a + b, b)),
)


class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2)."""


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True,
                          text=True).stdout


def tracked_files() -> list[str]:
    return [p for p in sh("git", "ls-files").splitlines() if p]


def read_text(path: str) -> str:
    try:
        with open(os.path.join(ROOT, path), encoding="utf-8", errors="replace") as fh:
            return fh.read()
    except OSError:
        return ""


def classify(paths: list[str], text_of) -> list[dict]:
    """Derive the universe. Precedence `control` > `probe` > `selftest`, so disjoint.

    `text_of` is injected so the control can construct a universe without touching disk.
    """
    if not paths:
        raise Floor("the tracked-file universe is empty — `git ls-files` returned nothing, "
                    "so every class below would be empty for a reason that is not the "
                    "repository's")

    execs: list[dict] = []
    for path in sorted(paths):
        if not path.endswith(SCRIPT_SUFFIXES):
            continue
        if CONTROL_RE.search(path):
            cls = "control"
        elif PROBE_RE.search(path):
            cls = "probe"
        elif SELF_TEST_TOKEN in text_of(path):
            cls = "selftest"
        else:
            continue
        execs.append({"path": path, "class": cls, "argv": invocation(path, cls)})

    for cls in ("control", "probe", "selftest"):
        if not any(e["class"] == cls for e in execs):
            raise Floor(f"class `{cls}` is empty — the derivation matched nothing, which "
                        "reads exactly like a repository that has no controls of that kind")
    return execs


def invocation(path: str, cls: str) -> list[str]:
    """The interpreter comes from the suffix; the mode comes from the class."""
    argv = ["bash" if path.endswith(".sh") else "python3", path]
    if cls == "selftest":
        argv.append(SELF_TEST_TOKEN)
    return argv


def parse_rows(text: str):
    """Lexical, best-effort, and DECLARED so: `(rows, failed)` or `None`.

    The LAST match anywhere in the text wins — a totals line comes after its rows, and the
    scan is across all shapes at once rather than shape-by-shape, so pattern order in
    `SUMMARY_RES` cannot decide which of two summaries is read as the total.
    """
    best = None
    for pat, to_rows in SUMMARY_RES:
        for m in pat.finditer(text):
            if best is None or m.end() > best[0]:
                best = (m.end(), to_rows(int(m.group(1)), int(m.group(2))))
    return best[1] if best else None


def fail_lines(text: str) -> int:
    """The FALLBACK when no summary parses. `FAIL=`/`FAIL-` are excluded: a counter reading
    `FAIL=0` and a header reading `=== FAIL-OPEN ===` are not failing rows, and both are
    live output here."""
    return sum(1 for ln in text.splitlines()
               if re.search(r"\bFAIL(?:ED)?\b(?![-=])", ln))


def porcelain() -> str:
    return sh("git", "status", "--porcelain")


def run_one(ex: dict, timeout: int, log_dir: str | None) -> dict:
    before = porcelain()
    started = time.monotonic()
    env = {**os.environ, ACTIVE_ENV: "1"}
    try:
        proc = subprocess.run(ex["argv"], cwd=ROOT, capture_output=True, encoding="utf-8",
                              errors="replace", timeout=timeout, env=env)
        code, stdout, stderr = proc.returncode, proc.stdout, proc.stderr
    except subprocess.TimeoutExpired as exc:
        code = 124
        # TimeoutExpired carries bytes even when CompletedProcess carries text.
        stdout = (exc.stdout or b"").decode("utf-8", errors="replace")
        stderr = (exc.stderr or b"").decode("utf-8", errors="replace")
        stderr += f"\n[timeout after {timeout}s]\n"
    out = stdout + stderr
    verdict = VERDICTS.get(code, "UNKNOWN")
    if code == 1 and ex["path"].endswith(".py") and PYTHON_TRACEBACK.search(stderr):
        verdict = "BROKEN"
    elapsed = time.monotonic() - started
    after = porcelain()

    if log_dir:
        os.makedirs(os.path.join(ROOT, log_dir), exist_ok=True)
        name = ex["path"].replace("/", "_") + ".log"
        with open(os.path.join(ROOT, log_dir, name), "w", encoding="utf-8") as fh:
            fh.write(f"$ {' '.join(ex['argv'])}\nexit {code}\n\n{out}")

    rows = parse_rows(out)
    return {
        **ex,
        "exit": code,
        "verdict": verdict,
        "seconds": round(elapsed, 1),
        "rows": rows[0] if rows else None,
        "failed": rows[1] if rows else None,
        "fail_lines": fail_lines(out),
        "dirtied": before != after,
        "tail": "\n".join(out.strip().splitlines()[-6:]),
    }


def disagrees(res: dict) -> bool:
    """Exit `0` while the output reports a failure — the verdict/report split `TOOLBOX.md`
    §6 records, and the class the owning leaf asks this sweep to name.

    THE SUMMARY IS THE AUTHORITY WHERE ONE EXISTS. `fail_lines` is consulted only when no
    summary parsed, because it is a token count over prose and over-reports; consulting it
    beside a parsed summary is what read two green probes as disagreeing on the first run.
    """
    if res["exit"] != 0:
        return False
    if res["failed"] is not None:
        return res["failed"] > 0
    return res["fail_lines"] > 0


def sweep(execs: list[dict], timeout: int, log_dir: str | None) -> dict:
    if os.environ.get(ACTIVE_ENV):
        raise Floor("the live sweep re-entered itself — a member of the universe invokes "
                    f"this script in live mode. Keep it out of the `control_*` class, or "
                    "run it with --self-test")
    if not execs:
        raise Floor("nothing selected to run — a sweep that executes nothing prints the "
                    "same silence as a sweep where everything passed")
    results = [run_one(ex, timeout, log_dir) for ex in execs]
    return {
        "results": results,
        "by_class": {c: sum(1 for r in results if r["class"] == c)
                     for c in ("control", "probe", "selftest")},
        "red": [r for r in results if r["verdict"] == "RED"],
        "broken": [r for r in results if r["verdict"] in ("BROKEN", "UNKNOWN")],
        "norun": [r for r in results if r["verdict"] == "NO-RUN"],
        "dirtied": [r for r in results if r["dirtied"]],
        "disagreeing": [r for r in results if disagrees(r)],
        "seconds": round(sum(r["seconds"] for r in results), 1),
    }


def report(res: dict) -> None:
    n = len(res["results"])
    bc = res["by_class"]
    print(f"sweep-controls: {n} executable(s) — control {bc['control']} · probe "
          f"{bc['probe']} · selftest {bc['selftest']} — in {res['seconds']} s wall-clock "
          "(TIMING IS NOT DETERMINISTIC; the verdicts are)")
    print()
    print("== PER EXECUTABLE == (an aggregate 'all controls pass' is the ticked box "
          "`DOCTRINE_ENFORCEMENT.md` §6.1 disqualifies)")
    print(f"  {'exit':>4}  {'verdict':<8} {'secs':>6}  {'rows':>5} {'fail':>5}  path")
    for r in sorted(res["results"], key=lambda r: (r["class"], r["path"])):
        rows = "—" if r["rows"] is None else str(r["rows"])
        failed = "—" if r["failed"] is None else str(r["failed"])
        flag = " ⚠ DIRTIED TREE" if r["dirtied"] else ""
        print(f"  {r['exit']:>4}  {r['verdict']:<8} {r['seconds']:>6}  {rows:>5} "
              f"{failed:>5}  {r['path']}{flag}")
    print()

    for key, title in (
        ("red", "RED — the control ran and something failed (§7 item 4: fix or delete)"),
        ("broken", "BROKEN/UNKNOWN — the script did not supply a usable verdict"),
        ("norun", "NO-RUN — the experiment did not happen (`0047`: neither pass nor fail)"),
        ("disagreeing", "DISAGREEING — exit 0 while the output reports a failure"),
        ("dirtied", "LEFT THE TREE DIRTY — a restore that did not restore"),
    ):
        print(f"== {title} == ({len(res[key])})")
        for r in res[key]:
            print(f"  {r['path']}  exit {r['exit']}")
            for ln in r["tail"].splitlines():
                print(f"      {ln}")
        if not res[key]:
            print("  (none)")
        print()

    print("WHAT THIS SWEEP CANNOT OBSERVE: that a control's rows still exercise their "
          "subject (that is `DOCTRINE_ENFORCEMENT.md` §9's delete-the-subject test, per "
          "control); and that anything re-runs these — 0 of them execute at E3 or E4.")
    print("THE EXIT CODE IS A VERDICT ABOUT THE CONTROL SURFACE, not instrument health: "
          "1 means at least one control needs fixing or deleting (§7 item 4), 2 that a "
          "floor tripped. NOT REGISTERED as a doctrine — the timing column is "
          "nondeterministic and several members cost 30-80 s — so nothing re-runs it, "
          "which is the very class it exists to find.")


# --------------------------------------------------------------------------- the control


def self_test() -> int:
    """Rung-R1 rows: constructed inputs and in-process rebinding, so nothing is mutated on
    disk and `negative_control.sh`'s *the mutation never landed* (exit 9) cannot occur.

    IT NEVER INVOKES THE LIVE SWEEP. This module is itself a member of the universe it
    derives — it declares `--self-test`, so the sweep runs it — and a self-test that swept
    would not terminate. Derivation and single-process fixtures exercise the runner.
    """
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    # S0 — THE REAL REPOSITORY FIRST (`TOOLBOX.md` §7's saturated-instrument trap). The
    # DERIVATION only: no control is executed here.
    try:
        live = classify(tracked_files(), read_text)
        live_classes = {c: sum(1 for e in live if e["class"] == c)
                        for c in ("control", "probe", "selftest")}
        row("S0", all(v > 0 for v in live_classes.values()),
            f"the live repository clears every floor ({live_classes})")
        row("S0b", len(live) == sum(live_classes.values()),
            "the three classes are disjoint and sum to the universe")
    except Floor as exc:
        row("S0", False, f"the live repository trips a floor: {exc}")

    FIX = {
        "scripts/control_a.sh": "no marker here",
        "scripts/probe_b.py": "no marker here",
        "scripts/reverify_c.sh": "no marker here",
        "scripts/tool_d.py": "ap.add_argument('--self-test')",
        "scripts/tool_f.py": "'--self-test'",
        "scripts/plain_e.py": "an ordinary script",
        "docs/notes.md": "--self-test appears in prose here",
    }

    u = classify(list(FIX), lambda p: FIX.get(p, ""))
    cls = {e["path"]: e["class"] for e in u}

    # S1 — every class is reached by its own rule, and only by its own rule.
    row("S1", cls == {"scripts/control_a.sh": "control",
                      "scripts/probe_b.py": "probe",
                      "scripts/reverify_c.sh": "probe",
                      "scripts/tool_d.py": "selftest",
                      "scripts/tool_f.py": "selftest"},
        "each class is derived by its own rule; a plain script and a *.md are out")

    # S2 — DELETE THE SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9): remove the marker from ONE
    # selftest member and it must LEAVE the universe while the class stays populated — a
    # rule matching the filename would not care, and emptying the class would trip F4
    # instead and prove nothing about the rule.
    gone = classify(list(FIX), lambda p: "" if p == "scripts/tool_d.py"
                    else FIX.get(p, ""))
    row("S2", "scripts/tool_d.py" not in {e["path"] for e in gone}
        and "scripts/tool_f.py" in {e["path"] for e in gone},
        "marker deleted ⇒ that member leaves the universe, its sibling stays")

    # S3 — PRECEDENCE, which is arithmetic and not taste: a control that ALSO declares
    # `--self-test` is classified once, as `control`, so the counts still sum.
    both = {"scripts/control_z.py": "ap.add_argument('--self-test')",
            "scripts/probe_y.sh": "'--self-test'", "scripts/tool_x.py": "'--self-test'"}
    ub = classify(list(both), lambda p: both[p])
    row("S3", [e["class"] for e in sorted(ub, key=lambda e: e["path"])]
        == ["control", "probe", "selftest"] and len(ub) == 3,
        "a control/probe that also declares --self-test is counted once, as itself")

    # S4 — the invocation is DERIVED: interpreter from the suffix, mode from the class.
    row("S4", invocation("scripts/control_a.sh", "control") == ["bash",
                                                               "scripts/control_a.sh"]
        and invocation("scripts/tool_d.py", "selftest") == ["python3", "scripts/tool_d.py",
                                                            "--self-test"]
        and invocation("scripts/probe_b.py", "probe") == ["python3", "scripts/probe_b.py"],
        "interpreter from the suffix, `--self-test` only for the selftest class")

    # S5 — Each documented exit code carries a default outcome.
    row("S5", [VERDICTS.get(c, "UNKNOWN") for c in (0, 1, 2, 9, 124)]
        == ["GREEN", "RED", "BROKEN", "NO-RUN", "UNKNOWN"],
        "exit codes 0/1/2/9 discriminate; anything else is UNKNOWN, not GREEN")

    for rid, body, code, expected, message in (
        ("S5a", "print('1 row, 1 failed'); raise SystemExit(1)",
         1, "RED", "1 row, 1 failed"),
        ("S5b", "raise RuntimeError('fixture exception')",
         1, "BROKEN", "RuntimeError: fixture exception"),
        ("S5c", "import sys, time; print('started', flush=True); "
         "print('diagnostic', file=sys.stderr, flush=True); time.sleep(30)",
         124, "UNKNOWN", "started\ndiagnostic\n\n[timeout after 2s]"),
        ("S5d", "print('Traceback (most recent call last):'); raise SystemExit(1)",
         1, "RED", "Traceback (most recent call last):"),
    ):
        res = run_one({"path": "fixture.py", "class": "selftest",
                       "argv": [sys.executable, "-S", "-c", body]}, 2, None)
        row(rid, (res["exit"], res["verdict"], message in res["tail"])
            == (code, expected, True), f"exit {code} → {expected}; output retained")

    # S6 — the DISAGREEMENT leg, in both directions: a run that exits 0 while printing a
    # failing row is the class `TOOLBOX.md` §6 records, and a clean run is not.
    bad = {"exit": 0, "failed": 2, "fail_lines": 3}
    good = {"exit": 0, "failed": 0, "fail_lines": 0}
    red = {"exit": 1, "failed": 1, "fail_lines": 1}
    row("S6", disagrees(bad) and not disagrees(good) and not disagrees(red),
        "exit 0 + a failing row ⇒ DISAGREEING; a clean pass and an honest RED are not")

    # S6b — THE REPAIR THAT THIS LEAF'S OWN FIRST RUN EARNED. A parsed summary of `0 failed`
    # must WIN over a `fail_lines` fallback that fires on the words in the same report;
    # without this the two `PASS=34 FAIL=0` probes read as DISAGREEING.
    row("S6b", not disagrees({"exit": 0, "failed": 0, "fail_lines": 4})
        and disagrees({"exit": 0, "failed": None, "fail_lines": 1}),
        "a parsed summary outranks the fallback; the fallback still decides in its absence")

    # S7 — the row parse is LEXICAL and reads the shapes this repository ACTUALLY emits,
    # derived from all 31 members' live output. Two need arithmetic rather than a read: the
    # `N/M PASS` inversion counts PASSES first, and `PASS=n FAIL=m` carries no row total.
    row("S7", parse_rows("x --self-test: 11 row(s), 0 failed") == (11, 0)
        and parse_rows("21 row(s); 1 failed: M") == (21, 1)
        and parse_rows("14 rows, 0 failed") == (14, 0)
        and parse_rows("control_debt: 20 passed, 0 failed") == (20, 0)
        and parse_rows("PASS=34 FAIL=0") == (34, 0)
        and parse_rows("passed=10 failed=0") == (10, 0)
        and parse_rows("hunt_sweep self-test: 8/10 PASS") == (10, 2)
        and parse_rows("nothing summary-shaped here") is None,
        "the summary parse reads all seven live shapes and returns None otherwise")

    # S7c — THE SHAPE THAT ARRIVED WITH A NEW MEMBER (`.1f`), asserted end-to-end: the
    # summary must outrank the word `FAIL` sitting in this control's own section header.
    row("S7c", not disagrees({"exit": 0, **dict(zip(("rows", "failed"),
                                                    parse_rows("passed=10 failed=0"))),
                              "fail_lines": fail_lines(
                                  "=== a broken extractor must FAIL, not pass ===\n"
                                  "passed=10 failed=0")}),
        "`passed=n failed=0` beside the word FAIL in a header ⇒ not DISAGREEING")

    for rid, passed, failed in (("S7d", 10, 0), ("S7e", 8, 2)):
        summary = f"{passed} row(s) PASS, {failed} FAIL"
        res = run_one({"path": "fixture.py", "class": "control",
                       "argv": [sys.executable, "-S", "-c", f"print({summary!r})"]}, 2, None)
        row(rid, (res["rows"], res["failed"], disagrees(res))
            == (passed + failed, failed, failed > 0),
            f"the pass-order summary yields 10 rows and {failed} failures at exit 0")

    # S7b — the LAST summary anywhere wins, across shapes rather than shape-by-shape: a row
    # line that is itself summary-shaped must not outrank the totals line that follows it.
    row("S7b", parse_rows("  PASS  S4 …  1587 row(s), 0 off-grammar\n"
                          "  inner: 3 passed, 2 failed\n11 row(s), 0 failed") == (11, 0),
        "the last summary in the text wins, whichever shape it is")

    # S8 — and the parse must never become the verdict: a green exit with an unparseable
    # report is GREEN with `rows` absent, not a failure invented from silence.
    row("S8", parse_rows("") is None and VERDICTS.get(0) == "GREEN",
        "an unparseable report leaves rows absent; the exit code still decides")

    # S9 — the fallback's own exclusions, which are live output and not hypothetical.
    row("S9", fail_lines("PASS=34 FAIL=0\n=== FAIL-OPEN ===") == 0
        and fail_lines("  [FAIL] U8  expect (2, 0)") == 1,
        "`FAIL=`/`FAIL-` are counters and headers, not failing rows; `[FAIL]` is one")

    # F1..F5 — every floor by name, at exit 2 rather than a verdict.
    for rid, paths, why in (
        ("F1", [], "empty tracked universe"),
        ("F2", [p for p in FIX if not CONTROL_RE.search(p)], "no control_*"),
        ("F3", [p for p in FIX if not PROBE_RE.search(p)], "no probe_/reverify_"),
        ("F4", [p for p in FIX if p not in ("scripts/tool_d.py", "scripts/tool_f.py")],
         "no --self-test declarer"),
    ):
        try:
            classify(paths, lambda p: FIX.get(p, ""))
            row(rid, False, f"{why} ⇒ floor did NOT fire")
        except Floor:
            row(rid, True, f"{why} ⇒ floor fires")
    # F5/F6 — the two floors in `sweep()`. They are DISCRIMINATED BY MESSAGE, not merely by
    # "a Floor was raised": this row runs *inside* the live sweep (which sets `ACTIVE_ENV`
    # in every child's environment), so an undiscriminated F5 would pass on the recursion
    # guard's Floor and never test the empty selection at all — a control that passes for
    # the wrong reason, which is the defect this whole leaf is about.
    was = os.environ.pop(ACTIVE_ENV, None)
    try:
        sweep([], 1, None)
        row("F5", False, "empty selection ⇒ floor did NOT fire")
    except Floor as exc:
        row("F5", "nothing selected" in str(exc),
            "empty selection ⇒ its own floor fires (message discriminated)")
    os.environ[ACTIVE_ENV] = "1"
    try:
        sweep([{"path": "x", "class": "control", "argv": ["true"]}], 1, None)
        row("F6", False, "re-entry ⇒ recursion guard did NOT fire")
    except Floor as exc:
        row("F6", "re-entered itself" in str(exc),
            "re-entry with a non-empty selection ⇒ the recursion guard fires")
    os.environ.pop(ACTIVE_ENV, None)
    if was is not None:
        os.environ[ACTIVE_ENV] = was

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<4} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"sweep-controls --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--list", action="store_true",
                    help="print the derived universe and exit; run nothing")
    ap.add_argument("--only", default="",
                    help="run only executables whose path contains this substring")
    ap.add_argument("--timeout", type=int, default=900,
                    help="per-executable timeout in seconds (default 900)")
    ap.add_argument("--log-dir", default=".cache/sweep-controls",
                    help="where full transcripts go; empty string writes none")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        execs = classify(tracked_files(), read_text)
        if args.list:
            for e in execs:
                print(f"  {e['class']:<9} {' '.join(e['argv'])}")
            print(f"sweep-controls: {len(execs)} executable(s) derived")
            return 0
        selected = [e for e in execs if args.only in e["path"]]
        res = sweep(selected, args.timeout, args.log_dir or None)
    except Floor as exc:
        print(f"sweep-controls: FLOOR: {exc}", file=sys.stderr)
        return 2

    if args.json:
        import json
        print(json.dumps(res, indent=2, sort_keys=True))
    else:
        report(res)
    return 1 if (res["red"] or res["broken"] or res["disagreeing"]
                 or res["dirtied"]) else 0


if __name__ == "__main__":
    sys.exit(main())
