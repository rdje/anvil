#!/usr/bin/env python3
"""Does Yosys preserve what a design computes? RTL against its own netlist, by bounded SAT.

`TRUST-HARDENING.8`. Every other check here asks whether a tool ACCEPTED a design, which cannot see a tool that accepts
it and changes what it computes. This builds both sides from the same source, the RTL through `proc` and the netlist
through the plan the harness runs, and asks Yosys's own SAT solver whether any output can differ within N clock cycles
of reset.

THE BOUND IS PART OF THE ANSWER. `proved` means no difference within N cycles of reset, with inputs free and both sides
starting from all-zero state. It does not mean equal for all time, or from any other starting state. `timeout` means no
answer, and is reported as that: on large modules it is common.

BOTH SIDES START FROM THE SAME STATE ON PURPOSE. A memory and its read register have no reset, so with free initial values each
side gets its own contents, and a read of a never-written word "differs" with no tool at fault. That is what the first run of
this tool reported, on every design holding a memory, and reading the model showed it.

ZERO IS NOT WHAT THE SYNTHESIS TOOL ASSUMED, so a difference from zero is only a question. To Yosys, as to the LRM, an unreset
memory starts unknown, and it may pick any value for an unknown. `all-live` seed 2 is the worked case: one memory's only write
stores 13'h06fd, so Yosys reads it as that constant, which folds the next memory's write enable to 0. From zero the RTL still
writes it, and the two differ. Replayed in Icarus from real unknowns, the RTL and the netlist agreed on all 348 defined output
bits of 400 over 4 cycles, and the other 52 were unknown in both. So every zero-start difference is asked again with unknown
state and defined inputs, where an output bit the RTL leaves unknown is free and a bit it defines must match. If that proves,
AND a mismatch planted in that same design is caught by the same question, the verdict is `refines_unknown`: legal, and counted
apart. Anything else stays a `counterexample`. A proof from zero is not asked again, so it does not cover a netlist that depends
on unknown state where the RTL does not.

BOTH SIDES SHARE A FRONT END, so a bug in how Yosys reads the source hits both and stays invisible, and a checker can have
bugs of its own. So a `counterexample` is a lead until it has been replayed in a simulator, and this tool says so.

A RUN MEASURES NOTHING IF IT CANNOT FAIL. Five small designs go through both questions first, on the real tool, and a wrong
answer is a floor. In each profile, designs also run with one top output inverted until one
reaches an answer. A planted mismatch reading `proved` is a floor at once, since every proof would then mean nothing. A `timeout`
on one is only no evidence, so the control moves on to the next module, and a run with no caught mismatch at all is a floor. Exit
status is read, and an error is its own outcome and never a proof. Rows are written as they arrive, so a floor loses nothing.

NOT A GATE: it builds and shells out. Exit `0` measured, `1` at least one counterexample, `2` a floor. Scratch goes under
`.cache/scratch/rtl-netlist-equiv/`, and each Yosys run gets its own TMPDIR.
"""

from __future__ import annotations

import argparse
import collections
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

import hunt_sweep  # noqa: E402
import yosys_warning_census as ywc  # noqa: E402

SCRATCH = ROOT / ".cache" / "scratch" / "rtl-netlist-equiv"
BINARY = ROOT / "target" / "release" / "anvil"
# A construct Yosys cannot parse says nothing here, and the census already reports it.
SKIP_PROFILES = {"sv2023-upopts"}


class Floor(Exception):
    """A condition under which the run's numbers would mean nothing."""


START_ZERO = "-set-init-zero"
START_UNKNOWN = "-set-init-undef -set-def-inputs -enable_undef"


def plan_steps(plan: str) -> list[str]:
    """The harness's script as passes, flattened, with its reporting passes removed."""
    # A `;` inside a quoted argument is part of that argument: abc's script has them.
    steps = [s.strip() for s in re.split(r';(?=(?:[^"]*"[^"]*")*[^"]*$)', plan)]
    steps = [s for s in steps if s and not s.startswith(("stat", "check"))]
    return ["synth -flatten -noabc" if s == "synth -noabc" else s for s in steps]


