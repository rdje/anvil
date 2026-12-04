#!/usr/bin/env python3
"""Review shifts in two flat ANVIL RTL artifacts with bounded Yosys SAT."""

from __future__ import annotations

import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

import rtl_netlist_equiv as equiv
from rtl_netlist_modules import source_tokens


ROOT = Path(__file__).resolve().parents[1]
SCRATCH = ROOT / ".cache/scratch/default-output-review"
IDENTIFIER = r"[A-Za-z_][A-Za-z0-9_]*"
OPERAND = rf"(?:{IDENTIFIER}|[0-9]+'[bBoOdDhH][0-9a-fA-F_xXzZ]+|[0-9]+)"
SHIFT = re.compile(
    rf"\bassign\s+(?P<wire>{IDENTIFIER})\s*=\s*{OPERAND}\s*(?:<<|>>)\s*{OPERAND}\s*;"
)
SHIFT_OPERATOR = re.compile(r"<<<?|>>>?")
VERDICTS = ("zero", "nonzero", "timeout", "error")


def flat_source(path: Path) -> tuple[str, str, dict[str, str]]:
    source = path.read_text(encoding="utf-8")
    tokens = source_tokens(source)
    if "`" in tokens or re.search(r"\$readmem[bh]\b", tokens):
        raise ValueError(f"{path.name} requires preprocessing or external memory data")
    modules = re.findall(rf"\bmodule\s+({IDENTIFIER})\s*\(", tokens)
    if len(modules) != 1 or len(re.findall(r"\bmodule\b", tokens)) != 1:
        raise ValueError(f"{path.name} needs one flat module with a concrete port list")
    matches = list(SHIFT.finditer(tokens))
    if len(matches) != len(SHIFT_OPERATOR.findall(tokens)):
        raise ValueError(f"{path.name} has a shift outside a direct assignment")
    shifts = {m["wire"]: " ".join(m[0].split()) for m in matches}
    if len(shifts) != len(matches):
        raise ValueError(f"{path.name} assigns a shift destination more than once")
    return source, modules[0], shifts


def yosys(work: Path, commands: list[str], timeout: int) -> subprocess.CompletedProcess:
    (work / "run.ys").write_text("\n".join([*commands, ""]), encoding="utf-8")
    return equiv.run_replay_tool(["yosys", "-s", "run.ys"], work, timeout)


def prepare(work: Path, source: str, top: str) -> dict:
    work.mkdir(parents=True, exist_ok=True)
    (work / "input.sv").write_text(source, encoding="utf-8")
    result = yosys(work, [
        "read_verilog -sv input.sv",
        f"hierarchy -check -top {top}",
        "proc",
        "write_json interface.json",
        # Removing the flop cells leaves their Q wires unconstrained for SAT.
        "delete t:$*dff*",
        "write_rtlil free-state.il",
    ], 60)
    if result.returncode:
        raise ValueError(f"Yosys could not prepare {top}: {result.stderr.strip()[-300:]}")
    modules = json.loads((work / "interface.json").read_text(encoding="utf-8"))["modules"]
    if modules.keys() != {top}:
        raise ValueError(f"{top} instantiates another module")
    return modules[top]


def shift_verdict(output: str, status: int) -> str:
    result = equiv.classify(output, status)
    if result == "timeout":
        return "timeout"
    if status:
        return "error"
    return {"proved": "zero", "counterexample": "nonzero"}.get(result, "error")


def prove_shift(work: Path, top: str, wire: str, width: int, limit: int) -> dict:
    try:
        result = yosys(work, [
            "read_rtlil free-state.il",
            f"sat -timeout {limit} -prove {wire} {width}'b0 {top}",
        ], limit + 15)
    except subprocess.TimeoutExpired:
        return {"verdict": "timeout"}
    output = result.stdout + "\n" + result.stderr
    verdict = shift_verdict(output, result.returncode)
    evidence = {"verdict": verdict}
    if verdict == "error":
        evidence["error"] = (result.stderr.strip() or result.stdout.strip())[-300:]
    return evidence


