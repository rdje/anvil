#!/usr/bin/env python3
"""Two concurrent test PROCESSES on one clone, raced against each other on purpose.

`CI-GATE-HEALTH.10`, promoting a reproduction that would otherwise have lived only in a
transcript. The defect: `anvil::paths::sandbox_root()` resolves to one directory per
CHECKOUT, so a fixture that joins a fixed name onto it is unique among *tests* and shared
among *processes*. Under one `cargo test` that is safe — libtest's parallelism is threads
inside one process, and the names do not collide. Under two, one run's `remove_dir_all` on
entry deletes the tree the other is mid-write in, and the panic names the writer under test
(`write_bundle: ... introspection.json: No such file or directory`) rather than the fixture
underneath it. The suite manufactures a red that reads exactly like a product defect.

WHY THIS IS AN INSTRUMENT AND NOT A DOCTRINE CHECK. `DOCTRINE_ENFORCEMENT.md` §4(3)
requires a check to be deterministic; a race is the opposite of deterministic by
construction, and this probe's own honest claim is *"the collision reproduced k times in R
attempts"*, never *"the tree is compliant"*. So the exit code is INSTRUMENT HEALTH — the
same line `book_prose_census.py` and `hunt_sweep.py` draw. A run that reproduces the race
exits `0` and says so; a tripped floor exits `2`.

THE FLOOR THAT MATTERS IS THE OVERLAP ONE, because every other failure mode of a race
reproducer looks like good news. A pair that never actually ran at the same time reports
zero collisions and is indistinguishable, in its output, from a repaired tree — decision
[`0047`](../docs/decisions/0047-negative-control-carrier-is-the-mutation.md)'s *the
experiment never ran*, arriving through the schedule instead of through a mutation. So each
round records both processes' wall intervals and asserts they intersect, and a run where no
round overlapped is a **floor**, not a verdict. `--serialize` is the free rung-R1 sweep that
proves the floor can fire: it runs the same pair back-to-back, and must trip it.

FLOORS at exit 2: `--rounds` below 1; the test binary could not be built or located; the
`--test` filter matched **no** test (a renamed test must never read as a clean tree); no
round overlapped.

`--command` runs an arbitrary argv as the pair instead of a test-binary filter. It exists so
the failure-counting leg can be exercised against commands whose verdict is known outright
(`--self-test` rows S4/S5), and so the next fixture race does not need a second script.

Deterministic in everything except the thing under study: no network, no randomness. Reads
and builds the repository; writes only under `.cache/scratch/`. Paths are repository-root
relative.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# The leaf whose live occurrence opened `CI-GATE-HEALTH.10`. It is a default, not a
# hardcoded subject: `--test` re-points the probe without editing this file.
DEFAULT_TEST = "hunt::tests::write_bundle_emits_a_self_contained_reproducer_directory"

# libtest's `--list` summary line, which carries the match count for the filter.
LIST_SUMMARY = re.compile(r"^(\d+) tests?, \d+ benchmark", re.M)

SCRATCH = os.path.join(".cache", "scratch", "concurrent-fixture-race")


class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2)."""


def build_lib_test_binary() -> str:
    """Build the lib test binary once, up front, and return its path.

    Built here rather than raced: two `cargo test` processes contend on the build
    directory lock, so a probe that let them build would be measuring cargo's lock and
    calling it concurrency.
    """
    proc = subprocess.run(
        ["cargo", "test", "--lib", "--no-run", "--message-format=json"],
        cwd=ROOT, capture_output=True, text=True)
    if proc.returncode != 0:
        raise Floor(f"cargo test --lib --no-run failed (exit {proc.returncode})")
    executable = None
    for line in proc.stdout.splitlines():
        try:
            msg = json.loads(line)
        except json.JSONDecodeError:
            continue
        if (msg.get("reason") == "compiler-artifact"
                and msg.get("profile", {}).get("test")
                and msg.get("executable")):
            executable = msg["executable"]
    if not executable:
        raise Floor("no lib test executable in cargo's artifact stream")
    return executable


def matched_tests(binary: str, test: str) -> int:
    """How many tests the `--exact` filter selects — the anti-vacuity count."""
    proc = subprocess.run([binary, "--exact", test, "--list"],
                          cwd=ROOT, capture_output=True, text=True)
    if proc.returncode != 0:
        raise Floor(f"{binary} --list failed (exit {proc.returncode})")
    found = LIST_SUMMARY.search(proc.stdout)
    if not found:
        raise Floor("could not parse libtest's --list summary")
    return int(found.group(1))


def one_round(command: list[str], serialize: bool) -> dict:
    """Run the pair once. Returns both exit codes and whether the two runs overlapped."""
    logs = os.path.join(ROOT, SCRATCH)
    os.makedirs(logs, exist_ok=True)

    def spawn(slot: str):
        handle = open(os.path.join(logs, f"{slot}.log"), "w", encoding="utf-8")
        started = time.monotonic()
        return subprocess.Popen(command, cwd=ROOT, stdout=handle,
                                stderr=subprocess.STDOUT), handle, started

    if serialize:
        # The rung-R1 sweep: same pair, no overlap. It must trip the overlap floor.
        spans, codes = [], []
        for slot in ("a", "b"):
            proc, handle, started = spawn(slot)
            code = proc.wait()
            handle.close()
            spans.append((started, time.monotonic()))
            codes.append(code)
    else:
        proc_a, handle_a, start_a = spawn("a")
        proc_b, handle_b, start_b = spawn("b")
        code_a = proc_a.wait()
        end_a = time.monotonic()
        code_b = proc_b.wait()
        end_b = time.monotonic()
        handle_a.close()
        handle_b.close()
        spans, codes = [(start_a, end_a), (start_b, end_b)], [code_a, code_b]

    overlapped = min(spans[0][1], spans[1][1]) > max(spans[0][0], spans[1][0])
    return {"exit_a": codes[0], "exit_b": codes[1], "overlapped": overlapped}


