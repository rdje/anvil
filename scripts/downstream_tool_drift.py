#!/usr/bin/env python3
"""Compare installed downstream tool versions with recorded matrix runs."""

from __future__ import annotations

import argparse
import csv
from pathlib import Path
import re
import subprocess
import tempfile

from rtl_netlist_equiv import run_replay_tool


ROOT = Path(__file__).resolve().parents[1]
SCRATCH = ROOT / ".cache/scratch/downstream-tool-drift"
BASELINES = ROOT / "docs/downstream-tool-baselines.tsv"
RELEASE = r"[0-9]+(?:\.[0-9]+)+"
VERSION = rf"{RELEASE}(?:[+-][A-Za-z0-9._-]+)?"
TOOLS = {
    "verilator": ("--version", re.compile(rf"^Verilator ({VERSION})\b", re.M)),
    "yosys": ("--version", re.compile(rf"^Yosys ({VERSION})\b", re.M)),
    "iverilog": ("-V", re.compile(rf"^Icarus Verilog version ({VERSION})\b", re.M)),
}


def matrix_gates() -> list[str]:
    source = (ROOT / "src/bin/tool_matrix.rs").read_text(encoding="utf-8")
    _, start, rest = source.partition("static GATES: &[GateSpec] = &[\n")
    table, end, _ = rest.partition("\n];")
    flags = re.findall(r'^\s*flag: "--([a-z0-9-]+)",$', table, re.M)
    if not start or not end or not flags or len(set(flags)) != len(flags) or len(flags) != table.count("GateSpec {"):
        raise ValueError("could not read the tool_matrix gate registry")
    return flags


def read_baselines(gates: list[str]) -> dict[str, dict[str, str]]:
    recorded = {}
    with BASELINES.open(encoding="utf-8", newline="") as stream:
        rows = csv.DictReader(stream, delimiter="\t")
        if rows.fieldnames != ["plan", *TOOLS, "record"]:
            raise ValueError("wrong columns in docs/downstream-tool-baselines.tsv")
        for row in rows:
            plan = row["plan"]
            if None in row or not all(row.values()) or plan not in gates or plan in recorded:
                raise ValueError(f"invalid or repeated baseline for {plan!r}")
            if not all(row[name] == "?" or re.fullmatch(VERSION, row[name]) for name in TOOLS):
                raise ValueError(f"invalid tool version for {plan}")
            relative = Path(row["record"])
            record = ROOT / relative
            if relative.is_absolute() or not record.resolve().is_relative_to(ROOT) or not record.is_file():
                raise ValueError(f"missing run record for {plan}")
            recorded[plan] = row
    return recorded


def installed_versions(work: Path) -> dict[str, str]:
    versions = {}
    for name, (flag, pattern) in TOOLS.items():
        try:
            reply = run_replay_tool([name, flag], work, 5)
        except (OSError, subprocess.TimeoutExpired) as exc:
            print(f"{name} version unavailable ({exc})")
            continue
        match = pattern.search(reply.stdout + "\n" + reply.stderr)
        if reply.returncode == 0 and match:
            versions[name] = match[1]
            print(f"{name} {match[1]}")
        else:
            print(f"{name} version unavailable (exit {reply.returncode})")
    return versions


def check(gates: list[str], recorded: dict[str, dict[str, str]], installed: dict[str, str]) -> int:
    drift = unresolved = False
    for plan in gates:
        changed, unknown = [], []
        baseline = recorded.get(plan, {})
        for name in TOOLS:
            expected, actual = baseline.get(name, "?"), installed.get(name)
            if expected == "?":
                unknown.append(f"{name} version unrecorded")
            elif actual is None:
                unknown.append(f"{name} version unavailable")
            else:
                # Older records give only the release number. Compare at that precision.
                observed = actual
                if re.fullmatch(RELEASE, expected):
                    observed = re.match(RELEASE, actual)[0]
                if observed != expected:
                    changed.append(f"{name} {expected} -> {actual}")
        if changed or unknown:
            reasons = ", ".join([*changed, *unknown])
            print(f"Rerun --{plan} ({reasons})")
            drift |= bool(changed)
            unresolved |= bool(unknown)
        else:
            print(f"Matches --{plan} ({baseline['record']})")
    return 1 if drift else 2 if unresolved else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--plan", action="append", metavar="GATE", help="check only this gate name without its leading --")
    args = parser.parse_args()
    try:
        gates = matrix_gates()
        selected = args.plan or gates
        unknown = set(selected) - set(gates)
        if unknown:
            raise ValueError(f"unknown matrix gate {', '.join(sorted(unknown))}")
        recorded = read_baselines(gates)
        SCRATCH.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="versions-", dir=SCRATCH) as scratch:
            installed = installed_versions(Path(scratch))
        return check(selected, recorded, installed)
    except (OSError, ValueError) as exc:
        parser.exit(2, f"downstream tool drift: {exc}\n")


if __name__ == "__main__":
    raise SystemExit(main())