def audit_artifact(path: Path, work: Path, limit: int) -> dict:
    source, top, shifts = flat_source(path)
    module = prepare(work, source, top)
    rows = []
    for wire, assignment in shifts.items():
        width = len(module["netnames"].get(wire, {}).get("bits", ()))
        if not width:
            raise ValueError(f"{path.name} has no elaborated wire for {wire}")
        rows.append({"wire": wire, "assignment": assignment, "width": width,
                     **prove_shift(work, top, wire, width, limit)})
    tallies = Counter(row["verdict"] for row in rows)
    return {"module": top, "counts": {verdict: tallies[verdict] for verdict in VERDICTS}, "shifts": rows}


def shift_audit(before: Path, after: Path, work: Path, limit: int) -> dict:
    baseline = audit_artifact(before, work / "before", limit)
    candidate = audit_artifact(after, work / "after", limit)
    complete = not any(report["counts"][status] for report in (baseline, candidate)
                       for status in ("timeout", "error"))
    return {"before": baseline, "after": candidate, "complete": complete}


def self_test(work: Path) -> None:
    before = work / "before.sv"
    after = work / "after.sv"
    source = """module sample(input logic clk, output logic [1:0] o);
    logic [1:0] q, can_be_nonzero, always_zero;
    always_ff @(posedge clk) q <= 2'b00;
    assign can_be_nonzero = q >> 1'b1;
    assign always_zero = q >> 2'b10;
    assign o = can_be_nonzero | always_zero;
endmodule
"""
    before.write_text(source, encoding="utf-8")
    after.write_text(source.replace("q >> 2'b10", "2'b00").replace("can_be_nonzero", "renamed"),
                     encoding="utf-8")
    report = shift_audit(before, after, work, 5)
    actual = [[(row["wire"], row["verdict"]) for row in report[side]["shifts"]]
              for side in ("before", "after")]
    expected = [[("can_be_nonzero", "nonzero"), ("always_zero", "zero")], [("renamed", "nonzero")]]
    if not report["complete"] or actual != expected:
        raise ValueError(f"free-state and renumbering controls failed: {report}")
    for text, status, expected_verdict in [
        ("yosys> sat -timeout 5\nERROR: signal missing", 1, "error"),
        ("Interrupted SAT solver: TIMEOUT!", 0, "timeout"),
        ("SAT proof finished - no model found: SUCCESS!", 1, "error"),
    ]:
        if shift_verdict(text, status) != expected_verdict:
            raise ValueError(f"transcript control did not report {expected_verdict}: {text}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", nargs="?", type=Path)
    parser.add_argument("after", nargs="?", type=Path)
    parser.add_argument("--sat-timeout", type=int, default=20, help="seconds per SAT query")
    parser.add_argument("--self-test", action="store_true", help="run the shift and verdict controls")
    args = parser.parse_args()
    if args.sat_timeout <= 0:
        parser.error("--sat-timeout must be positive")
    if args.self_test:
        if args.before is not None or args.after is not None:
            parser.error("--self-test takes no artifacts")
    elif args.before is None or args.after is None:
        parser.error("supply both generated RTL artifacts")

    try:
        SCRATCH.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="review-", dir=SCRATCH) as scratch:
            work = Path(scratch)
            if args.self_test:
                self_test(work)
                print("Shift audit controls passed")
                return 0
            before, after = args.before.resolve(), args.after.resolve()
            if not all(path.is_relative_to(ROOT) and path.is_file() for path in (before, after)):
                raise ValueError("both artifacts must be files within the repository")
            report = shift_audit(before, after, work, args.sat_timeout)
            print(json.dumps(report, indent=2))
            return 0 if report["complete"] else 1
    except (OSError, ValueError, KeyError, subprocess.TimeoutExpired) as exc:
        print(f"default output review: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
