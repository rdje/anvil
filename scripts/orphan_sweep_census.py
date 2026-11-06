#!/usr/bin/env python3
"""How much of "zero orphan gates" is construction, and how much is the sweep after it.

`RULE-18-COMPACTION.1`. `orphans=0` is read after `compact_node_ids`, a reachability sweep, so it
cannot say what construction produced. `finalize_generated_module` reports the stage counts on its
`module finalized` trace line, and this adds them up over a corpus.

THE BINARY'S LOG IS THE PRODUCER, read rather than recomputed, so this instrument holds no second
copy of what an orphan is. It reports two measures because they answer different questions:

  one-hop orphans   `count_orphan_gates`: a gate no node, flop input, output drive or instance
                    input holds. Rule 18's own predicate.
  gates removed     what the sweep deleted. A dead flop's input cone counts here and not above,
                    because `flop.d` holds it, so this is usually the larger number.

The two are not nested. Nothing here says which gates were dead for which reason; that takes
attribution, which is `RULE-18-COMPACTION.2`'s job.

Raising a knob draws from the random stream, so two `--strategy` or `--config` runs are different
designs. Compare rates, never counts.

NOT A GATE: it builds a binary and shells out. Exit `0` measured, `2` refused or a floor tripped.
A zero is a result only with a live denominator, so an empty corpus or a line missing a field is a
floor. Deterministic for fixed arguments. Paths are repository-relative.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BINARY = os.path.join(ROOT, "target", "release", "anvil")
DEADLINE_SECONDS = 300
MARKER = "module finalized"
FIELDS = ("nodes", "flops", "orphans", "compacted", "orphans_at_entry", "orphans_before_compact",
          "gates_at_entry", "gates_before_compact", "gates_after_compact", "flops_before_compact")
FIELD = re.compile(r"\b([a-z_]+)=(\d+)\b")


class Floor(Exception):
    """A condition under which the run's numbers would mean nothing."""


def parse_finalized_lines(text: str) -> list[dict[str, int]]:
    """One dict per `module finalized` line. A line missing a field is a floor, never a zero."""
    rows = []
    for line in text.splitlines():
        if MARKER not in line:
            continue
        found = {k: int(v) for k, v in FIELD.findall(line)}
        missing = [f for f in FIELDS if f not in found]
        if missing:
            raise Floor(f"a finalized line carries no {missing}: {line[:160]}")
        rows.append({f: found[f] for f in FIELDS})
    return rows


def summarize(rows: list[dict[str, int]]) -> dict[str, float]:
    """Totals plus the module-count partitions. Floors on anything that cannot be a measurement."""
    if not rows:
        raise Floor("no module was measured")
    total = {f: sum(r[f] for r in rows) for f in FIELDS}
    if total["gates_at_entry"] == 0 or total["gates_before_compact"] == 0:
        raise Floor("no gates were counted, so every share below would be vacuous")
    removed = total["gates_before_compact"] - total["gates_after_compact"]
    if removed < 0:
        raise Floor(f"the sweep added {-removed} gates, which it cannot do")
    if removed > total["compacted"]:
        raise Floor(f"{removed} gates removed but only {total['compacted']} nodes compacted")
    return {
        **total,
        "modules": len(rows),
        "gates_removed": removed,
        "non_gates_removed": total["compacted"] - removed,
        "flops_after_compact": total["flops"],
        "flops_removed": total["flops_before_compact"] - total["flops"],
        "modules_with_orphans_at_entry": sum(r["orphans_at_entry"] > 0 for r in rows),
        "modules_with_gates_removed": sum(
            r["gates_before_compact"] > r["gates_after_compact"] for r in rows),
        "modules_with_orphans_after": sum(r["orphans"] > 0 for r in rows),
        "worst_orphans_at_entry": max(r["orphans_at_entry"] for r in rows),
    }


def pct(part: float, whole: float) -> str:
    return f"{100 * part / whole:.1f} %" if whole else "n/a"


def report(s: dict[str, float], title: str) -> None:
    print(f"orphan-sweep-census: {title}")
    print(f"  modules measured                     {s['modules']}")
    print("\n  ONE-HOP ORPHANS (Rule 18's own predicate)")
    print(f"    entering finalization              {s['orphans_at_entry']:>7} of "
          f"{s['gates_at_entry']} gates  {pct(s['orphans_at_entry'], s['gates_at_entry'])}"
          f"   in {s['modules_with_orphans_at_entry']} of {s['modules']} modules"
          f"   worst module {s['worst_orphans_at_entry']}")
    print(f"    just before the sweep              {s['orphans_before_compact']:>7} of "
          f"{s['gates_before_compact']} gates  "
          f"{pct(s['orphans_before_compact'], s['gates_before_compact'])}")
    print(f"    after the sweep                    {s['orphans']:>7}"
          f"   in {s['modules_with_orphans_after']} of {s['modules']} modules")
    print("\n  WHAT THE SWEEP REMOVED")
    print(f"    gates                              {s['gates_removed']:>7} of "
          f"{s['gates_before_compact']}  {pct(s['gates_removed'], s['gates_before_compact'])}"
          f"   in {s['modules_with_gates_removed']} of {s['modules']} modules")
    print(f"    other nodes                        {s['non_gates_removed']:>7}")
    print(f"    flops                              {s['flops_removed']:>7} of "
          f"{s['flops_before_compact']}  {pct(s['flops_removed'], s['flops_before_compact'])}")
    print(f"\n  gates left in the finished modules   {s['gates_after_compact']:>7}")