def equiv_script(gold: pathlib.Path, gate: pathlib.Path, plan: str, cycles: int, resets: list[str], sat_timeout: int,
                 start: str = START_ZERO) -> str:
    """The Yosys script. `plan` is the harness's script with its reporting passes removed."""
    steps = plan_steps(plan)
    held = " ".join(f"-set-at 1 in_{r} 0" for r in resets)
    return "\n".join([
        f'read_verilog -sv "{gold}"',
        "hierarchy -auto-top",
        "proc",
        "flatten",
        "memory -nomap",
        "memory_map",
        "rename -top gold",
        "design -stash g",
        f'read_verilog -sv "{gate}"',
        "hierarchy -auto-top",
        *steps,
        "rename -top gate",
        "design -stash h",
        "design -copy-from g -as gold gold",
        "design -copy-from h -as gate gate",
        "async2sync",
        f"miter -equiv {'-ignore_gold_x ' if start == START_UNKNOWN else ''}-flatten -make_assert -make_outputs gold gate miter",
        "hierarchy -top miter",
        f"sat -verify -prove-asserts {start} -timeout {sat_timeout} -seq {cycles} {held} miter",
        "",
    ])


def classify(output: str, status: int) -> str:
    """Name the outcome from what Yosys printed, and never call an error a proof."""
    if "no model found: SUCCESS" in output:
        return "proved"
    if "model found: FAIL" in output:
        return "counterexample"
    if "TIMEOUT!" in output:
        return "timeout"
    return "error"


def resets_in(source: str) -> list[str]:
    """Reset ports to hold for the first cycle. A module with no reset has none to hold."""
    return sorted(set(re.findall(r"\binput\s+(?:logic\s+)?(rst_n\w*)\b", source)))


def top_span(source: str) -> tuple[int, int] | None:
    """Where the top module's text is: the one module nothing instantiates. None if that is not exactly one."""
    modules = {m.group(1): m for m in re.finditer(r"^module\s+(\w+)", source, re.M)}
    tops = [name for name in modules if not re.search(rf"^\s*{name}\s+(?:#\s*\(|\w+\s*\()", source, re.M)]
    if len(tops) != 1:
        return None
    start = modules[tops[0]].start()
    end = source.find("endmodule", start)
    return (start, end) if end != -1 else None


def top_outputs(source: str) -> list[str]:
    """The top module's output ports, in order."""
    span = top_span(source)
    if span is None:
        return []
    text = source[span[0]:span[1]]
    return re.findall(r"\boutput\s+(?:logic\s+)?(?:\[[^\]]*\]\s*)?(\w+)", text[:text.index(");")])


def invert_top_output(source: str, name: str) -> str | None:
    """The same design with the top's output `name` inverted, or None if it has no plain drive."""
    span = top_span(source)
    if span is None:
        return None
    match = re.search(rf"^(\s*assign\s+{re.escape(name)}\s*=\s*)([^;]+);", source[span[0]:span[1]], re.M)
    if not match:
        return None
    a, b = span[0] + match.start(), span[0] + match.end()
    return source[:a] + f"{match.group(1)}~({match.group(2)});" + source[b:]


def plant_mismatch(source: str) -> str | None:
    """The same design with its first plainly driven top output inverted, or None if it has none."""
    for name in top_outputs(source):
        broken = invert_top_output(source, name)
        if broken is not None:
            return broken
    return None


def settle_counterexample(joined: pathlib.Path, source: str, plan: str, cycles: int, resets: list[str], limit: int,
                          work: pathlib.Path) -> dict:
    """Ask a zero-start difference again from unknown state. `refines_unknown` needs that proof and a caught plant."""
    asked = run_case(joined, joined, plan, cycles, resets, limit, work / "unknown", start=START_UNKNOWN)
    settled = {"unknown_start": asked["verdict"], "unknown_seconds": asked["seconds"], "plant": "not run"}
    if asked["verdict"] != "proved":
        return {**settled, "verdict": "counterexample"}
    # An output the RTL leaves unknown cannot catch a plant, so one such output says nothing: try the next.
    for name in top_outputs(source)[:4]:
        broken_text = invert_top_output(source, name)
        if broken_text is None:
            continue
        broken = work / "planted.sv"
        broken.write_text(broken_text)
        planted = run_case(joined, broken, plan, cycles, resets, limit, work / "plant", start=START_UNKNOWN)
        settled["plant"] = planted["verdict"]
        if planted["verdict"] == "counterexample":
            return {**settled, "plant_output": name, "verdict": "refines_unknown"}
    return {**settled, "verdict": "counterexample"}


