#!/usr/bin/env python3
"""Measure word-level constants in flat default ANVIL modules with Yosys SAT."""

from __future__ import annotations

import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import random
import re
import subprocess
import tempfile

import default_output_review as review
from rtl_netlist_equiv import classify
from tool_process import run_replay_tool


SCRATCH = review.ROOT / ".cache/scratch/constant-gate-census"
SEEDS = (95, 131, 159)
SAMPLE_COUNT = 24
PROOF_SECONDS = 4
RESULT = re.compile(r"^ANVIL_RESULT (\w+)\s*$", re.M)
WORD = re.compile(r"^\s*\\(\w+)\s+\S+\s+\S+\s+([01xz]+)\s*$", re.M)
FLOP = re.compile(r"flop_\d+")
GATE_NAME = re.compile(r"([a-z][a-z_0-9]*)_\d+")
CONTROL = """module control(input wire clk, input wire [15:0] a, output wire [2:0] y);
  reg [15:0] flop_0;
  always @(posedge clk) flop_0 <= a;
  wire and_0 = a[0] & ~a[0];
  wire and_1 = (a == 16'h389f) & (flop_0 == 16'hc125);
  wire or_0 = a[0] | ~a[0];
  assign y = {and_0, and_1, or_0};
endmodule
"""


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def inventory(metrics: dict) -> dict[str, str]:
    counts = metrics["gates_by_kind"]
    require(sum(counts.values()) == metrics["num_gates"], "ANVIL gate counts disagree")
    return {
        f"{kind}_{index}": kind
        for kind, count in sorted(counts.items())
        for index in range(count)
    }


def boundary(module: dict, expected_flops: int) -> tuple[list[str], list[str]]:
    """Check that the sampled input and flop signals are distinct free words."""
    nets = module["netnames"]
    cells = module["cells"].values()
    flop_outputs = Counter(
        tuple(cell["connections"]["Q"]) for cell in cells if "dff" in cell["type"]
    )
    flops = sorted(name for name in nets if FLOP.fullmatch(name))
    require(
        len(flops) == expected_flops
        and flop_outputs == Counter(tuple(nets[name]["bits"]) for name in flops),
        "Elaborated flop-cell outputs differ from the ANVIL flop inventory",
    )
    inputs = sorted(name for name, port in module["ports"].items()
                    if port["direction"] == "input")
    free = [bit for name in inputs + flops for bit in nets[name]["bits"]]
    require(len(set(free)) == len(free) and all(isinstance(bit, int) for bit in free),
            "Free inputs and flop outputs must have distinct signal bits")
    driven = {
        bit for cell in cells if "dff" not in cell["type"]
        for port, connection in cell["connections"].items()
        if cell["port_directions"][port] == "output" for bit in connection
    }
    require(driven.isdisjoint(free), "A free signal has a combinational driver")
    signal_bits = {
        bit for net in nets.values() for bit in net["bits"] if isinstance(bit, int)
    }
    require(signal_bits <= driven.union(free), "The model has an unaccounted free signal")
    return inputs, flops


def sat_batch(work: Path, stage: str, queries: dict[str, str], seconds: int) -> dict[str, str]:
    if not queries:
        return {}
    commands = ["read_rtlil free-state.il"]
    for name, query in queries.items():
        commands.extend([f"log ANVIL_RESULT {name}", query])
    result = review.yosys(work, commands, seconds)
    (work / f"{stage}.ys").write_text("\n".join(commands) + "\n", encoding="utf-8")
    (work / f"{stage}.log").write_text(result.stdout + result.stderr, encoding="utf-8")
    require(result.returncode == 0, f"Yosys {stage} exited {result.returncode} in {work.name}")
    parts = RESULT.split(result.stdout)
    require(parts[1::2] == list(queries), f"Missing or duplicated Yosys {stage} query")
    return dict(zip(parts[1::2], parts[2::2]))


def sample(work: Path, top: str, targets: dict[str, str], free: list[str],
           widths: dict[str, int], defined: str, seed: int) -> dict[str, set[str]]:
    shows = " ".join(f"-show {name}" for name in targets)
    rng = random.Random(758047 + seed)
    queries = {}
    for trial in range(SAMPLE_COUNT):
        values = {name: rng.getrandbits(widths[name]) for name in free} if trial >= 2 else {
            name: 0 if trial == 0 else (1 << widths[name]) - 1 for name in free
        }
        constraints = " ".join(
            f"-set {name} {widths[name]}'b{value:0{widths[name]}b}"
            for name, value in values.items()
        )
        queries[f"sample_{trial}"] = f"sat -timeout 8 {defined} {constraints} {shows} {top}"

    samples = {name: set() for name in targets}
    for name, log in sat_batch(work, "sample", queries, 120).items():
        require("SAT solving finished - model found:" in log, f"Missing SAT model for {name}")
        values = dict(WORD.findall(log))
        require(values.keys() == targets.keys(), f"Missing sampled gate or output for {name}")
        for target, value in values.items():
            require(len(value) == widths[target], f"Wrong sampled width for {target}")
            if set(value) <= {"0", "1"}:
                samples[target].add(value)
    return samples