def build() -> None:
    proc = subprocess.run(["cargo", "build", "--release", "--bin", "anvil", "--quiet"], cwd=ROOT,
                          capture_output=True, text=True, timeout=1800)
    if proc.returncode:
        raise Floor(f"the build failed: {proc.stderr[-400:]}")


def run_seed(seed: int, extra: list[str]) -> str:
    try:
        proc = subprocess.run([BINARY, "--seed", str(seed), "--trace", "medium", *extra], cwd=ROOT,
                              capture_output=True, text=True, timeout=DEADLINE_SECONDS)
    except subprocess.TimeoutExpired as exc:
        raise Floor(f"seed {seed} passed the {DEADLINE_SECONDS} s deadline") from exc
    if proc.returncode:
        raise Floor(f"seed {seed} exited {proc.returncode}: {proc.stderr[-300:]}")
    return proc.stderr


def self_test() -> int:
    """Rung R1: constructed lines, with no build and no binary."""
    failures = 0

    def check(label: str, ok: bool) -> None:
        nonlocal failures
        print(f"{'PASS' if ok else 'FAIL'}  {label}")
        failures += 0 if ok else 1

    def line(**over: int) -> str:
        base = {"nodes": 90, "flops": 3, "orphans": 0, "compacted": 12, "orphans_at_entry": 4,
                "orphans_before_compact": 5, "gates_at_entry": 80, "gates_before_compact": 70,
                "gates_after_compact": 60, "flops_before_compact": 4}
        base.update(over)
        return "INFO x: ✅ module finalized " + " ".join(f"{k}={v}" for k, v in base.items())

    rows = parse_finalized_lines("noise\n" + line() + "\nmore noise\n" + line(orphans_at_entry=0))
    check("S1 only finalized lines are read", len(rows) == 2)
    s = summarize(rows)
    check("S2 totals add up", s["orphans_at_entry"] == 4 and s["gates_at_entry"] == 160)
    check("S3 gates removed is before minus after", s["gates_removed"] == 20)
    check("S4 the non-gate share is what the node count leaves", s["non_gates_removed"] == 4)
    check("S5 flops removed comes from the two flop counts", s["flops_removed"] == 2)
    check("S6 a module with no entry orphans is not counted as having them",
          s["modules_with_orphans_at_entry"] == 1)

    def floors(text: str) -> bool:
        try:
            summarize(parse_finalized_lines(text))
        except Floor:
            return True
        return False

    check("S7 an empty corpus is a floor, not a zero", floors("nothing relevant\n"))
    check("S8 a line missing a field is a floor",
          floors(line().replace("gates_at_entry=80", "")))
    check("S9 no gates at all is a floor",
          floors(line(gates_at_entry=0, gates_before_compact=0, gates_after_compact=0, compacted=0)))
    check("S10 a sweep that adds gates is a floor", floors(line(gates_after_compact=99)))
    check("S11 more gates removed than nodes compacted is a floor", floors(line(compacted=1)))
    check("S12 a real line does not trip a floor", not floors(line()))
    check("S13 a field name is matched whole",
          parse_finalized_lines(line().replace(" orphans=0", " orphans=7"))[0]["orphans"] == 7)

    print(f"orphan-sweep-census self-test: {13 - failures} of 13 rows passed")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("--seeds", type=int, default=40)
    parser.add_argument("--seed-start", type=int, default=1)
    parser.add_argument("--strategy", help="forwarded as --construction-strategy")
    parser.add_argument("--config", help="forwarded as --config, a JSON knob file")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()

    extra: list[str] = []
    if args.strategy:
        extra += ["--construction-strategy", args.strategy]
    if args.config:
        extra += ["--config", args.config]
    last = args.seed_start + args.seeds - 1
    title = f"seeds {args.seed_start}..{last}" + (f", {' '.join(extra)}" if extra else ", default knobs")
    try:
        build()
        rows: list[dict[str, int]] = []
        for seed in range(args.seed_start, last + 1):
            rows += parse_finalized_lines(run_seed(seed, extra))
        summary = summarize(rows)
    except Floor as exc:
        print(f"orphan-sweep-census: FLOOR: {exc}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps({"corpus": title, **summary}, indent=2))
    else:
        report(summary, title)
    return 0


if __name__ == "__main__":
    sys.exit(main())