INSTRUMENT_CASES = [
    # name, gold body, gate body, answer from zero, answer from unknown
    ("same design", "assign o = a;", "assign o = a;", "proved", "proved"),
    ("a real difference", "assign o = a;", "assign o = ~a;", "counterexample", "counterexample"),
    ("the netlist picks a value for a never-written memory word",
     "logic [7:0] m [0:3]; logic [7:0] r; always_ff @(posedge clk) r <= m[a[1:0]]; assign o = r;",
     "assign o = 8'h5a;", "counterexample", "proved"),
    ("the netlist is unknown where the RTL is defined", "assign o = a;", "assign o = 8'hxx;", "counterexample", "counterexample"),
    ("a difference after an unreset register fills",
     "logic [7:0] q; always_ff @(posedge clk) q <= a; assign o = q;",
     "logic [7:0] q; always_ff @(posedge clk) q <= ~a; assign o = q;", "counterexample", "counterexample"),
]


def instrument_checks(plan: str, work: pathlib.Path) -> list[dict]:
    """Both questions, on the real tool, against answers known in advance. A wrong answer means the bench is wrong."""
    template = "module t(input logic clk, input logic rst_n, input logic [7:0] a, output logic [7:0] o);\n{}\nendmodule\n"
    rows = []
    for index, (name, gold_body, gate_body, zero, unknown) in enumerate(INSTRUMENT_CASES):
        case = work / f"instrument-{index}"
        case.mkdir(parents=True, exist_ok=True)
        gold, gate = case / "gold.sv", case / "gate.sv"
        gold.write_text(template.format(gold_body))
        gate.write_text(template.format(gate_body))
        got_zero = run_case(gold, gate, plan, 4, ["rst_n"], 30, case / "zero")["verdict"]
        got_unknown = run_case(gold, gate, plan, 4, ["rst_n"], 30, case / "unknown", start=START_UNKNOWN)["verdict"]
        rows.append({"name": name, "zero": got_zero, "unknown": got_unknown, "ok": (got_zero, got_unknown) == (zero, unknown)})
    return rows


def run_case(gold: pathlib.Path, gate: pathlib.Path, plan: str, cycles: int, resets: list[str], limit: int, work: pathlib.Path,
             start: str = START_ZERO) -> dict:
    work.mkdir(parents=True, exist_ok=True)
    script = work / "equiv.ys"
    script.write_text(equiv_script(gold, gate, plan, cycles, resets, limit, start))
    tmp = work / "tmp"
    tmp.mkdir(exist_ok=True)
    started = time.time()
    try:
        p = subprocess.run(["yosys", "-s", str(script)], capture_output=True, text=True, errors="replace",
                           timeout=limit + 30, env={**os.environ, "TMPDIR": str(tmp)}, stdin=subprocess.DEVNULL)
        output = p.stdout + "\n" + p.stderr
        verdict = classify(output, p.returncode)
    except subprocess.TimeoutExpired:
        output, verdict = "", "timeout"
    shutil.rmtree(tmp, ignore_errors=True)
    (work / "yosys.log").write_text(output[-20000:])
    first_error = next((line.strip()[:160] for line in output.splitlines() if "ERROR" in line), "")
    return {"verdict": verdict, "seconds": round(time.time() - started, 2), "error": first_error}


