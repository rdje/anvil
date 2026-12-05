#!/usr/bin/env python3
"""Review a default-output change with Yosys SAT and paired Icarus simulation."""

from __future__ import annotations

import argparse
from collections import Counter
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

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
DEFAULT_CYCLES = 4_000
SIMULATION_LIMIT = 120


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


def audit_shifts(work: Path, top: str, shifts: dict[str, str], module: dict, limit: int) -> dict:
    rows = []
    for wire, assignment in shifts.items():
        width = len(module["netnames"].get(wire, {}).get("bits", ()))
        if not width:
            raise ValueError(f"{top} has no elaborated wire for {wire}")
        rows.append({"wire": wire, "assignment": assignment, "width": width,
                     **prove_shift(work, top, wire, width, limit)})
    tallies = Counter(row["verdict"] for row in rows)
    return {"module": top, "counts": {verdict: tallies[verdict] for verdict in VERDICTS}, "shifts": rows}


def matched_ports(baseline: dict, candidate: dict) -> dict:
    def signature(ports: dict) -> dict:
        return {name: (len(port["bits"]), port["direction"], port.get("offset", 0),
                       port.get("upto", 0), port.get("signed", 0))
                for name, port in ports.items()}

    before = signature(baseline)
    after = signature(candidate)
    changed = sorted(name for name in before.keys() | after.keys() if before.get(name) != after.get(name))
    if changed:
        raise ValueError(f"the artifact interfaces differ at {', '.join(changed)}")
    for control in ("clk", "rst_n"):
        if before.get(control) != (1, "input", 0, 0, 0):
            raise ValueError(f"the default replay needs a scalar {control} input")
    return baseline


def simulate(source: Path, top: str, stimulus: dict, work: Path, deadline: float) -> dict:
    text, outputs, steps = equiv.replay_bench(top, stimulus, {"clk": 1})
    work.mkdir(parents=True, exist_ok=True)
    bench = work / "bench.sv"
    bench.write_text(text, encoding="utf-8")
    return equiv.simulate([source], bench, work, steps, len(outputs), deadline)


def compare_traces(baseline: dict, candidate: dict, widths: dict[str, int], cycles: int) -> dict:
    if not widths:
        raise ValueError("the paired trace needs at least one output")
    outputs = {name: {"defined_samples": 0, "changed": False, "differences": 0,
                      "defined_differences": 0} for name in widths}
    first_values = {}
    first_difference = None
    # The first row is sampled before the first reset clock edge.
    for step in range(2, cycles + 2):
        for (name, width), left, right in zip(widths.items(), baseline[step], candidate[step], strict=True):
            if len(left) != width or len(right) != width:
                raise ValueError(f"the simulation trace has the wrong width for {name} at cycle {step - 1}")
            row = outputs[name]
            defined = set(left + right) <= {"0", "1"}
            if defined:
                row["defined_samples"] += 1
                if left != first_values.setdefault(name, left):
                    row["changed"] = True
            if left != right:
                row["differences"] += 1
                row["defined_differences"] += int(defined)
                if first_difference is None:
                    first_difference = {"cycle": step - 1, "output": name, "before": left, "after": right}

    verdict = "sampled_agreement"
    if first_difference is not None:
        verdict = "mismatch"
    elif any(row["defined_samples"] != cycles for row in outputs.values()):
        verdict = "unknown"
    elif any(not row["changed"] for row in outputs.values()):
        verdict = "no_transition"
    output_samples = cycles * len(outputs)
    defined_samples = sum(row["defined_samples"] for row in outputs.values())
    scope = {
        "output_samples": output_samples,
        "defined_samples": defined_samples,
        "unresolved_samples": output_samples - defined_samples,
        "defined_differences": sum(row["defined_differences"] for row in outputs.values()),
    }
    return {"verdict": verdict, "sample_scope": scope, "outputs": outputs, "first_difference": first_difference}


def paired_simulation(before_top: str, after_top: str, ports: dict, work: Path,
                      cycles: int, seed: int) -> tuple[dict, dict]:
    deadline = time.monotonic() + SIMULATION_LIMIT
    stimulus = equiv.sampled_stimulus(ports, steps=cycles + 1, seed=seed)
    widths = {name: len(port["bits"]) for name, port in sorted(ports.items()) if port["direction"] == "output"}
    if not widths:
        raise ValueError("the paired trace needs at least one output")
    before = work / "before/input.sv"
    after = work / "after/input.sv"
    baseline = simulate(before, before_top, stimulus, work / "baseline-trace", deadline)
    candidate = simulate(after, after_top, stimulus, work / "candidate-trace", deadline)
    result = {"cycles": cycles, "seed": seed, **compare_traces(baseline, candidate, widths, cycles)}
    if result["verdict"] != "sampled_agreement":
        return result, {"verdict": "skipped"}

    source = after.read_text(encoding="utf-8")
    for name in widths:
        broken = equiv.invert_top_output(source, name)
        if broken is None:
            continue
        path = work / "planted.sv"
        path.write_text(broken, encoding="utf-8")
        trace = simulate(path, after_top, stimulus, work / "planted-trace", deadline)
        control = compare_traces(candidate, trace, widths, cycles)
        output = control["outputs"][name]
        differences = output["defined_differences"]
        return result, {"verdict": "caught" if differences else "missed", "output": name,
                        "defined_samples": output["defined_samples"],
                        "defined_differences": differences, "first_difference": control["first_difference"]}
    return result, {"verdict": "unavailable", "reason": "no continuous output drive to invert"}


