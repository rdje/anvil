#!/usr/bin/env python3
"""THE CAPTURED CLAIMS, AS EXECUTABLE ASSERTIONS — the adjudicator is a process.

`CLAIM-SHAPE-SHADOW-RUN.2a`, on an owner directive of `2026-08-31`.

WHY THIS EXISTS, AND IT DISSOLVES A CAVEAT RATHER THAN WORKING AROUND ONE. `.2` recorded its
re-audit under a caveat: the author wrote both the claims and the detector, so scoring one
against the other is not independent. The owner refused the frame. Each claim was made
independently, with no internal trigger; the assertion derived from it runs long afterwards;
the order of execution can be decoupled from the order of authoring; and it can run in a
different process. **Independence is ENGINEERED, not social.** This repository already says
so — `DOCTRINE_ENFORCEMENT.md` §6.1: *a box is EARNED, not ticked; the oracle re-run is the
proof*, and §3's oracle archetype is strongest precisely because *a fabricated claim does not
reproduce*. What is new is applying the tree's own thesis to the tree: **a claim which can be
an assertion should never be a sentence** — so convert them, and adjudication stops being a
judgement and becomes an exit code.

FOUR PROPERTIES, EACH DOING A DIFFERENT JOB.

  RE-DERIVED, NEVER RECALLED   every body measures from the repository at run time. An
                               assertion whose expected value was typed out of the claim it
                               checks is the self-tick this tree exists to eliminate, so the
                               EXPECTED side is computed and the CLAIM side is the literal
                               under test — never the reverse.
  A DIFFERENT PROCESS          the bodies shell out to `git`, to the pinned checks, and to
                               the census. Nothing carries in-memory state from the session
                               that wrote the claims.
  SEEDED ORDER, NOT WALL-CLOCK the execution order is shuffled from `--seed`, which is
                               RECORDED with the result. A wall-clock shuffle would make the
                               run unreproducible and break `README.md`'s third principle;
                               a seeded one is reproducible AND decoupled from authoring.
  THE ORDER-INDEPENDENCE FLOOR the seeding buys this for free: `--order-independence` runs
                               the set under two seeds and requires IDENTICAL verdicts. A
                               difference is hidden coupling between assertions — a fault in
                               this harness, never a finding about a claim.

THREE OUTCOMES PER ASSERTION, NEVER TWO. `HOLDS`, `FAILS`, and `NO-RUN` — the last for an
assertion whose evidence could not be obtained (a revision gone, a tool absent). A `NO-RUN`
that read as either verdict would be `0047`'s exit-9 class in a third instrument, and the
summary keeps it in its own column.

AND A NON-CONVERTIBLE BUCKET, REPORTED AND NEVER FORCED. `.2` measured **2 of 19** captured
claims as not truth-apt — one design premise (*"not derivable from source text at all"*) and
one normative thesis (*"a claim which can be an assertion should never be a sentence"*).
Forcing an assertion onto either would manufacture a verdict, which is `0118`'s refusal to
force a warning into five categories, one class over.

NOT A GATE. The exit code is harness health: `0` reported, `2` a floor. Whether a FAILING
assertion should block a commit is `.3`/`.4`'s ruling.
"""

from __future__ import annotations

import argparse
import os
import random
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

HOLDS, FAILS, NORUN, GONE = "HOLDS", "FAILS", "NO-RUN", "WITHDRAWN"

# THE CHALLENGER MUST FIRST PROVE IT IS CHALLENGING THE PUBLISHED CLAIM.
# Every assertion carries a NEEDLE — a verbatim substring of the sentence as it was
# published — and the child confirms that needle is still at its site before it evaluates
# anything. Without this the assertion carries an UNVERIFIED COPY of the claim, typed by the
# same session that wrote it, and a copy can be quietly reworded into something easier to
# satisfy. That is the shadow `0033` classifies, arriving inside the instrument built to
# eliminate self-ticking.
#
# It also buys a fourth outcome that the owner's question actually needs. *Do your claims
# still hold?* has three answers, not two: it holds, it fails, or **it is no longer being
# made**. A claim corrected out of a live surface is WITHDRAWN, and scoring it as either a
# pass or a failure would misreport the repository.


class Floor(Exception):
    """The harness cannot be trusted, so no verdict below means anything (exit 2)."""


def sh(*args: str, check: bool = True) -> str:
    p = subprocess.run(args, cwd=ROOT, capture_output=True, text=True)
    if check and p.returncode != 0:
        raise RuntimeError(f"{' '.join(args[:3])}… exited {p.returncode}")
    return p.stdout