def self_test() -> int:
    failures = 0

    def check(label: str, ok: bool) -> None:
        nonlocal failures
        print(f"{'PASS' if ok else 'FAIL'}  {label}")
        failures += 0 if ok else 1

    check("S1 a proof reads proved", classify("SAT proof finished - no model found: SUCCESS!", 0) == "proved")
    check("S2 a model reads as a counterexample", classify("SAT proof finished - model found: FAIL!", 0) == "counterexample")
    check("S3 a solver timeout is no answer", classify("Interrupted SAT solver: TIMEOUT!", 0) == "timeout")
    check("S4 an error is never a proof", classify("ERROR: something", 1) == "error")
    check("S5 silence is never a proof", classify("nothing relevant", 0) == "error")
    check("S6 the command echo does not read as a timeout", classify("sat -timeout 20 -seq 4", 1) == "error")
    check("S7 resets are found, and none is fine",
          resets_in("input logic rst_n, input logic rst_n_b,") == ["rst_n", "rst_n_b"] and resets_in("input logic a") == [])
    inverted = plant_mismatch("module t(input logic a, input logic b, output logic o_0);\n    assign o_0 = a & b;\nendmodule\n")
    check("S8 a plant inverts one top output", inverted is not None and "~(a & b)" in inverted)
    check("S9 no plain output drive is reported, not guessed", plant_mismatch("module t(input logic a, output logic o);\nassign w = a;\nendmodule\n") is None)
    script = equiv_script(pathlib.Path("g.sv"), pathlib.Path("h.sv"), 'synth -noabc; abc -script "+strash;map"; opt -fast; stat; check', 4, ["rst_n"], 30)
    check("S10 the script keeps the plan, flattens, and drops the reports",
          'abc -script "+strash;map"' in script and "synth -flatten -noabc" in script and "\nstat" not in script and "check\n" not in script)
    check("S12 both sides start from one state, so unreset memory is not a false difference", "-set-init-zero" in script)
    check("S11 the plan comes from the harness source", "with-abc" in ywc.plans_from_source(ywc.DOWNSTREAM.read_text(encoding="utf-8")))
    unknown = equiv_script(pathlib.Path("g.sv"), pathlib.Path("h.sv"), "synth -noabc", 4, ["rst_n"], 30, START_UNKNOWN)
    check("S13 the second question starts unknown, with defined inputs, and models unknowns",
          all(flag in unknown for flag in ("-set-init-undef", "-set-def-inputs", "-enable_undef", "-ignore_gold_x")) and "-set-init-zero" not in unknown)
    two = "module c(input logic a, output logic y);\nassign y = a;\nendmodule\n\nmodule t(input logic a, output logic [1:0] x, output logic z);\nc u_0 (.a(a), .y());\nassign x = {a, a};\nassign z = a;\nendmodule\n"
    check("S14 the top is the module nothing instantiates, and its outputs are read with their widths", top_outputs(two) == ["x", "z"])
    planted = invert_top_output(two, "z")
    check("S15 a plant goes on the top's output and nowhere else", planted is not None and "assign z = ~(a);" in planted and "assign y = a;" in planted)
    check("S16 a port of a child is not a plant site", invert_top_output(two, "y") is None)
    reordered = two[two.index("module t"):] + two[:two.index("module t")]
    check("S19 the top is found wherever it sits in the file", top_outputs(reordered) == ["x", "z"])
    check("S20 two uninstantiated modules name no top, so no plant is guessed",
          top_outputs("module a(output logic x);\nendmodule\nmodule b(output logic y);\nendmodule\n") == [])
    check("S17 the small designs ask both questions and expect them to differ on one",
          any(c[3] != c[4] for c in INSTRUMENT_CASES) and len(INSTRUMENT_CASES) == 5)
    if shutil.which("yosys"):
        plan = ywc.plans_from_source(ywc.DOWNSTREAM.read_text(encoding="utf-8"))["without-abc"]
        work = SCRATCH.parent / "rtl-netlist-equiv-selftest"
        shutil.rmtree(work, ignore_errors=True)
        rows = instrument_checks(plan, work)
        for row in rows:
            check(f"S18 on the real tool: {row['name']} (zero {row['zero']}, unknown {row['unknown']})", row["ok"])
        total = 19 + len(rows)
    else:
        print("SKIP  S18 yosys is not installed, so the small designs did not run")
        total = 19
    print(f"rtl-netlist-equiv self-test: {total - failures} of {total} rows passed")
    return 1 if failures else 0