def probe(command: list[str], rounds: int, serialize: bool) -> dict:
    if rounds < 1:
        raise Floor(f"--rounds {rounds}: nothing to observe")
    results = [one_round(command, serialize) for _ in range(rounds)]
    overlapping = sum(1 for r in results if r["overlapped"])
    if overlapping == 0:
        raise Floor(
            f"no round of {rounds} ran concurrently — the pair never overlapped, so a "
            "zero-collision result would be a fact about the schedule, not the tree")
    collided = sum(1 for r in results if r["exit_a"] != 0 or r["exit_b"] != 0)
    return {"command": command, "rounds": rounds, "serialize": serialize,
            "overlapping_rounds": overlapping, "collided_rounds": collided,
            "rounds_detail": results}


def report(res: dict) -> None:
    print(f"concurrent-fixture-race: {' '.join(res['command'])}")
    print(f"  rounds            {res['rounds']}")
    print(f"  overlapping       {res['overlapping_rounds']}")
    print(f"  collided          {res['collided_rounds']}")
    if res["collided_rounds"]:
        print(f"  VERDICT: the race REPRODUCES — {res['collided_rounds']} of "
              f"{res['rounds']} rounds had a failing process.")
    else:
        print(f"  VERDICT: no collision in {res['rounds']} overlapping rounds.")


def self_test() -> int:
    """Every floor by name, plus the two rows that prove the counting leg is live."""
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    def floors(rid: str, why: str, **kwargs) -> None:
        try:
            probe(**kwargs)
            row(rid, False, f"{why} ⇒ floor did NOT fire")
        except Floor:
            row(rid, True, f"{why} ⇒ floor fires")

    true_cmd, false_cmd = ["/usr/bin/true"], ["/usr/bin/false"]

    # F1 — a round count that observes nothing is a broken invocation, not a clean tree.
    floors("F1", "--rounds 0", command=true_cmd, rounds=0, serialize=False)

    # F2 — a filter matching no test. Asserted against the real binary so the row cannot
    # pass on a fixture the repository does not have.
    try:
        binary = build_lib_test_binary()
        row("S0", True, "the lib test binary builds and is locatable")
        row("F2", matched_tests(binary, "no_such_test_at_all") == 0,
            "an unknown --test name matches 0 tests ⇒ the caller's floor fires")
        # The discriminating half: the default subject must NOT look like a miss.
        row("S1", matched_tests(binary, DEFAULT_TEST) == 1,
            f"the default subject still matches exactly one test ({DEFAULT_TEST})")
    except Floor as exc:
        row("S0", False, f"the lib test binary could not be built or located: {exc}")
        row("F2", False, "skipped — no binary")
        row("S1", False, "skipped — no binary")

    # F3 — the overlap floor, fired by the free parameter sweep rather than a mutation.
    floors("F3", "--serialize runs the pair back-to-back",
           command=true_cmd, rounds=2, serialize=True)

    # S2 — and the same call WITHOUT the sweep must not trip it, or F3 proved nothing.
    try:
        res = probe(command=true_cmd, rounds=2, serialize=False)
        row("S2", res["overlapping_rounds"] > 0,
            "the concurrent form overlaps ⇒ the floor above is the sweep's doing")
        row("S3", res["collided_rounds"] == 0,
            "a pair that cannot fail reports 0 collided rounds (the silent half)")
    except Floor as exc:
        row("S2", False, f"the concurrent form tripped a floor: {exc}")
        row("S3", False, "skipped — floor")

    # S4 — the counting leg fires. A pair that always fails must report every round.
    try:
        res = probe(command=false_cmd, rounds=2, serialize=False)
        row("S4", res["collided_rounds"] == res["rounds"],
            "a pair that always fails reports every round collided (the loud half)")
    except Floor as exc:
        row("S4", False, f"the always-failing pair tripped a floor: {exc}")

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<4} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"concurrent-fixture-race --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--test", default=DEFAULT_TEST,
                    help="libtest filter to race against itself (exact match)")
    ap.add_argument("--command", nargs=argparse.REMAINDER,
                    help="run this argv as the pair instead of a test-binary filter")
    ap.add_argument("--rounds", type=int, default=25)
    ap.add_argument("--serialize", action="store_true",
                    help="run each pair back-to-back — the rung-R1 sweep that must trip "
                         "the overlap floor")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        if args.command:
            command = args.command
        else:
            binary = build_lib_test_binary()
            matched = matched_tests(binary, args.test)
            if matched < 1:
                raise Floor(
                    f"--test {args.test} matches no test — a renamed or deleted subject "
                    "must not read as a clean tree")
            command = [binary, "--exact", args.test]
        res = probe(command, args.rounds, args.serialize)
    except Floor as exc:
        print(f"concurrent-fixture-race: FLOOR: {exc}", file=sys.stderr)
        return 2

    if args.json:
        print(json.dumps(res, indent=2, sort_keys=True))
    else:
        report(res)
    return 0


if __name__ == "__main__":
    sys.exit(main())