def measure(work: Path, source: str, top: str, gates: dict[str, str],
            expected_flops: int, seed: int) -> dict:
    require(re.fullmatch(review.IDENTIFIER, top) is not None, "Invalid flat module name")
    module = review.prepare(work, source, top)
    inputs, flops = boundary(module, expected_flops)
    outputs = {name: "output" for name, port in sorted(module["ports"].items())
               if port["direction"] == "output"}
    require(outputs and gates.keys().isdisjoint(outputs), "Invalid primary output inventory")
    targets = gates | outputs
    nets = module["netnames"]
    kinds = set(gates.values())
    emitted_gates = {
        name for name in nets
        if (match := GATE_NAME.fullmatch(name)) and match[1] in kinds
    }
    require(
        emitted_gates == gates.keys() and outputs.keys() <= nets.keys(),
        "ANVIL gate inventory disagrees with Yosys net names",
    )
    require(all(re.fullmatch(review.IDENTIFIER, name)
                for name in targets.keys() | set(inputs + flops)), "Unexpected signal name")
    widths = {name: len(signal["bits"]) for name, signal in nets.items()}
    defined = " ".join(["-set-def-inputs", *(f"-set-def {name}" for name in flops)])
    samples = sample(work, top, targets, inputs + flops, widths, defined, seed)
    candidates = {name: next(iter(values)) for name, values in samples.items() if len(values) == 1}
    boundary_shows = " ".join(f"-show {name}" for name in inputs + flops)
    queries = {
        name: (f"sat -timeout {PROOF_SECONDS} {defined} -prove {name} {len(value)}'b{value} "
               f"-show {name} {boundary_shows} {top}")
        for name, value in candidates.items()
    }
    proofs = sat_batch(work, "prove", queries, 600)

    rows = {}
    for name, kind in targets.items():
        row = {"kind": kind, "width": widths[name], "verdict": "undefined-samples"}
        if len(samples[name]) > 1:
            row.update(verdict="varies-sample", witnesses=sorted(samples[name])[:2])
        elif name in candidates:
            result = classify(proofs[name], 0)
            value = candidates[name]
            if result == "proved":
                row.update(verdict="constant", value=value)
            elif result == "counterexample":
                witness = dict(WORD.findall(proofs[name])).get(name, "")
                require(len(witness) == len(value) and witness != value,
                        f"Missing or unchanged counterexample for {name}")
                if set(witness) <= {"0", "1"}:
                    row.update(verdict="varies-proof", witnesses=[value, witness])
                else:
                    row.update(verdict="undefined-counterexample", candidate=value, witness=witness)
            else:
                require(result == "timeout", f"Unrecognized proof result for {name}")
                row.update(verdict="timeout", candidate=value)
        rows[name] = row
    return rows


def control(work: Path) -> None:
    rows = measure(work, CONTROL, "control", {"and_0": "and", "and_1": "and", "or_0": "or"}, 1, 0)
    require(rows["and_0"].get("value") == "0", "The zero control must be proved")
    require(rows["or_0"].get("value") == "1", "The nonzero control must be proved")
    require(rows["and_1"]["verdict"] == "varies-proof",
            "The rare variation control must yield a SAT counterexample")
    require(rows["y"]["verdict"] == "varies-proof", "The output control must yield a counterexample")


def census(work: Path, executable: Path, seed: int) -> dict:
    work.mkdir()
    flags = [str(executable), "--seed", str(seed)]
    artifact = run_replay_tool(flags, work, 30)
    introspect = run_replay_tool([*flags, "--introspect"], work, 30)
    for result in (artifact, introspect):
        require(result.returncode == 0, f"ANVIL exited {result.returncode} for seed {seed}")
    metrics = json.loads(introspect.stdout)["introspection"]["module_metrics"]
    require(all(metrics[field] == 0 for field in ("num_instances", "num_fsms", "num_memories")),
            f"Seed {seed} needs a flat module with ordinary flops")
    rows = measure(work, artifact.stdout, metrics["module"], inventory(metrics),
                   metrics["num_flops"], seed)
    by_kind: dict[str, Counter] = {}
    for row in rows.values():
        by_kind.setdefault(row["kind"], Counter())[row["verdict"]] += 1
    return {
        "seed": seed,
        "rtl_sha256": hashlib.sha256(artifact.stdout.encode()).hexdigest(),
        "counts": by_kind,
        "signals": rows,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--anvil", type=Path, default=review.ROOT / "target/release/anvil")
    parser.add_argument("--self-test", action="store_true", help="Run the Yosys controls only")
    args = parser.parse_args()
    SCRATCH.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="run-", dir=SCRATCH))
    try:
        version = run_replay_tool(["yosys", "-V"], work, 10)
        require(version.returncode == 0, "Could not read the Yosys version")
        control(work / "control")
        print(f"Constant and varying controls passed with {version.stdout.strip()}", flush=True)
        if args.self_test:
            return 0
        reports = []
        unresolved = 0
        for seed in SEEDS:
            report = census(work / f"seed-{seed}", args.anvil.resolve(), seed)
            reports.append(report)
            totals = Counter(row["verdict"] for row in report["signals"].values())
            unresolved += sum(totals[key] for key in ("undefined-samples", "undefined-counterexample", "timeout"))
            print(f"Seed {seed}: {dict(sorted(totals.items()))}", flush=True)
        report_path = work / "report.json"
        report_path.write_text(json.dumps({
            "yosys": version.stdout.strip(),
            "samples_per_design": SAMPLE_COUNT,
            "seconds_per_proof": PROOF_SECONDS,
            "designs": reports,
        }, indent=2) + "\n", encoding="utf-8")
        print(f"Report: {report_path.relative_to(review.ROOT)}", flush=True)
        return int(unresolved > 0)
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        print(f"Census failed in {work.relative_to(review.ROOT)}: {error}", flush=True)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