def census(seeds: int, cycles: int, limit: int, profiles: list[str]) -> tuple[list[dict], dict]:
    if shutil.which("yosys") is None:
        raise Floor("yosys is not installed")
    subprocess.run(["cargo", "build", "--release", "--bin", "anvil", "--quiet"], cwd=ROOT, check=True, timeout=1800)
    plans = ywc.plans_from_source(ywc.DOWNSTREAM.read_text(encoding="utf-8"))
    configs = hunt_sweep.derive_all(BINARY, profiles)
    shutil.rmtree(SCRATCH, ignore_errors=True)
    SCRATCH.mkdir(parents=True)
    wrong = [r for r in instrument_checks(plans["without-abc"], SCRATCH / "instruments") if not r["ok"]]
    if wrong:
        raise Floor(f"a small design with a known answer got the wrong one, so the bench is wrong: {wrong}")
    rows: list[dict] = []
    controls = []
    progress = (SCRATCH / "rows.jsonl").open("a", encoding="utf-8")
    for profile in profiles:
        config = SCRATCH / f"{profile}.json"
        config.parent.mkdir(parents=True, exist_ok=True)
        config.write_text(json.dumps(configs[profile]))
        controlled = False
        for seed in range(seeds):
            out = SCRATCH / profile / str(seed)
            out.mkdir(parents=True)
            subprocess.run([str(BINARY), "--seed", str(seed), "--config", str(config), "--out", str(out)],
                           cwd=ROOT, check=True, capture_output=True, timeout=600)
            designs = sorted(out.glob("*.sv"))
            if not designs:
                raise Floor(f"{profile} seed {seed} wrote nothing")
            source = "\n".join(d.read_text(encoding="utf-8") for d in designs)
            joined = out / "joined.sv"
            joined.write_text(source)
            resets = resets_in(source)
            for mode, plan in plans.items():
                result = run_case(joined, joined, plan, cycles, resets, limit, out / mode)
                if result["verdict"] == "counterexample":
                    result = {**result, **settle_counterexample(joined, source, plan, cycles, resets, limit, out / mode)}
                rows.append({"profile": profile, "seed": seed, "plan": mode, "bytes": len(source), **result})
                progress.write(json.dumps(rows[-1]) + "\n")
                progress.flush()
                print(f"{profile}/{seed} {mode}: {result['verdict']} {result['seconds']}s", flush=True)
            if not controlled:
                broken_text = plant_mismatch(source)
                if broken_text:
                    broken = out / "broken.sv"
                    broken.write_text(broken_text)
                    plan = plans["without-abc"]
                    result = run_case(joined, broken, plan, cycles, resets, limit, out / "control")
                    controls.append({"profile": profile, "seed": seed, **result})
                    progress.write(json.dumps({"control": True, **controls[-1]}) + "\n")
                    progress.flush()
                    if result["verdict"] == "proved":
                        raise Floor(f"a planted mismatch read as proved, so no proof here means anything: {controls[-1]}")
                    if result["verdict"] == "counterexample":
                        again = run_case(joined, broken, plan, cycles, resets, limit, out / "control-unknown", start=START_UNKNOWN)
                        # A `proved` here is not a floor: the output may be one the RTL leaves unknown, which the
                        # question ignores on purpose. The small designs and each dismissal's own plant hold that floor.
                        controls[-1]["unknown_start"] = again["verdict"]
                        progress.write(json.dumps({"control": True, **controls[-1]}) + "\n")
                        progress.flush()
                    controlled = result["verdict"] == "counterexample"
            if not any(r["verdict"] == "counterexample" and r["profile"] == profile and r["seed"] == seed for r in rows):
                shutil.rmtree(out, ignore_errors=True)
    if not rows:
        raise Floor("no case ran")
    if not any(c["verdict"] == "counterexample" for c in controls):
        raise Floor(f"no planted mismatch was caught, so a proof here means nothing: {controls or 'no control ran'}")
    return rows, {"controls": controls}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("--seeds", type=int, default=5)
    parser.add_argument("--cycles", type=int, default=4)
    parser.add_argument("--limit", type=int, default=30, help="seconds for the solver, per case")
    parser.add_argument("--profiles", help="comma-separated subset of hunt_sweep's profiles")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    profiles = args.profiles.split(",") if args.profiles else [p for p in hunt_sweep.PROFILES if p not in SKIP_PROFILES]
    try:
        rows, extra = census(args.seeds, args.cycles, args.limit, profiles)
    except Floor as exc:
        print(f"rtl-netlist-equiv: FLOOR: {exc}", file=sys.stderr)
        return 2
    tally = collections.Counter(r["verdict"] for r in rows)
    by_profile = collections.defaultdict(collections.Counter)
    for r in rows:
        by_profile[r["profile"]][r["verdict"]] += 1
    summary = {"cases": len(rows), "cycles": args.cycles, "limit_s": args.limit, "tally": dict(tally),
               "refines_unknown": [r for r in rows if r["verdict"] == "refines_unknown"],
               "by_profile": {k: dict(v) for k, v in sorted(by_profile.items())}, "controls": extra["controls"],
               "counterexamples": [r for r in rows if r["verdict"] == "counterexample"],
               "errors": [r for r in rows if r["verdict"] == "error"][:20]}
    (SCRATCH / "summary.json").write_text(json.dumps({"summary": summary, "rows": rows}, indent=1))
    print(json.dumps(summary, indent=1) if args.json else f"rtl-netlist-equiv: {dict(tally)} over {len(rows)} cases, within {args.cycles} cycles")
    return 1 if tally.get("counterexample") else 0


if __name__ == "__main__":
    sys.exit(main())