def review(before: Path, after: Path, work: Path, limit: int, cycles: int, seed: int) -> dict:
    before_source, before_top, before_shifts = flat_source(before)
    after_source, after_top, after_shifts = flat_source(after)
    before_module = prepare(work / "before", before_source, before_top)
    after_module = prepare(work / "after", after_source, after_top)
    ports = matched_ports(before_module["ports"], after_module["ports"])
    baseline = audit_shifts(work / "before", before_top, before_shifts, before_module, limit)
    candidate = audit_shifts(work / "after", after_top, after_shifts, after_module, limit)
    complete = not any(report["counts"][status] for report in (baseline, candidate)
                       for status in ("timeout", "error"))
    simulation, control = paired_simulation(before_top, after_top, ports, work, cycles, seed)
    passed = complete and simulation["verdict"] == "sampled_agreement" and control["verdict"] == "caught"
    return {"before": baseline, "after": candidate, "complete": complete, "simulation": simulation,
            "control": control, "passed": passed}


def self_test(work: Path) -> None:
    before = work / "before.sv"
    after = work / "after.sv"
    source = """module sample(input logic clk, input logic rst_n, input logic [129:0] i,
                            output logic [1:0] o, output logic wide);
    logic [1:0] q, can_be_nonzero, always_zero;
    always_ff @(posedge clk) q <= 2'b00;
    assign can_be_nonzero = q >> 1'b1;
    assign always_zero = q >> 2'b10;
    assign o = can_be_nonzero | always_zero | (rst_n ? i[1:0] : 2'b00);
    assign wide = i[129];
endmodule
"""
    before.write_text(source, encoding="utf-8")
    after.write_text(source.replace("q >> 2'b10", "2'b00").replace("can_be_nonzero", "renamed"),
                     encoding="utf-8")
    report = review(before, after, work, 5, 16, 0)
    actual = [[(row["wire"], row["verdict"]) for row in report[side]["shifts"]]
              for side in ("before", "after")]
    expected = [[("can_be_nonzero", "nonzero"), ("always_zero", "zero")], [("renamed", "nonzero")]]
    if not report["complete"] or actual != expected:
        raise ValueError(f"free-state and renumbering controls failed: {report}")
    if not report["passed"] or report["control"]["defined_differences"] != 16:
        raise ValueError(f"the wide-input or inversion control failed: {report}")
    if report["simulation"]["sample_scope"] != {
        "output_samples": 32, "defined_samples": 32, "unresolved_samples": 0, "defined_differences": 0,
    } or report["control"]["defined_samples"] != 16:
        raise ValueError(f"the paired trace or planted control has the wrong sample count: {report}")
    for left, right, verdict, defined, differences in [
        ("00", "01", "mismatch", 1, 1),
        ("00", "0x", "mismatch", 0, 0),
        ("0x", "0x", "unknown", 0, 0),
        ("00", "00", "no_transition", 1, 0),
    ]:
        compared = compare_traces({2: [left]}, {2: [right]}, {"o": 2}, 1)
        if compared["verdict"] != verdict or compared["sample_scope"] != {
            "output_samples": 1, "defined_samples": defined, "unresolved_samples": 1 - defined,
            "defined_differences": differences,
        }:
            raise ValueError(f"trace control did not report {verdict} and its sample counts: {compared}")
    try:
        compare_traces({2: []}, {2: []}, {}, 1)
    except ValueError as exc:
        if "at least one output" not in str(exc):
            raise
    else:
        raise ValueError("trace with no outputs reported agreement")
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
    parser.add_argument("--cycles", type=int, default=DEFAULT_CYCLES, help="number of sampled cycles after reset")
    parser.add_argument("--seed", type=int, default=0, help="seed for reproducible simulation stimulus")
    parser.add_argument("--self-test", action="store_true", help="run SAT, replay and verdict controls")
    args = parser.parse_args()
    if args.sat_timeout <= 0:
        parser.error("--sat-timeout must be positive")
    if args.cycles < 2:
        parser.error("--cycles must be at least two to check for output changes")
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
                print("Default-output review controls passed")
                return 0
            before, after = args.before.resolve(), args.after.resolve()
            if not all(path.is_relative_to(ROOT) and path.is_file() for path in (before, after)):
                raise ValueError("both artifacts must be files within the repository")
            report = review(before, after, work, args.sat_timeout, args.cycles, args.seed)
            print(json.dumps(report, indent=2))
            return 0 if report["passed"] else 1
    except (OSError, ValueError, KeyError, subprocess.TimeoutExpired) as exc:
        print(f"default output review: {exc}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