def blob(rev: str, path: str) -> str:
    return sh("git", "show", f"{rev}:{path}")


def census_at(rev: str, *extra: str) -> dict:
    """Run the census in a worktree at `rev` — a different process, at a fixed basis."""
    import json
    import tempfile
    wt = tempfile.mkdtemp(prefix="ca-", dir=os.path.join(ROOT, ".cache", "scratch"))
    try:
        subprocess.run(["git", "worktree", "add", "-q", "--detach", wt, rev],
                       cwd=ROOT, capture_output=True, text=True, check=True)
        p = subprocess.run(["python3", "scripts/claim_shape_census.py", "--json", *extra],
                           cwd=wt, capture_output=True, text=True)
        if p.returncode != 0:
            raise RuntimeError(f"census at {rev} exited {p.returncode}")
        return json.loads(p.stdout)
    finally:
        subprocess.run(["git", "worktree", "remove", "--force", wt],
                       cwd=ROOT, capture_output=True, text=True)


# --------------------------------------------------------------------------- the assertions
#
# Each entry: (id, the claim AS PUBLISHED, where, body). The body returns
# (verdict, measured) and RE-DERIVES the measured side; the literal in the claim
# is what is under test.

def _a01():
    n = len(re.findall(r'^  "[A-Z][A-Z0-9-]+\|', blob("cafc711", "scripts/check_doctrines.sh"),
                       re.M))
    return (HOLDS if n == 13 else FAILS), f"{n} doctrines registered at cafc711"


def _a03():
    c = census_at("2b14f74", "--referent-scope", "sentence")
    return (HOLDS if c["fires"] == 1715 else FAILS), f"sentence-scope fires = {c['fires']}"


def _a06():
    c = census_at("2b14f74")
    return (HOLDS if c["fires"] == 6014 else FAILS), f"block-scope fires = {c['fires']}"


def _a07():
    a = blob("cafc711", "src/gen/cone/terminals.rs")
    b = blob("cafc711", "src/gen/cone/terminals.rs")
    return (HOLDS if a == b else FAILS), f"two reads {'identical' if a == b else 'DIFFER'}"


def _a12():
    """`exactly one` of the verdict carriers was a head, at the pre-repair hook."""
    hook = blob("64ec2c9~1", "scripts/hooks/block_status_destroying_pipe.sh")
    pat = re.search(r"^VERIFY_HEAD='(.*)'$", hook, re.M)
    if not pat:
        return NORUN, "no VERIFY_HEAD in the pre-repair hook"
    carriers = [p for p in sh("git", "ls-files", "scripts/*.sh").splitlines()
                if re.search(r"(printf|echo).*[a-z_]+: EXIT", open(os.path.join(ROOT, p)).read())]
    heads = [c for c in carriers
             if subprocess.run(["grep", "-Eq", pat.group(1)], input=f"{c} | tail -1",
                               text=True).returncode == 0]
    return (HOLDS if len(heads) == 1 else FAILS), f"{len(heads)} head(s) of {len(carriers)} carriers"


def _a13():
    """The brief is cleared only after a commit that landed."""
    src = open(os.path.join(ROOT, "scripts/commit_slice.sh")).read()
    lines = src.split("\n")
    guard = next((i for i, l in enumerate(lines) if re.match(r'\s*if \[ "\$\{status\}" -ne 0 \]', l)), None)
    clear = next((i for i, l in enumerate(lines) if l.startswith(': > "${brief}"')), None)
    ok = guard is not None and clear is not None and guard < clear
    return (HOLDS if ok else FAILS), f"failure guard at {guard}, clear at {clear}"


def _a14():
    """A pipeline reports the LAST stage's status, so a failing left side reads as 0."""
    rc = subprocess.run(["bash", "-c", "false | tail -1 >/dev/null"]).returncode
    return (HOLDS if rc == 0 else FAILS), f"`false | tail -1` -> {rc}"


def _a16():
    """`so the next carrier cannot land unguarded` — something must RE-RUN the probe."""
    watchers = [f for f in ("scripts/check_doctrines.sh", ".githooks/pre-commit",
                            ".github/workflows/ci.yml")
                if "probe_block_status_destroying_pipe" in open(os.path.join(ROOT, f)).read()]
    watchers += [f for f in sh("git", "ls-files", "scripts/check_*.sh").splitlines()
                 if "probe_block_status_destroying_pipe" in open(os.path.join(ROOT, f)).read()]
    return (HOLDS if watchers else FAILS), f"{len(watchers)} gated surface(s) re-run the probe"


