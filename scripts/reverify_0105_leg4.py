#!/usr/bin/env python3
"""Compare the final Yosys port totals and cell histogram of two flat modules."""

import argparse
import json
from pathlib import Path
import sys


def signature(report: object) -> tuple[str, tuple[int, ...], dict[str, int]]:
    modules = report.get("modules") if isinstance(report, dict) else None
    if not isinstance(modules, dict) or len(modules) != 1:
        raise ValueError("expected exactly one flat module in the Yosys report")
    (name, stats), = modules.items()
    if not isinstance(stats, dict):
        raise ValueError(f"{name}: missing module statistics")
    counts = tuple(stats.get(key) for key in ("num_ports", "num_port_bits", "num_cells"))
    if any(type(value) is not int or value < 0 for value in counts):
        raise ValueError(f"{name}: invalid port or cell counts")
    cells = stats.get("num_cells_by_type")
    if not isinstance(cells, dict) or any(type(value) is not int or value <= 0 for value in cells.values()):
        raise ValueError(f"{name}: invalid cell histogram")
    if sum(cells.values()) != counts[2]:
        raise ValueError(f"{name}: total cell count disagrees with its histogram")
    return name, counts, cells


def self_test() -> int:
    stats = {
        "num_ports": 3,
        "num_port_bits": 8,
        "num_cells": 5,
        "num_cells_by_type": {"$_AND_": 2, "$_OR_": 3},
        "num_wire_bits": 14,
    }

    def report(**changes):
        return {"modules": {"example": {**stats, **changes}}}

    baseline = signature(report())
    checks = [
        ("an internal wire difference preserves the signature",
         signature(report(num_wire_bits=15)) == baseline),
        ("a different cell mix is visible at the same total count",
         signature(report(num_cells_by_type={"$_AND_": 3, "$_OR_": 2})) != baseline),
        ("a port-width difference is visible",
         signature(report(num_port_bits=9)) != baseline),
    ]
    for label, bad in (
        ("a missing report is rejected", {}),
        ("an inconsistent cell total is rejected", report(num_cells=6)),
    ):
        try:
            signature(bad)
        except ValueError:
            checks.append((label, True))
        else:
            checks.append((label, False))
    for label, passed in checks:
        print(f"{'PASS' if passed else 'FAIL'} {label}")
    failed = sum(not passed for _, passed in checks)
    print(f"Yosys statistics control: {len(checks)} rows, {failed} failed")
    return int(failed != 0)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reports", type=Path, nargs="*", help="two Yosys stat -json reports")
    reports = parser.parse_args().reports
    if not reports:
        return self_test()
    if len(reports) != 2:
        parser.error("provide both reports or omit both to run the controls")

    stats = []
    for path in reports:
        try:
            stats.append(signature(json.loads(path.read_text(encoding="utf-8"))))
        except (OSError, ValueError) as exc:
            print(f"{path}: {exc}", file=sys.stderr)
            return 2
    if stats[0] != stats[1]:
        for path, (module, counts, cells) in zip(reports, stats):
            print(f"{path}: {module}, ports/bits/cells {counts}, histogram {cells}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