def _a18():
    """`a family cannot fall out of date` — every verdict carrier must be a head."""
    hook = open(os.path.join(ROOT, "scripts/hooks/block_status_destroying_pipe.sh")).read()
    pat = re.search(r"^VERIFY_HEAD='(.*)'$", hook, re.M)
    if not pat:
        return NORUN, "no VERIFY_HEAD in the live hook"
    # a carrier that obeys the convention but matches neither family nor the list
    probe = "scripts/verdict_reader.sh"
    hit = subprocess.run(["grep", "-Eq", pat.group(1)], input=f"{probe} | tail -1",
                         text=True).returncode == 0
    return (HOLDS if hit else FAILS), f"a conventional carrier outside both families is {'a head' if hit else 'NOT a head'}"


def _a08():
    """The range's floor is the CONJUNCTION: either corpus alone may be zero."""
    import json
    p = subprocess.run(["python3", "scripts/claim_shape_census.py", "--range", "a54e01c",
                        "--json"], cwd=ROOT, capture_output=True, text=True)
    if p.returncode != 0:
        return FAILS, f"a docs-only range exited {p.returncode} (expected 0)"
    d = json.loads(p.stdout)
    ok = d["scanned"]["doc"]["lines"] == 0 and d["scanned"]["prose"]["files"] > 0
    return (HOLDS if ok else FAILS), (f"docs-only range: doc lines "
                                      f"{d['scanned']['doc']['lines']}, prose files "
                                      f"{d['scanned']['prose']['files']}")


# EVERY ASSERTION DECLARES ITS BASIS, and that is the second half of the owner's directive:
# not merely a different process, but no shared context THAT COULD SKEW THE OUTCOME. A body
# reading the LIVE tree is skewed by whatever the session has changed since the claim was
# made, so the basis is part of the assertion rather than an accident of when it runs —
# `CLAIM_VERIFICATION.md` §4's *command @ basis*, applied to the assertion instead of the
# sentence. A pinned revision cannot move; `HEAD` is admissible ONLY where the claim asserts
# an ONGOING property, and then the reason is written here where a reader sees it.
ASSERTIONS = [
    ("C01", "…under thirteen green doctrines", "TOOLBOX.md:649",
     "cafc711 — the claim is about the state when the defect landed", 'under thirteen green doctrines', _a01),
    ("C03", "`--referent-scope sentence` gives **1,715**",
     "docs/tasks/CLAIM-SHAPE-SHADOW-RUN.md:206",
     "2b14f74 — the commit that published the figure", 'the single-word-type-name widening', _a03),
    ("C06", "**6,014 fires** against `sentence`'s 1,715",
     "docs/toolbox/claim-shape-census.md:37",
     "2b14f74 — the commit that published the figure", "6,014 fires against `sentence`'s 1,715", _a06),
    ("C07", "a historical blob cannot move", "docs/toolbox/claim-shape-census.md:43",
     "cafc711 — the pinned blob the claim is about", 'a historical blob cannot move', _a07),
    ("C08", "the range gets the floor that IS impossible for it — both corpora empty",
     "docs/tasks/CLAIM-SHAPE-SHADOW-RUN.md:113",
     "HEAD — the claim describes the instrument as it now behaves", 'the floor that IS impossible for it', _a08),
    ("C12", "exactly one was a head", "DEVELOPMENT_NOTES.md:27008",
     "64ec2c9~1 — the pre-repair hook the claim is about", 'exactly one was a head', _a12),
    ("C13", "the message-destruction fault is structurally impossible through that script",
     "DEVELOPMENT_NOTES.md:27028",
     "HEAD — an ONGOING guarantee; if the script changes, the claim must fail", 'structurally impossible through that script', _a13),
    ("C14", "reports **tail's** status (always `0`)", "TOOLBOX.md:79",
     "none — a property of POSIX pipelines, not of this repository", "reports **tail's** status (always `0`)", _a14),
    ("C16", "so the next carrier cannot land unguarded",
     "docs/tasks/UNGATED-PRACTICE-AUDIT.md:459",
     "HEAD — an ONGOING guarantee about what re-runs the probe", 'next carrier cannot land unguarded', _a16),
    ("C18", "a family cannot fall out of date the way `.4`'s member list did",
     "docs/tasks/UNGATED-PRACTICE-AUDIT.md:460",
     "HEAD — an ONGOING guarantee about the head set", 'a family cannot fall out of date', _a18),
]

# REPORTED, NEVER FORCED (`.2`'s measurement, `0118`'s precedent).
NON_CONVERTIBLE = [
    ("C02", "`behavioural` is not derivable from source text **at all**",
     "a design premise — no re-derivation settles it, and 'at all' exceeds what was measured"),
    ("C05", "a claim which can be an assertion should never be a sentence",
     "normative — the tree's own thesis, not a claim about the program"),
]


# ---------------------------------------------------------------- one assertion, one process
#
# THE CHILD MODE, AND IT IS WHAT MAKES THE INDEPENDENCE STRUCTURAL RATHER THAN ARGUED.
# `--run-one <ID>` executes exactly ONE assertion in a FRESH interpreter and reports its
# verdict as an EXIT CODE — `0` holds, `1` fails, `9` could not run (`0047`'s code for *the
# experiment did not run*). The parent spawns it and parses nothing but that code and one
# line of stdout.
#
# The first version of this harness ran all ten bodies as functions inside ONE process, and
# the owner refused it: independence is reached when the claim and its derived assertion run
# from different, unrelated processes that share NO CONTEXT. A shared interpreter shares
# globals, imported modules, cwd and every side effect an earlier body left behind — so
# `--order-independence` could only catch coupling that happened to be OBSERVABLE, where a
# fresh process makes it unrepresentable. The child inherits its argv and nothing else from
# the run that wrote the claim.

VERDICT_EXIT = {HOLDS: 0, FAILS: 1, GONE: 3, NORUN: 9}
EXIT_VERDICT = {v: k for k, v in VERDICT_EXIT.items()}


def run_one(cid: str) -> int:
    """Child mode: one assertion, fresh interpreter, verdict as the exit code."""
    import json
    entry = next((e for e in ASSERTIONS if e[0] == cid), None)
    if entry is None:
        print(json.dumps({"id": cid, "verdict": NORUN, "measured": "no such assertion",
                          "pid": os.getpid(), "basis": "-"}))
        return VERDICT_EXIT[NORUN]
    needle, site = entry[4], entry[2]
    path = site.split(":")[0]
    try:
        present = needle in open(os.path.join(ROOT, path), encoding="utf-8").read()
    except OSError as exc:
        present = False
        needle = f"<{exc}>"
    if not present:
        print(json.dumps({"id": cid, "verdict": GONE, "pid": os.getpid(),
                          "basis": entry[3],
                          "measured": f"the claim is no longer at {path} — corrected or "
                                      "removed, so it is not a standing claim"}))
        return VERDICT_EXIT[GONE]
    try:
        verdict, measured = entry[5]()
    except Exception as exc:                          # noqa: BLE001 — a NO-RUN, not a verdict
        verdict, measured = NORUN, f"{type(exc).__name__}: {exc}"
    # JSON, NOT A DELIMITED LINE, and that is a repair rather than a preference: the first
    # form was `id|verdict|measured|pid`, and C14's measured text is "`false | tail -1` -> 0",
    # which contains the delimiter. The parent's field-count check then turned a HOLDS into a
    # NO-RUN. A separator that can appear in its own payload is not a separator.
    print(json.dumps({"id": cid, "verdict": verdict, "measured": measured,
                      "pid": os.getpid(), "basis": entry[3]}))
    return VERDICT_EXIT[verdict]


def run(seed: int) -> list[dict]:
    """Parent: shuffle by seed, then SPAWN each assertion as its own process."""
    order = list(ASSERTIONS)
    random.Random(seed).shuffle(order)
    out = []
    for cid, claim, site, basis, _needle, _body in order:
        p = subprocess.run([sys.executable, os.path.abspath(__file__), "--run-one", cid],
                           cwd=ROOT, capture_output=True, text=True)
        import json
        line = (p.stdout.strip().splitlines() or [""])[-1]
        try:
            rec = json.loads(line)
            assert rec["id"] == cid
            verdict, measured, pid = rec["verdict"], rec["measured"], str(rec["pid"])
        except Exception:                             # noqa: BLE001
            verdict, measured, pid = (NORUN,
                                      f"child produced no verdict record: {p.stderr.strip()[:120]}",
                                      "-")
        # THE EXIT CODE IS THE VERDICT, and the line is only its explanation. A child whose
        # printed verdict and exit code disagree is a broken child, never a finding.
        if pid != "-" and EXIT_VERDICT.get(p.returncode) != verdict:
            verdict = NORUN
            measured = (f"child exit {p.returncode} contradicts its printed verdict — "
                        "broken child, not a claim verdict")
        out.append({"id": cid, "claim": claim, "site": site, "basis": basis,
                    "verdict": verdict, "measured": measured, "pid": pid})
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--seed", type=int, default=20260831,
                    help="seeds the EXECUTION ORDER; recorded with the result so the run "
                         "reproduces (a wall-clock shuffle would not)")
    ap.add_argument("--order-independence", action="store_true",
                    help="run under two seeds and require identical verdicts")
    ap.add_argument("--run-one", metavar="ID",
                    help="CHILD MODE: run exactly this assertion in this process and report "
                         "the verdict as the exit code (0 holds / 1 fails / 9 could not run)")
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()

    if args.run_one:
        return run_one(args.run_one)

    if not ASSERTIONS:
        print("claim-assertions: FLOOR: no assertions registered", file=sys.stderr)
        return 2

    results = run(args.seed)

    # THE FLOOR THAT MAKES THE DESIGN OBSERVABLE RATHER THAN CLAIMED: every assertion must
    # report a DISTINCT pid. Two sharing one would mean they ran in one process, which is the
    # property the owner's directive is about — and a harness that silently regressed to
    # in-process calls would otherwise print exactly the same verdicts.
    pids = [r["pid"] for r in results if r["pid"] != "-"]
    if len(set(pids)) != len(pids):
        print(f"claim-assertions: FLOOR: {len(pids) - len(set(pids))} assertion(s) shared a "
              "process — the independence this harness exists for is not present, so no "
              "verdict above means what it says", file=sys.stderr)
        return 2
    if not pids:
        print("claim-assertions: FLOOR: no assertion reported a pid — every child failed to "
              "run, which reads exactly like a clean sweep", file=sys.stderr)
        return 2

    if args.order_independence:
        other = args.seed + 1
        second = {r["id"]: r["verdict"] for r in run(other)}
        first = {r["id"]: r["verdict"] for r in results}
        if first != second:
            diff = [k for k in first if first[k] != second[k]]
            print(f"claim-assertions: FLOOR: verdicts differ between seed {args.seed} and "
                  f"{other} on {diff} — the assertions are COUPLED, which is a fault in this "
                  "harness and not a finding about any claim", file=sys.stderr)
            return 2
        print(f"order-independence: identical verdicts under seeds {args.seed} and {other} "
              f"over {len(first)} assertion(s)")

    if args.json:
        import json
        json.dump({"seed": args.seed, "results": results,
                   "non_convertible": [{"id": i, "claim": c, "why": w}
                                       for i, c, w in NON_CONVERTIBLE]},
                  sys.stdout, indent=2, sort_keys=True)
        print()
        return 0

    tally = {HOLDS: 0, FAILS: 0, GONE: 0, NORUN: 0}
    print(f"claim assertions — execution order seeded {args.seed}, decoupled from the order "
          f"the claims were written;\neach ran in its OWN process ({len(set(pids))} distinct "
          f"pids over {len(pids)} assertion(s)), sharing no context with the session that "
          "wrote them\n")
    for r in sorted(results, key=lambda r: r["id"]):
        tally[r["verdict"]] += 1
        print(f"  {r['verdict']:<7} {r['id']}  {r['site']}   [pid {r['pid']}]")
        print(f"          basis:    {r['basis']}")
        print(f"          claim:    \"{r['claim']}\"")
        print(f"          measured: {r['measured']}")
    print(f"\n{tally[HOLDS]} HOLDS · {tally[FAILS]} FAILS · {tally[GONE]} WITHDRAWN · "
          f"{tally[NORUN]} NO-RUN over {len(results)} convertible claim(s)")
    print(f"{len(NON_CONVERTIBLE)} claim(s) NOT CONVERTIBLE, reported and never forced:")
    for cid, claim, why in NON_CONVERTIBLE:
        print(f"  {cid}  \"{claim}\"\n        {why}")
    print("\nNOT A GATE: the exit code is harness health. Whether a FAILS should block a "
          "commit is `.3`/`.4`'s ruling.")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Floor as exc:
        print(f"claim-assertions: FLOOR: {exc}", file=sys.stderr)
        sys.exit(2)
