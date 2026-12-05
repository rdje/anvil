#!/usr/bin/env python3
"""Does Yosys preserve what a design computes? RTL against its own netlist, by bounded SAT.

`TRUST-HARDENING.8`. Every other check here asks whether a tool ACCEPTED a design, which cannot see a tool that accepts
it and changes what it computes. This builds both sides from the same source, the RTL through `proc` and the netlist
through the plan the harness runs, and asks Yosys's own SAT solver whether any output can differ within N clock cycles
of reset.

THE BOUND IS PART OF THE ANSWER. `proved` means no difference within N cycles of reset, with inputs free and both sides
starting from all-zero state. It does not mean equal for all time, or from any other starting state. `timeout` means no
answer at N, and is reported as that: on large modules it is common. The same question is then asked at half of N, and half again, on
the miter already built, and `proved_cycles` says how far a proof reached. So a `timeout` with `proved_cycles` 2 is no answer at 4 cycles and
a proof at 2.

THE LIMIT COUNTS THE SOLVER ALONE. Building both sides and encoding them is not solving, and on these designs it is the larger part:
`arithmetic-heavy` seed 0 took 120 s to reach a solver limited to 5, 22.9 million variables. A limit that counted it stopped 5 of 8 such
designs before their solver had started or just as it did, and read that as the solver having no answer. A build has `BUILD_LIMIT` of its own.

After the module fallback leaves a timeout, the RTL and netlist run on fixed-seed inputs. `simulated_agree` records
agreement on the defined RTL bits over those samples. A sampled difference needs simulator confirmation, and an
unresolved sample leaves the original timeout in place. The `simulation` field carries the outcome and cost.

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
bugs of its own. So a `counterexample` is a lead until it has been replayed in a simulator, and this tool replays each one: the
model's inputs drive the RTL and the netlist in Icarus, from real unknowns. A difference there on a bit the RTL defines is only
a candidate, because an RTL simulator is optimistic about unknowns: `case (x)` takes the `default` arm and reads as defined, where
the netlist's mux correctly keeps `x`. `all-live` seed 3 is the worked case. And Yosys may pick any value for an unknown, so one run
from all zeros can differ with nothing wrong either. So a candidate runs again in Verilator, which holds no unknowns, from 18 start
states, with every unknown value in the code following the start state too. `confirmed` needs a bit the RTL reads the same from every
start, at the value Icarus read, that the netlist gets wrong from every start with one value, which is what a deterministic miscompile
does. A netlist `x` has no value to hold, so it needs nothing the RTL shows to have moved with the start state up to that step. A value
that moves was decided by an unknown, and `all-live` seed 4 shows why 18 and not fewer: from 4 starts the RTL held a bit steady that
over 42 it reads as 1 on 11, and this tool called that `confirmed` until it was measured. Anything else stays a `lead`, with the
reason. Steady over 18 samples is still a sample, so a bit that moves on a rarer start could read `confirmed` here. A replay also says how many steps it followed the model through, since the
two can part: `async2sync` clocks a register during reset where a simulator holds it, and an unreset register is
0 in one and `x` in the other. That creates no false difference, because both simulated sides share it, but past that step the
model's values say nothing about the replay's.

A RUN MEASURES NOTHING IF IT CANNOT FAIL. Six small designs go through both questions and a replay first, on the real tool, and a
wrong answer is a floor. Two more go through the replay alone: one where an unknown decides the simulated answer, and the shape Yosys
0.68 miscompiles, which has to read `confirmed` while the host carries that bug and agree once it does not. In each profile, designs also run with one top output inverted until one
reaches an answer. A planted mismatch reading `proved` is a floor at once, since every proof would then mean nothing. A `timeout`
on one is only no evidence, so the control moves on to the next module, and a run with no caught mismatch at all is a floor, as is
one where no planted mismatch is confirmed in a simulator. Exit
status is read, and an error is its own outcome and never a proof. Rows are written as they arrive, so a floor loses nothing.

NOT A GATE: it builds and shells out. Exit `0` measured, `1` at least one counterexample, `2` a floor. Scratch goes under
`.cache/scratch/rtl-netlist-equiv/`, and each Yosys run gets its own TMPDIR.

`tool_matrix --netlist-equiv` RUNS THIS FILE, so there is one implementation of these verdicts. `--instruments` holds the floor once
per run, and `--design` answers for one unit and prints JSON. Both write only under `--work`.
"""

from __future__ import annotations

import argparse
import collections
import contextlib
import io
import json
import os
import pathlib
import random
import re
import shutil
import subprocess
import sys
import tempfile
import time
from collections.abc import Callable
from dataclasses import dataclass
from typing import TextIO

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

import hunt_sweep  # noqa: E402
import rtl_netlist_modules as hierarchy  # noqa: E402
import yosys_warning_census as ywc  # noqa: E402
from tool_process import run_replay_tool  # noqa: E402

SCRATCH = ROOT / ".cache" / "scratch" / "rtl-netlist-equiv"
BINARY = ROOT / "target" / "release" / "anvil"
# A construct Yosys cannot parse says nothing here, and the census already reports it.
SKIP_PROFILES = {"sv2023-upopts"}


class Floor(Exception):
    """A condition under which the run's numbers would mean nothing."""


START_ZERO = "-set-init-zero"
START_UNKNOWN = "-set-init-undef -set-def-inputs -enable_undef"
# Seconds a question may spend before its solver starts. The solver's own limit is on top of this, and is what `--limit` sets.
BUILD_LIMIT = 900
SIMULATION_STEPS = 64
SIMULATION_SEED = 0
SIMULATION_LIMIT = 180
LOCALIZATION_LIMIT = 180
CHECKPOINT_BATCH = 12
SYNTHESIS_COMPLETE = "ANVIL_SYNTHESIS_COMPLETE"


def plan_steps(plan: str, *, flatten: bool = True) -> list[str]:
    """The harness's script as passes, with its reporting passes removed."""
    # A `;` inside a quoted argument is part of that argument: abc's script has them.
    steps = [s.strip() for s in re.split(r';(?=(?:[^"]*"[^"]*")*[^"]*$)', plan)]
    steps = [s for s in steps if s and not s.startswith(("stat", "check"))]
    return ["synth -flatten -noabc" if flatten and s == "synth -noabc" else s for s in steps]


def stage_boundaries(log: str) -> list[tuple[str, str]]:
    """The pass completed at each Yosys dump point, starting after proc finishes."""
    headers = re.findall(r"^((?:\d+\.)+) (.+)$", log, re.MULTILINE)
    if not headers or headers[-1][1] != SYNTHESIS_COMPLETE:
        raise ValueError("Yosys did not report the end of the synthesis plan")
    names = {}
    for header, title in headers:
        match = re.match(r"Executing (\w+) pass\b", title)
        if match:
            names[header] = match[1].lower()
    # Internal mapping headers can refer to a temporary design. Replay only
    # the boundaries of those passes, where the design again contains the DUT.
    opaque = [header for header, name in names.items() if name in {"abc", "techmap"}]
    headers = [(header, title) for header, title in headers
               if not any(header != parent and header.startswith(parent) for parent in opaque)]
    proc = next((header for header, _ in headers if names.get(header) == "proc"), None)
    if proc is None:
        raise ValueError("the synthesis plan did not report a proc pass")

    after_proc = next(index for index, (header, _) in enumerate(headers)
                      if index and headers[index - 1][0].startswith(proc) and not header.startswith(proc))
    boundaries = [(headers[after_proc][0].rstrip("."), "proc")]
    for (before, _), (after, _) in zip(headers[after_proc:], headers[after_proc + 1:]):
        # An informational header belongs to the nearest enclosing pass.
        pass_header = before
        while pass_header and pass_header not in names:
            pass_header = pass_header.rstrip(".").rpartition(".")[0]
            if pass_header:
                pass_header += "."
        boundaries.append((after.rstrip("."), names.get(pass_header, "unattributed")))
    return boundaries


def reset_assertion_level(name: str) -> str | None:
    """The active level of a reset named according to the ANVIL RTL interface."""
    if name == "rst_n" or name.startswith("rst_n_"):
        return "0"
    if name == "rst" or name.startswith("rst_"):
        return "1"
    return None


def sat_command(cycles: int, resets: list[str], sat_timeout: int, start: str, model: pathlib.Path | None) -> str:
    """The question itself, on a design holding the miter."""
    premises = []
    for reset in resets:
        level = reset_assertion_level(reset)
        if level is None:
            raise ValueError(f"unknown reset port convention: {reset}")
        premises.append(f"-set-at 1 in_{reset} {level}")
    held = " ".join(premises)
    dump = f' -show-inputs -show-outputs -dump_vcd "{model}"' if model else ""
    return f"sat -verify -prove-asserts {start} -timeout {sat_timeout} -seq {cycles} {held}{dump} miter"


def equiv_script(gold: pathlib.Path, gate: pathlib.Path, plan: str, cycles: int, resets: list[str], sat_timeout: int,
                 start: str = START_ZERO, model: pathlib.Path | None = None, miter: pathlib.Path | None = None) -> str:
    """The Yosys script. `plan` is the harness's script with its reporting passes removed. `miter` keeps what was built, to ask again."""
    steps = plan_steps(plan)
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
        *([f'write_rtlil "{miter}"'] if miter else []),
        sat_command(cycles, resets, sat_timeout, start, model),
        "",
    ])


def question_script(miter: pathlib.Path, cycles: int, resets: list[str], sat_timeout: int, start: str, model: pathlib.Path | None) -> str:
    """The same question on a miter already built, so a smaller bound does not pay for the build again."""
    return "\n".join([f'read_rtlil "{miter}"', "hierarchy -top miter", sat_command(cycles, resets, sat_timeout, start, model), ""])


def classify(output: str, status: int) -> str:
    """Name the outcome from what Yosys printed, and never call an error a proof."""
    if status == 0 and "no model found: SUCCESS" in output:
        return "proved"
    if "model found: FAIL" in output:
        return "counterexample"
    if "TIMEOUT!" in output:
        return "timeout"
    return "error"


def resets_in(source: str) -> list[str]:
    """The top interface's one-bit reset ports to assert in the first step."""
    span = top_span(source)
    if span is not None:
        source = source[span[0]:span[1]].partition(");")[0]
    ports = re.findall(r"\binput\s+(?:(?:logic|wire)\s+)?(\w+)\b(?=\s*(?:[,;)]|$))", source)
    return sorted({name for name in ports if reset_assertion_level(name) is not None})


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
    header, delimiter, _ = source[span[0]:span[1]].partition(");")
    if not delimiter:
        return []
    declaration = (r"\boutput\s+(?:\w+(?:::\w+)*(?:\s+(?:signed|unsigned))?\s+)?"
                   r"(?:\[[^\]]+\]\s*)*(\w+)\s*(?=,|$)")
    return re.findall(declaration, header)


def invert_top_output(source: str, name: str) -> str | None:
    """Invert a continuous drive to the top's output or one of its packed members."""
    span = top_span(source)
    if span is None:
        return None
    member = r"(?:\s*(?:\.\s*\w+|\[\s*\d+\s*\]))?"
    match = re.search(rf"^(\s*assign\s+{re.escape(name)}{member}\s*=\s*)([^;]+);", source[span[0]:span[1]], re.M)
    if not match:
        return None
    a, b = span[0] + match.start(), span[0] + match.end()
    return source[:a] + f"{match.group(1)}~({match.group(2)});" + source[b:]


def plant_mismatch(source: str) -> str | None:
    """Invert one continuous top output drive, including a packed member's drive."""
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
        return {**settled, "verdict": "counterexample", "replay": replay(joined, joined, source, plan, [work / "unknown", *models_under(work)], work / "replay")}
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
    return {**settled, "verdict": "counterexample", "replay": replay(joined, joined, source, plan, models_under(work), work / "replay")}


def read_model(path: pathlib.Path) -> dict[str, dict[int, str]]:
    """Each signal's bits at each step of the VCD `sat -dump_vcd` writes, most significant first.

    `#k` opens step k. With registers, `#0` opens the state it started from, and that section's `$end` opens step 1, and with none
    there is no such section and `#1` opens it. A signal Yosys split reads back as one, and a bit with no value reads `x`.
    """
    ids: dict[str, tuple[str, int, int]] = {}
    widths: dict[str, int] = {}
    values: dict[str, dict[int, list[str]]] = {}
    step = None
    for line in path.read_text(encoding="utf-8", errors="replace").splitlines():
        line = line.strip()
        if line.startswith("$var"):
            parts = line.split()
            name = parts[4].lstrip("\\")
            high = low = None
            if len(parts) > 6 and parts[5].startswith("["):
                ends = parts[5].strip("[]").split("_")
                high, low = int(ends[0]), int(ends[-1])
            width = int(parts[2])
            low = 0 if low is None else low
            high = low + width - 1 if high is None else high
            ids[parts[3]] = (name, high, low)
            widths[name] = max(widths.get(name, 0), high + 1)
        elif line.startswith("#"):
            step = int(line[1:])
        elif line == "$end" and step == 0:
            step = 1
        elif step and line[:1] in ("b", "0", "1", "x", "z"):
            bits, code = line[1:].split() if line[0] == "b" else (line[0], line[1:])
            if code not in ids:
                continue
            name, high, low = ids[code]
            row = values.setdefault(name, {}).setdefault(step, ["x"] * widths[name])
            width = high - low + 1
            for index, bit in enumerate(bits.rjust(width, bits[0] if bits[0] in "xz" else "0")):
                row[widths[name] - 1 - (high - index)] = bit
    return {name: {s: "".join(bits) for s, bits in steps.items()} for name, steps in values.items()}


def replay_bench(top: str, model: dict[str, dict[int, str]], clocks: dict[str, int],
                 high: frozenset[str] = frozenset()) -> tuple[str, list[str], int]:
    """A testbench that plays the model's inputs and prints every output once per step, just before the clock.

    It prints where the model reads its values: state and inputs of a step are settled and the edge has not happened. The
    clocks then move together to their active levels, because `sat -seq` gives every register one transition per step. Data
    and reset start unknown and are driven after time 0 so an asynchronous reset can take effect at its assertion edge. In a
    two-state simulator, the `high` inputs start at 1 so an active-low reset can fall. Active-high resets can rise from the zero start.
    """
    inputs = sorted(name[3:] for name in model if name.startswith("in_"))
    pulses = [(name, clocks[name]) for name in inputs if name in clocks]
    outputs = sorted(name[5:] for name in model if name.startswith("gold_"))
    if not outputs:
        raise ValueError("the model names no output")
    steps = max(max(model[f"gold_{o}"]) for o in outputs)
    width = {name: len(next(iter(model[f"in_{name}"].values()))) for name in inputs}
    out_width = {name: len(next(iter(model[f"gold_{name}"].values()))) for name in outputs}
    lines = ["`timescale 1ns/1ps", "module replay_tb;"]
    for name in inputs:
        start = ""
        if name in clocks:
            start = f" = {1 - clocks[name]}"
        elif name in high:
            start = f" = {width[name]}'b{'1' * width[name]}"
        lines.append(f"    reg [{width[name] - 1}:0] {name}{start};")
    for name in outputs:
        lines.append(f"    wire [{out_width[name] - 1}:0] {name};")
    ports = ", ".join(f".{name}({name})" for name in inputs + outputs)
    lines += [f"    {top} dut({ports});", "    initial begin", "        #1;"]
    driven = [name for name in inputs if name not in clocks]
    for step in range(1, steps + 1):
        for name in driven:
            bits = model[f"in_{name}"].get(step, "0" * width[name]).replace("x", "0").replace("z", "0")
            lines.append(f"        {name} = {width[name]}'b{bits};")
        shown = " ".join("%b" for _ in outputs)
        lines.append("        #1;")
        lines.append(f'        $display("STEP {step} {shown}", {", ".join(outputs)});')
        lines.extend(f"        {name} = {active};" for name, active in pulses)
        lines.append("        #1;")
        lines.extend(f"        {name} = {1 - active};" for name, active in pulses)
        lines.append("        #1;")
    lines += ["        $finish;", "    end", "endmodule", ""]
    return "\n".join(lines), outputs, steps


def compare_replay(steps: int, outputs: list[str], model: dict[str, dict[int, str]], rtl: dict[int, list[str]],
                   netlist: dict[int, list[str]]) -> dict:
    """The verdict, bit by bit. A difference counts only on a bit the RTL defines, since an unknown one may become anything."""
    defined = compared = differences = 0
    first = None
    model_differs = None
    follows = steps
    for step in range(1, steps + 1):
        for index, name in enumerate(outputs):
            sim_gold, sim_gate = rtl[step][index], netlist[step][index]
            gold = model.get(f"gold_{name}", {}).get(step, "x" * len(sim_gold))
            gate = model.get(f"gate_{name}", {}).get(step, "x" * len(sim_gold))
            for bit, (r, n, g, h) in enumerate(zip(sim_gold, sim_gate, gold, gate)):
                position = len(sim_gold) - 1 - bit
                compared += 1
                if (r in "01" and g in "01" and r != g) or (n in "01" and h in "01" and n != h):
                    follows = min(follows, step - 1)
                if g in "01" and h in "01" and g != h and model_differs is None:
                    model_differs = {"step": step, "output": name, "bit": position, "gold": g, "gate": h, "rtl": r, "netlist": n}
                if r not in "01":
                    continue
                defined += 1
                if n != r:
                    differences += 1
                    if first is None:
                        first = {"step": step, "output": name, "bit": position, "rtl": r, "netlist": n}
    result = {"compared_bits": compared, "defined_bits": defined, "differences": differences, "first_difference": first,
              "steps": steps, "follows_model_through": follows, "model_difference": model_differs}
    if first is not None:
        where = f"{first['output']}[{first['bit']}] at step {first['step']}"
        return {**result, "verdict": "confirmed", "reason": f"{where}: the RTL reads {first['rtl']} and the netlist {first['netlist']}"}
    if defined == 0:
        return {**result, "verdict": "lead", "reason": "the RTL defines no output bit in simulation"}
    if model_differs is not None and model_differs["rtl"] not in "01":
        where = f"{model_differs['output']}[{model_differs['bit']}] at step {model_differs['step']}"
        return {**result, "verdict": "lead", "reason": f"the model's difference is on {where}, which the RTL leaves unknown"}
    if follows < steps:
        return {**result, "verdict": "lead", "reason": f"the simulator left the model after step {follows}, and they agree on all {defined} defined bits"}
    return {**result, "verdict": "lead", "reason": f"they agree on all {defined} defined bits"}


def simulate(sources: list[pathlib.Path], bench: pathlib.Path, work: pathlib.Path, steps: int, count: int,
             deadline: float | None = None) -> dict[int, list[str]]:
    """Each step's printed outputs. Raises on anything short of a full run, since a partial one compares nothing."""
    compiled = (work / "sim.vvp").resolve()
    built = run_replay_tool(["iverilog", "-g2012", "-s", "replay_tb", "-o", str(compiled),
                             *(str(source.resolve()) for source in sources), str(bench.resolve())], work, 900, deadline,
                            cwd=pathlib.Path.cwd())
    if built.returncode:
        raise ValueError(f"iverilog exited {built.returncode}: {built.stderr[:200]}")
    ran = run_replay_tool(["vvp", str(compiled)], work, 900, deadline)
    if ran.returncode:
        raise ValueError(f"vvp exited {ran.returncode}: {ran.stderr[:200]}")
    return printed_steps(ran.stdout, steps, count)


def printed_steps(stdout: str, steps: int, count: int) -> dict[int, list[str]]:
    """Each step's printed outputs. Raises on anything short of a full run, since a partial one compares nothing."""
    rows = {}
    for line in stdout.splitlines():
        parts = line.split()
        if parts[:1] != ["STEP"]:
            continue
        if len(parts) != count + 2 or not parts[1].isdigit() or any(set(bits) - set("01xz") for bits in parts[2:]):
            raise ValueError(f"invalid simulation trace row: {line[:100]}")
        step = int(parts[1])
        if step in rows:
            raise ValueError(f"duplicate simulation step {step}")
        rows[step] = parts[2:]
    if sorted(rows) != list(range(1, steps + 1)):
        raise ValueError(f"the simulation printed steps {sorted(rows)} of {steps}")
    return rows


# Every unknown, in state or in the code, takes its value from the run. DFG is off because Verilator 5.048 to 5.050 miscompile a nested
# shift in it (`TRUST-HARDENING.28`, `.39`), and a false difference here would call a design's netlist wrong.
TWO_STATE_FLAGS = ["--binary", "--timing", "-Wno-fatal", "-Wno-lint", "-Wno-style", "--x-initial", "unique", "--x-assign", "unique",
                   "-fno-dfg", "--top-module", "replay_tb", "--Mdir", "obj"]
TWO_STATE_STARTS = ([("all zeros", ["+verilator+rand+reset+0"]), ("all ones", ["+verilator+rand+reset+1"])]
                    + [(f"random seed {s}", ["+verilator+rand+reset+2", f"+verilator+seed+{s}"]) for s in range(1, 17)])


def simulate_two_state(source: pathlib.Path, bench: pathlib.Path, work: pathlib.Path, steps: int, count: int,
                       deadline: float | None = None) -> list[dict[int, list[str]]]:
    """The same stimulus with nothing unknown, once per start state, in another simulator. Raises on anything short of a full run."""
    if shutil.which("verilator") is None:
        raise ValueError("verilator is not installed")
    try:
        # This runs inside `work`, so every path it is given must not be relative to anywhere else: a relative TMPDIR made Verilator exit 2.
        jobs = "1" if deadline is not None else "4"
        built = run_replay_tool(["verilator", *TWO_STATE_FLAGS, "-j", jobs, str(source.resolve()), str(bench.resolve())],
                                work, 1800, deadline)
        if built.returncode:
            raise ValueError(f"verilator exited {built.returncode}: {built.stderr[-200:]}")
        runs = []
        for name, plusargs in TWO_STATE_STARTS:
            ran = run_replay_tool([str((work / "obj" / "Vreplay_tb").resolve()), *plusargs], work, 900, deadline)
            if ran.returncode:
                raise ValueError(f"the two-state run from {name} exited {ran.returncode}: {ran.stderr[:200]}")
            runs.append(printed_steps(ran.stdout, steps, count))
        return runs
    finally:
        shutil.rmtree(work / "tmp", ignore_errors=True)
        shutil.rmtree(work / "obj", ignore_errors=True)


def compare_two_state(steps: int, outputs: list[str], rtl: dict[int, list[str]], netlist: dict[int, list[str]],
                      runs: list[tuple[dict[int, list[str]], dict[int, list[str]]]], *, witness: dict | None = None) -> dict:
    """Which of Icarus's differences have a second witness. `runs` holds the RTL's and the netlist's rows for each start state.

    The bit must read the same in the RTL from every start, and read what Icarus read, or an unknown decided it: a value that moves
    with the start state was never defined, whatever one simulator printed. A netlist bit Icarus reads as defined must then be wrong
    from every start, with that one value. A netlist `x` has no value to hold and may carry an unknown forward legally: `assign o = 7'hxx`
    is what Yosys writes for a `case` on a memory no one ever writes. So it counts only while nothing the RTL shows has moved yet.
    """
    candidates = moved = shared = 0
    first = None
    settled = True
    for step in range(1, steps + 1):
        settled = settled and all(plain_rtl[step] == runs[0][0][step] for plain_rtl, _ in runs)
        for index, name in enumerate(outputs):
            for bit in range(len(rtl[step][index])):
                position = len(rtl[step][index]) - 1 - bit
                if witness is not None and (step, name, position) != (witness["step"], witness["output"], witness["bit"]):
                    continue
                r, n = rtl[step][index][bit], netlist[step][index][bit]
                if r not in "01" or n == r:
                    continue
                candidates += 1
                if any(plain_rtl[step][index][bit] != r for plain_rtl, _ in runs):
                    moved += 1
                    continue
                plain = [plain_net[step][index][bit] for _, plain_net in runs]
                if n in "01":
                    wrong = all(value == n for value in plain)
                    if not wrong and any(value != r for value in plain):
                        moved += 1
                else:
                    if not settled:
                        moved += 1
                        continue
                    wrong = any(value != r for value in plain)
                if wrong:
                    shared += 1
                    if first is None:
                        first = {"step": step, "output": name, "bit": position, "rtl": r, "netlist": n}
    return {"candidates": candidates, "decided_by_an_unknown": moved, "shared_differences": shared, "first_shared": first}


def settle_candidate(candidate: dict, second: dict | str) -> dict:
    """The verdict once a difference in Icarus has had its second run. `second` is `compare_two_state`'s result, or why it could not run."""
    at = candidate["first_difference"]
    where = f"{at['output']}[{at['bit']}] at step {at['step']}: Icarus reads {at['rtl']} against {at['netlist']}"
    if isinstance(second, str):
        return {**candidate, "verdict": "lead", "reason": f"{where}, and the second run could not say: {second}"}
    result = {**candidate, **second, "icarus_first_difference": at}
    first = second["first_shared"]
    if first is None:
        return {**result, "verdict": "lead", "first_difference": None,
                "reason": (f"{where}, and two-state Verilator from {len(TWO_STATE_STARTS)} start states backs none of the {second['candidates']} such bits: "
                           f"{second['decided_by_an_unknown']} had an unknown in play and the rest match, so an unknown decided it")}
    return {**result, "verdict": "confirmed", "first_difference": first,
            "reason": (f"{first['output']}[{first['bit']}] at step {first['step']}: the RTL reads {first['rtl']} and the netlist {first['netlist']}, "
                       f"in Icarus and from all {len(TWO_STATE_STARTS)} start states in two-state Verilator")}


@dataclass(frozen=True)
class LocalizationPlan:
    gate: pathlib.Path
    plan: str
    cut: tuple[str, dict[str, hierarchy.Module]] | None = None

    def export_checkpoint(self, snapshot: pathlib.Path, netlist: pathlib.Path) -> str:
        steps = [f'read_rtlil "{snapshot}"']
        selection = ""
        if self.cut is not None:
            name, expected = self.cut
            module = expected[name]
            captured = hierarchy.read_modules(snapshot)
            if captured.get(name) != module or any(
                captured[child].ports != expected[child].ports for child in module.children.values()
            ):
                raise ValueError(f"{name} no longer has the replay's module and child interface")
            steps.extend([*hierarchy.expose_children(name, module), f"select {name}"])
            selection = " -selected"
        steps.append(f'write_verilog -noattr{selection} "{netlist}"')
        return "; ".join(steps)


def localize_witness(plan: LocalizationPlan, work: pathlib.Path,
                     observe: Callable[[pathlib.Path, pathlib.Path, float], bool]) -> dict:
    """Follow the actual synthesis plan and replay its checkpoints in order."""
    deadline = time.monotonic() + LOCALIZATION_LIMIT
    skipped = []
    checked = 0
    checkpoints = []
    try:
        with tempfile.TemporaryDirectory(prefix="localization-", dir=work) as owned:
            scratch = pathlib.Path(owned).resolve()
            script = scratch / "plan.ys"
            script.write_text("\n".join([f'read_verilog -sv "{plan.gate.resolve()}"', "hierarchy -auto-top",
                                         *plan_steps(plan.plan, flatten=plan.cut is None), f"log -header {SYNTHESIS_COMPLETE}", ""]))

            def trace(dumps: list[str]) -> list[tuple[str, str]]:
                result = run_replay_tool(["yosys", "-Q", "-T", "-v", "20", *dumps, "-s", str(script)],
                                         scratch, LOCALIZATION_LIMIT, deadline, cwd=pathlib.Path.cwd())
                if result.returncode:
                    raise ValueError(f"Yosys exited {result.returncode} tracing the plan: {result.stderr[-180:].strip()}")
                return stage_boundaries(result.stderr + "\n" + result.stdout)

            checkpoints = trace([])
            netlist = scratch / "stage.v"
            for start in range(0, len(checkpoints), CHECKPOINT_BATCH):
                batch = checkpoints[start:start + CHECKPOINT_BATCH]
                dumps = []
                for checkpoint, _ in batch:
                    dumps.extend(["-P", f"{checkpoint}:{scratch / (checkpoint + '.il')}"])
                if trace(dumps) != checkpoints:
                    raise ValueError("Yosys reported a different pass sequence when capturing checkpoints")
                for checkpoint, name in batch:
                    snapshot = scratch / f"{checkpoint}.il"
                    stage = {"checkpoint": checkpoint, "pass": name}
                    try:
                        if not snapshot.is_file():
                            raise ValueError("Yosys did not capture this checkpoint")
                        netlist.unlink(missing_ok=True)
                        command = plan.export_checkpoint(snapshot, netlist)
                        wrote = run_replay_tool(["yosys", "-q", "-p", command], scratch, LOCALIZATION_LIMIT, deadline)
                        if wrote.returncode or not netlist.is_file():
                            raise ValueError(f"could not export this checkpoint: {wrote.stderr[-160:].strip()}")
                        differs = observe(netlist, scratch, deadline)
                    except (ValueError, OSError) as exc:
                        reason = str(exc).replace(f"{ROOT}{os.sep}", "")[:200]
                        skipped.append({**stage, "reason": reason})
                        continue
                    finally:
                        snapshot.unlink(missing_ok=True)
                    checked += 1
                    if differs:
                        return {"verdict": "observed_difference", **stage, "checked": checked, "skipped": skipped}
    except (ValueError, OSError, subprocess.TimeoutExpired) as exc:
        reason = str(exc).replace(f"{ROOT}{os.sep}", "")[:200]
        if isinstance(exc, subprocess.TimeoutExpired):
            reason = f"localization reached its {LOCALIZATION_LIMIT} s budget"
        return {"verdict": "unavailable", "reason": reason, "checked": checked, "skipped": skipped,
                "remaining": len(checkpoints) - checked - len(skipped)}
    return {"verdict": "not_reproduced", "reason": "the witnessed difference did not confirm at a checkpoint",
            "checked": checked, "skipped": skipped}


def replay(gold: pathlib.Path, gate: pathlib.Path, source: str, plan: str, models: list[pathlib.Path], work: pathlib.Path,
           *, locate: bool = True) -> dict:
    """Run a counterexample in a simulator. Anything that stops the replay leaves it a lead, and says why."""
    work.mkdir(parents=True, exist_ok=True)
    found = next((m / "model.vcd" for m in models if (m / "model.vcd").exists()), None)
    if found is None:
        return {"verdict": "lead", "reason": "not replayed: Yosys wrote no model"}
    span = top_span(source)
    if span is None:
        return {"verdict": "lead", "reason": "not replayed: no single top module"}
    top = re.match(r"module\s+(\w+)", source[span[0]:]).group(1)
    try:
        netlist = write_replay_netlist(gate, plan, work)
    except (ValueError, OSError, subprocess.TimeoutExpired) as exc:
        return {"verdict": "lead", "reason": f"not replayed: {str(exc)[:200]}"}
    localization = LocalizationPlan(gate, plan) if locate and gate == gold else None
    return replay_files(gold, netlist, source, top, found, work, localize=localization)


def write_replay_netlist(gate: pathlib.Path, plan: str, work: pathlib.Path, *, ports: bool = False,
                         deadline: float | None = None) -> pathlib.Path:
    """Write the actual synthesis result and, on request, its top interface alone."""
    netlist = (work / "netlist.v").resolve()
    script = work / "netlist.ys"
    work.mkdir(parents=True, exist_ok=True)
    netlist.unlink(missing_ok=True)
    steps = [f'read_verilog -sv "{gate.resolve()}"', "hierarchy -auto-top", *plan_steps(plan),
             f'write_verilog -noattr "{netlist}"']
    if ports:
        port_file = (work / "ports.json").resolve()
        port_file.unlink(missing_ok=True)
        steps.extend(["blackbox", f'write_json "{port_file}"'])
    script.write_text("\n".join([*steps, ""]))
    try:
        wrote = run_replay_tool(["yosys", "-q", "-s", str(script.resolve())], work, 900, deadline, cwd=pathlib.Path.cwd())
        if wrote.returncode or not netlist.exists():
            raise ValueError(f"Yosys exited {wrote.returncode} writing the netlist: {wrote.stderr[-120:].strip()}")
    finally:
        shutil.rmtree(work / "tmp", ignore_errors=True)
    return netlist


def replay_files(gold: pathlib.Path, netlist: pathlib.Path, source: str, top: str, found: pathlib.Path, work: pathlib.Path,
                 *, localize: LocalizationPlan | None = None) -> dict:
    """Play one SAT model against prepared simulator inputs."""
    try:
        model = read_model(found)
    except (ValueError, OSError) as exc:
        return {"verdict": "lead", "reason": f"not replayed: {str(exc)[:200]}"}
    return {**replay_stimulus(gold, netlist, source, top, model, work, localize=localize), "model": found.parent.name}


def replay_clocks(source: str, model: dict[str, dict[int, str]]) -> dict[str, int]:
    """Map one-bit clocks on the model interface to their active levels."""
    inputs = {name[3:] for name, steps in model.items()
              if name.startswith("in_") and len(next(iter(steps.values()), "")) == 1}
    clocks = {name: int(name != "clk_n" and not name.startswith("clk_n_"))
              for name in inputs if name == "clk" or name.startswith("clk_")}
    source = hierarchy.source_tokens(source)
    span = top_span(source)
    primary = r"\balways(?:_ff)?\s*@\s*\(\s*(posedge|negedge)\s+(\w+)"
    for event in re.finditer(primary, source):
        edge, name = event.groups()
        if name not in inputs or reset_assertion_level(name) is not None:
            continue
        active = int(edge == "posedge")
        if span is None or span[0] <= event.start() < span[1]:
            clocks[name] = active
        else:
            clocks.setdefault(name, active)
    return clocks


def replay_stimulus(gold: pathlib.Path, netlist: pathlib.Path, source: str, top: str, model: dict[str, dict[int, str]],
                    work: pathlib.Path, deadline: float | None = None, *, localize: LocalizationPlan | None = None) -> dict:
    """Drive both sides and use Verilator to settle any Icarus difference on a defined bit."""
    clocks = replay_clocks(source, model)
    try:
        text, outputs, steps = replay_bench(top, model, clocks)
        bench = work / "bench.sv"
        bench.write_text(text)
        rtl = simulate([gold], bench, work / "rtl", steps, len(outputs), deadline)
        net = simulate([netlist], bench, work / "net", steps, len(outputs), deadline)
        widths = [len(next(iter(model[f"gold_{name}"].values()))) for name in outputs]
        if any([len(bits) for bits in row] != widths for trace in (rtl, net) for row in trace.values()):
            raise ValueError("a simulation trace does not match the output interface")
    except (ValueError, OSError, subprocess.TimeoutExpired) as exc:
        return {"verdict": "lead", "reason": f"not replayed: {str(exc)[:200]}"}
    result = compare_replay(steps, outputs, model, rtl, net)
    if result["verdict"] != "confirmed":
        return result
    # Only a candidate pays for this: a build of each side in a second simulator.
    try:
        high = frozenset(re.findall(r"negedge\s+(\w+)", source))
        plain, _, _ = replay_bench(top, model, clocks, high)
        plain_bench = work / "bench-two-state.sv"
        plain_bench.write_text(plain)
        plain_rtl = simulate_two_state(gold, plain_bench, work / "two-state-rtl", steps, len(outputs), deadline)
        plain_net = simulate_two_state(netlist, plain_bench, work / "two-state-net", steps, len(outputs), deadline)
    except (ValueError, OSError, subprocess.TimeoutExpired) as exc:
        return settle_candidate(result, str(exc)[:200])
    result = settle_candidate(result, compare_two_state(steps, outputs, rtl, net, list(zip(plain_rtl, plain_net))))
    if localize is None or result["verdict"] != "confirmed":
        return result

    witness = result["first_difference"]
    output = outputs.index(witness["output"])
    witness_step = witness["step"]
    bit = widths[output] - 1 - witness["bit"]

    def observe(stage: pathlib.Path, scratch: pathlib.Path, stage_deadline: float) -> bool:
        trace = simulate([stage], bench, scratch / "net", steps, len(outputs), stage_deadline)
        if any([len(bits) for bits in row] != widths for row in trace.values()):
            raise ValueError("a checkpoint trace does not match the output interface")
        if trace[witness_step][output][bit] == witness["rtl"]:
            return False
        starts = simulate_two_state(stage, plain_bench, scratch / "two-state-net", steps, len(outputs), stage_deadline)
        compared = compare_two_state(steps, outputs, rtl, trace, list(zip(plain_rtl, starts)), witness=witness)
        if compared["first_shared"] is None:
            raise ValueError("Icarus differs on the witness, and the two-state replay could not confirm it")
        return True

    started = time.monotonic()
    localized = localize_witness(localize, work, observe)
    if localize.cut is not None:
        localized["module"] = hierarchy.verilog_name(localize.cut[0])
    result["localization"] = {**localized, "seconds": round(time.monotonic() - started, 2)}
    return result


def sampled_stimulus(ports: dict, *, steps: int = SIMULATION_STEPS,
                     seed: int = SIMULATION_SEED) -> dict[str, dict[int, str]]:
    """Generate one repeatable, full-width trace and assert each reset in step one."""
    rng = random.Random(seed)
    indices = range(1, steps + 1)
    stimulus = {}
    for name, port in sorted(ports.items()):
        direction, width = port["direction"], len(port["bits"])
        if not re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*", name) or not width or direction not in ("input", "output"):
            raise ValueError(f"cannot replay port {name!r} ({direction}, width {width})")
        asserted = reset_assertion_level(name) if width == 1 else None
        if direction == "output":
            stimulus[f"gold_{name}"] = {step: "x" * width for step in indices}
        elif asserted is not None:
            released = "0" if asserted == "1" else "1"
            stimulus[f"in_{name}"] = {step: asserted if step == 1 else released for step in indices}
        else:
            stimulus[f"in_{name}"] = {step: f"{rng.getrandbits(width):0{width}b}" for step in indices}
    return stimulus


def simulate_after_timeout(gold: pathlib.Path, gate: pathlib.Path, source: str, plan: str, work: pathlib.Path) -> dict:
    """Try to falsify the timed-out question by simulating the actual RTL and netlist."""
    started = time.monotonic()
    deadline = started + SIMULATION_LIMIT
    try:
        netlist = write_replay_netlist(gate, plan, work, ports=True, deadline=deadline)
        modules = json.loads((work / "ports.json").read_text())["modules"]
        tops = [(name, module) for name, module in modules.items() if int(module["attributes"].get("top", "0"), 2)]
        if len(tops) != 1:
            raise ValueError(f"expected one top module, found {len(tops)}")
        [(top, module)] = tops
        localization = LocalizationPlan(gate, plan) if gate == gold else None
        result = replay_stimulus(gold, netlist, source, top, sampled_stimulus(module["ports"]), work, deadline, localize=localization)
    except (ValueError, KeyError, OSError, subprocess.TimeoutExpired) as exc:
        result = {"verdict": "lead", "reason": f"simulation unavailable: {str(exc)[:200]}"}
    result.pop("follows_model_through", None)
    result.pop("model_difference", None)
    # Agreement requires a complete trace with at least one defined bit and no candidates.
    if result.get("defined_bits", 0) > 0 and result["differences"] == 0:
        result["verdict"] = "simulated_agree"
    if time.monotonic() >= deadline and result["verdict"] == "lead":
        result["reason"] = f"simulation reached its {SIMULATION_LIMIT} s budget"
    localization_seconds = result.get("localization", {}).get("seconds", 0)
    return {**result, "seed": SIMULATION_SEED, "seconds": round(time.monotonic() - started - localization_seconds, 2)}


# Yosys 0.68 and earlier, fixed upstream by b19d906075 and released in 0.69. An arm carries its own selector bit as data, and two other
# select bits are constant, so replace_known miscounts and writes 0 where the bit is 1 whenever that arm is taken. 13 lines, from
# `deep-hierarchy` seed 1, where the solver only timed out.
OPT_MUXTREE_MISCOUNT = """module t(input logic clk, input logic rst_n, input logic [6:0] a, output logic [6:0] o);
    wire [2:0] k = {1'b0, a[1], 1'b0};
    always_comb begin
        casez (k)
            3'b00?: o = 7'h5f;
            3'b01?: o = a;
            3'b10?: o = 7'h57;
            3'b11?: o = 7'h6f;
            default: o = 7'h0;
        endcase
    end
endmodule
"""

# An unknown decides the simulated answer. No word of the memory is ever written, so the selector stays `x`: the RTL takes `default`,
# and the netlist keeps `x`. With nothing unknown the selector is 0 on both sides.
UNKNOWN_DECIDES = """module t(input logic clk, input logic rst_n, input logic [6:0] a, output logic [6:0] o);
    logic [0:0] m [0:1];
    logic s;
    always_ff @(posedge clk) begin
        if (a == 7'h7f && 1'b0) m[0] <= a[0];
        s <= m[0];
    end
    always_comb begin
        case (s)
            1'b0: o = 7'h11;
            1'b1: o = 7'h22;
            default: o = 7'h00;
        endcase
    end
endmodule
"""


# Only at step 4 does a product reach the output, so at 4 cycles the solver must prove two 32 by 32 multipliers built differently equal, which
# it cannot in seconds, and at 2 cycles the output is still the reset value.
HARD_ONLY_AT_FOUR = """module t(input logic clk, input logic rst_n, input logic [31:0] a, input logic [31:0] b, output logic [31:0] o);
    logic [31:0] p1, p2;
    always_ff @(posedge clk or negedge rst_n)
        if (!rst_n) begin p1 <= '0; p2 <= '0; end
        else begin p1 <= a * b; p2 <= p1; end
    assign o = p2;
endmodule
"""


def hand_model(path: pathlib.Path, steps: int, values: list[int]) -> None:
    """A model in the form `sat` writes, for a design with no counterexample to take one from."""
    lines = ["$var wire 1 c \\in_clk $end", "$var wire 1 r \\in_rst_n $end", "$var wire 7 a \\in_a $end", "$var wire 7 g \\gold_o $end",
             "$var wire 7 h \\gate_o $end", "$enddefinitions $end", "$dumpvars"]
    for step in range(1, steps + 1):
        lines += [f"#{step}", "b0 c", f"b{0 if step == 1 else 1} r", f"b{values[(step - 1) % len(values)]:07b} a", "bxxxxxxx g", "bxxxxxxx h"]
    lines.append(f"#{steps + 1}")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join(lines) + "\n")


def replay_only_checks(plan: str, work: pathlib.Path) -> list[dict]:
    """Two designs a counterexample cannot reach, on real tools. The first shows the rule; the second holds a real tool's real bug."""
    rows = []
    for name, text in (("an unknown decides the simulated answer", UNKNOWN_DECIDES), ("the shape Yosys 0.68 miscompiles", OPT_MUXTREE_MISCOUNT)):
        case = work / name.replace(" ", "-")
        case.mkdir(parents=True, exist_ok=True)
        source = case / "t.sv"
        source.write_text(text)
        hand_model(case / "m" / "model.vcd", 4, [0x7f, 0x02, 0x00, 0x55])
        got = replay(source, source, text, plan, [case / "m"], case / "replay", locate=False)
        if name.startswith("an unknown"):
            ok = got["verdict"] == "lead" and "an unknown decided it" in got["reason"]
        else:
            # Either the host carries the bug and both simulators must say so, or it does not and they must agree. Bit 1 is the data bit
            # that is also its own arm's select.
            ok = (got["verdict"] == "confirmed" and got["first_difference"]["output"] == "o" and got["first_difference"]["bit"] == 1) or got["reason"].startswith("they agree")
        rows.append({"name": name, "verdict": got["verdict"], "why": got["reason"], "ok": ok})
    return rows


def localization_check(work: pathlib.Path) -> dict:
    """Hide a stage from simulation, and plant a mismatch later between named checkpoints."""
    work.mkdir(parents=True, exist_ok=True)
    source = """module t(input wire clk, input wire rst_n, input wire [6:0] a, output wire [6:0] o);
    assign o = ~a;
endmodule
"""
    rtl = work / "control.v"
    rtl.write_text(source)
    hand_model(work / "model.vcd", 3, [0x00, 0x7f, 0x02])
    plan = ("proc; opt_clean; design -save original; log -header Executing UNSIMULATABLE pass.; blackbox t; "
            "log -header Executing RESTORE pass.; design -load original; opt_clean; "
            "log -header Executing PLANT pass.; connect -nomap -set o 7'b0; opt_clean")
    return replay(rtl, rtl, source, plan, [work], work / "replay")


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
    ("a wrong async reset value",
     "logic [7:0] r; always_ff @(posedge clk or negedge rst_n) if (!rst_n) r <= 8'h3c; else r <= a; assign o = r;",
     "logic [7:0] r; always_ff @(posedge clk or negedge rst_n) if (!rst_n) r <= 8'h3d; else r <= a; assign o = r;",
     "counterexample", "counterexample"),
]


# What a replay of each small design must read, and at which step it must first see a difference. The reset row is the one that
# needs a real falling edge: without one the simulated register is unknown at step 1, and the difference shows a step late.
REPLAY_ANSWERS = {
    "a real difference": ("confirmed", 1),
    "the netlist picks a value for a never-written memory word": ("lead", None),
    "the netlist is unknown where the RTL is defined": ("confirmed", 1),
    "a difference after an unreset register fills": ("confirmed", 2),
    "a wrong async reset value": ("confirmed", 1),
}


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
        want = REPLAY_ANSWERS.get(name)
        replayed = None
        if want is not None:
            replayed = replay(gold, gate, template.format(gold_body), plan, [case / "unknown", case / "zero"], case / "replay")
        got = None
        if replayed:
            first = replayed.get("first_difference")
            got = (replayed["verdict"], first["step"] if first else None)
        rows.append({"name": name, "zero": got_zero, "unknown": got_unknown, "replay": got, "why": replayed["reason"] if replayed else "",
                     "ok": (got_zero, got_unknown) == (zero, unknown) and got == want})
    return rows


def run_yosys(script: pathlib.Path, limit: int, work: pathlib.Path, *, prepare: bool = False) -> dict:
    """One Yosys run, with what it printed read back into a verdict. `limit` is the solver's: the build has `BUILD_LIMIT` on top of it."""
    tmp = work / "tmp"
    tmp.mkdir(exist_ok=True)
    started = time.time()
    try:
        p = subprocess.run(["yosys", "-s", str(script)], capture_output=True, text=True, errors="replace",
                           timeout=limit + BUILD_LIMIT, env={**os.environ, "TMPDIR": str(tmp)}, stdin=subprocess.DEVNULL)
        output = p.stdout + "\n" + p.stderr
        verdict = ("error" if p.returncode else "prepared") if prepare else classify(output, p.returncode)
    except subprocess.TimeoutExpired as exc:
        partial = exc.stdout or ""
        output, verdict = (partial.decode(errors="replace") if isinstance(partial, bytes) else partial), "timeout"
    shutil.rmtree(tmp, ignore_errors=True)
    (work / "yosys.log").write_text(output[-20000:])
    first_error = next((line.strip()[:160] for line in output.splitlines() if "ERROR" in line), "")
    return {"verdict": verdict, "seconds": round(time.time() - started, 2), "error": first_error, "reached_solver": "Solving problem with" in output}


def run_case(gold: pathlib.Path, gate: pathlib.Path, plan: str, cycles: int, resets: list[str], limit: int, work: pathlib.Path,
             start: str = START_ZERO, miter: pathlib.Path | None = None) -> dict:
    work.mkdir(parents=True, exist_ok=True)
    script = work / "equiv.ys"
    script.write_text(equiv_script(gold, gate, plan, cycles, resets, limit, start, work / "model.vcd", miter))
    return run_yosys(script, limit, work)


def bounds_below(cycles: int) -> list[int]:
    """The smaller bounds to ask after a timeout: half of it, and half again."""
    below = []
    while cycles > 1:
        cycles //= 2
        below.append(cycles)
    return below


def ask(gold: pathlib.Path, gate: pathlib.Path, plan: str, cycles: int, resets: list[str], limit: int, work: pathlib.Path,
        start: str = START_ZERO) -> dict:
    """The question at the bound and, if its solver runs out of time, at smaller ones, so no answer at the bound still says how far a proof reached.

    `proved_cycles` is the deepest bound proved, which is 0 if none was. A difference found at a smaller bound is a counterexample like any
    other, and `found_at_cycles` is where to ask about it next. A build that never reached its solver has nothing to ask again.
    """
    work.mkdir(parents=True, exist_ok=True)
    miter = work / "miter.il"
    result = run_case(gold, gate, plan, cycles, resets, limit, work, start, miter)
    result = {**result, "proved_cycles": cycles if result["verdict"] == "proved" else 0}
    if result["verdict"] == "timeout" and result["reached_solver"]:
        for smaller in bounds_below(cycles):
            rung = work / f"cycles-{smaller}"
            rung.mkdir(exist_ok=True)
            script = rung / "question.ys"
            script.write_text(question_script(miter, smaller, resets, limit, start, rung / "model.vcd"))
            got = run_yosys(script, limit, rung)
            result["seconds"] = round(result["seconds"] + got["seconds"], 2)
            if got["verdict"] == "proved":
                result["proved_cycles"] = smaller
                break
            if got["verdict"] == "counterexample":
                result = {**result, "verdict": "counterexample", "found_at_cycles": smaller}
                break
            if got["verdict"] == "error":
                result["error"] = got["error"]
                break
    miter.unlink(missing_ok=True)
    return result


def planted_proved(result: dict) -> bool:
    """A plant differs from its first step, so one proved at any bound means no proof here means anything."""
    return result["proved_cycles"] > 0


def replay_module(source: str, name: str, modules: dict[str, hierarchy.Module], interface: hierarchy.Module,
                  sides: pathlib.Path, models: list[pathlib.Path], work: pathlib.Path, *,
                  localize: LocalizationPlan | None = None) -> dict:
    found = next((model for model in models if model.is_file()), None)
    if found is None:
        return {"verdict": "lead", "reason": "not replayed: Yosys wrote no local model"}
    work.mkdir(parents=True, exist_ok=True)
    try:
        top = hierarchy.verilog_name(name)
        rtl = hierarchy.cut_source(source, name, modules, interface)
        gold, netlist = work / "rtl.sv", work / "netlist.v"
        gold.write_text(rtl)
        netlist.unlink(missing_ok=True)
        script = work / "netlist.ys"
        rename = [f"rename gate {top}"] if top != "gate" else []
        script.write_text("\n".join([f'read_rtlil "{sides}"', "delete gold", *rename, f"select {top}",
                                     f'write_verilog -noattr -selected "{netlist}"', ""]))
        prepared = run_yosys(script, 0, work, prepare=True)
        if prepared["verdict"] != "prepared" or not netlist.is_file():
            raise ValueError(prepared["error"] or "could not write the isolated gate netlist")
    except (ValueError, OSError) as exc:
        return {"verdict": "lead", "reason": f"not replayed: {exc}"}
    return replay_files(gold, netlist, rtl, top, found, work, localize=localize)


def settle_module(source: str, gold: pathlib.Path, gate: pathlib.Path, name: str, modules: dict[str, hierarchy.Module],
                  cycles: int, resets: list[str], limit: int, work: pathlib.Path, *,
                  localize: LocalizationPlan | None = None) -> dict:
    """Settle a local zero-start difference and retain its original-source replay."""
    sides = work / "cut.il"
    sides.unlink(missing_ok=True)
    script = work / "cut.ys"
    script.write_text("\n".join([*hierarchy.cut_sides(gold, gate, name, modules[name]), f'write_rtlil "{sides}"', ""]))
    prepared = run_yosys(script, 0, work, prepare=True)
    try:
        if prepared["verdict"] != "prepared":
            raise ValueError(prepared["error"] or "could not isolate the cut module")
        interface = hierarchy.read_modules(sides)["\\gate"]
    except (OSError, ValueError, KeyError) as exc:
        return {"replay": {"verdict": "lead", "reason": f"not replayed: {exc}"}}

    def ask_local(question: pathlib.Path, plant: pathlib.Path | None = None) -> dict:
        question.mkdir(exist_ok=True)
        model = question / "model.vcd"
        model.unlink(missing_ok=True)
        steps = [f'read_rtlil "{sides}"']
        if plant is not None:
            steps.append(f'read_rtlil "{plant}"')
        steps += hierarchy.local_miter(ignore_gold_x=True, gate="gate" if plant is None else "gate_planted")
        script = question / "proof.ys"
        script.write_text("\n".join([*steps, sat_command(cycles, resets, limit, START_UNKNOWN, model), ""]))
        return run_yosys(script, limit, question)

    unknown_work = work / "unknown"
    unknown = ask_local(unknown_work)
    outcome = {"unknown_start": unknown["verdict"], "plant": "not run"}
    if unknown["verdict"] == "proved":
        outputs = [port for port, fields in interface.ports.items() if "output" in fields]
        for index, port in enumerate(outputs[:4]):
            plant = work / "plant.il"
            plant.write_text(hierarchy.plant_text(interface, port))
            planted = ask_local(work / f"plant-{index}", plant)
            outcome["plant"] = planted["verdict"]
            if planted["verdict"] == "counterexample":
                return {**outcome, "refines_unknown": True, "plant_output": port}
    models = [unknown_work / "model.vcd", work / "model.vcd"]
    return {**outcome, "replay": replay_module(source, name, modules, interface, sides, models, work / "replay", localize=localize)}


def prove_hierarchy(gold_source: pathlib.Path, gate_source: pathlib.Path, plan: str, cycles: int, limit: int,
                    work: pathlib.Path, *, original_source: str | None = None) -> dict:
    """Compose full-bound local proofs when both sides expose the same child interfaces."""
    work.mkdir(parents=True, exist_ok=True)
    gold, gate = work / "gold.il", work / "gate.il"
    script = work / "prepare.ys"
    script.write_text(hierarchy.sides_script(gold_source, gate_source, plan_steps(plan, flatten=False), gold, gate))
    prepared = run_yosys(script, 0, work, prepare=True)
    result = {"checked": 0, "proved": 0, "seconds": prepared["seconds"], "reason": "", "first_difference": None}
    if prepared["verdict"] != "prepared":
        return {**result, "reason": prepared["error"] or f"preparing the hierarchical sides: {prepared['verdict']}"}
    try:
        modules = hierarchy.matched_modules(gold, gate)
    except (OSError, ValueError) as exc:
        return {**result, "reason": str(exc)}
    for index, (name, module) in enumerate(sorted(modules.items())):
        if not module.children and not any("output" in port for port in module.ports.values()):
            result["reason"] = result["reason"] or f"{name} has no observable output"
            continue
        local = work / f"module-{index}"
        local.mkdir(exist_ok=True)
        resets = sorted(port[1:] for port, fields in module.ports.items()
                        if port.startswith("\\") and "input" in fields and hierarchy.width(fields) == 1
                        and reset_assertion_level(port[1:]) is not None)
        script = local / "proof.ys"
        model = local / "model.vcd"
        model.unlink(missing_ok=True)
        script.write_text("\n".join([
            *hierarchy.cut_sides(gold, gate, name, module),
            *hierarchy.local_miter(),
            sat_command(cycles, resets, limit, START_ZERO, model),
            "",
        ]))
        proof = run_yosys(script, limit, local)
        result["checked"] += 1
        result["seconds"] = round(result["seconds"] + proof["seconds"], 2)
        if proof["verdict"] == "proved":
            result["proved"] += 1
            continue
        if proof["verdict"] != "counterexample" or original_source is None:
            result["reason"] = result["reason"] or f"{name}: {proof['verdict']} {proof['error']}".strip()
            if proof["verdict"] == "counterexample":
                result["first_difference"] = result["first_difference"] or name
            continue
        localization = LocalizationPlan(gate_source, plan, (name, modules)) if gold_source == gate_source else None
        outcome = settle_module(original_source, gold, gate, name, modules, cycles, resets, limit, local, localize=localization)
        if outcome.get("refines_unknown"):
            result.setdefault("refined_unknown", []).append(name)
            result["reason"] = result["reason"] or f"{name}: the difference from zero refines unknown state"
            continue
        replayed = outcome["replay"]
        if "replay" not in result or replayed["verdict"] == "confirmed":
            result.update(first_difference=name, reason=f"{name}: {replayed['reason']}", replay=replayed)
        if replayed["verdict"] == "confirmed":
            break
    return result


def verify_plan(joined: pathlib.Path, source: str, plan: str, cycles: int, resets: list[str], limit: int,
                work: pathlib.Path) -> dict:
    result = ask(joined, joined, plan, cycles, resets, limit, work)
    if result["verdict"] == "counterexample":
        return {**result, **settle_counterexample(joined, source, plan, result.get("found_at_cycles", cycles), resets, limit, work)}
    return after_timeout(result, joined, joined, source, plan, cycles, limit, work)


def after_timeout(result: dict, gold: pathlib.Path, gate: pathlib.Path, source: str, plan: str, cycles: int,
                  limit: int, work: pathlib.Path) -> dict:
    if result["verdict"] != "timeout":
        return result
    local = prove_hierarchy(gold, gate, plan, cycles, limit, work / "hierarchical", original_source=source)
    replayed = local.pop("replay", None)
    result["hierarchical"] = local
    result["seconds"] = round(result["seconds"] + local["seconds"], 2)
    if replayed:
        result.update(verdict="counterexample", replay=replayed, found_at_cycles=cycles)
        result["seconds"] = round(result["seconds"] + replayed.get("localization", {}).get("seconds", 0), 2)
    elif not local["reason"] and local["checked"] > 0 and local["checked"] == local["proved"]:
        result.update(verdict="proved_hierarchical", proved_cycles=cycles)
    if result["verdict"] != "timeout":
        result.pop("error", None)
        return result
    simulated = simulate_after_timeout(gold, gate, source, plan, work / "simulation")
    result["simulation"] = simulated
    result["seconds"] = round(result["seconds"] + simulated["seconds"] + simulated.get("localization", {}).get("seconds", 0), 2)
    if simulated["verdict"] == "confirmed":
        result.update(verdict="counterexample", replay=simulated)
    elif simulated["verdict"] == "simulated_agree":
        result["verdict"] = "simulated_agree"
    return result


def models_under(work: pathlib.Path) -> list[pathlib.Path]:
    """Where a question left a model, its smaller bounds included."""
    return [work, *sorted(work.glob("cycles-*"))]


def self_test() -> int:
    failures = total = 0

    def check(label: str, ok: bool) -> None:
        nonlocal failures, total
        print(f"{'PASS' if ok else 'FAIL'}  {label}")
        failures += 0 if ok else 1
        total += 1

    observations = [
        {"seed": 0, "verdict": "proved", "proved_cycles": 4},
        {"seed": 1, "verdict": "proved_hierarchical", "proved_cycles": 4},
        {"seed": 2, "verdict": "refines_unknown", "found_at_cycles": 2},
        {"seed": 3, "verdict": "simulated_agree", "proved_cycles": 2},
        {"seed": 4, "verdict": "timeout", "proved_cycles": 1},
        {"seed": 5, "verdict": "refines_unknown"},
    ]
    coverage = census_coverage(
        [{"profile": "mixed", "plan": "without-abc", **row} for row in observations] +
        [{"profile": "mixed", "plan": "with-abc", "seed": 0, "verdict": "counterexample"}],
        ["mixed", "absent"], ["without-abc", "with-abc"], 7, 4,
    )
    mixed = coverage["mixed"]["without-abc"]
    check("census separates full proofs, smaller proofs, simulation and missing seeds",
          mixed["direct_proofs_at_requested_bound"] == 1
          and mixed["hierarchical_proofs_at_requested_bound"] == 1
          and mixed["refinements_at_requested_bound"] == 1
          and mixed["smaller_bound_proofs"] == 2
          and mixed["sampled_agreements"] == 1
          and mixed["unresolved_seeds"] == 2 and mixed["missing_seeds"] == 1)
    check("census sensitivity uses only full whole-design proofs from the same plan",
          mixed["zero_counterexample_sensitivity"]["eligible_seeds"] == 1
          and "zero_counterexample_sensitivity" not in coverage["mixed"]["with-abc"]
          and coverage["absent"]["with-abc"]["zero_counterexample_sensitivity"]["minimum_finding_rate"] is None)

    check("S1 a proof reads proved", classify("SAT proof finished - no model found: SUCCESS!", 0) == "proved")
    check("a solver process failure cannot be a proof", classify("SAT proof finished - no model found: SUCCESS!", 1) == "error")
    check("S2 a model reads as a counterexample", classify("SAT proof finished - model found: FAIL!", 0) == "counterexample")
    check("S3 a solver timeout is no answer", classify("Interrupted SAT solver: TIMEOUT!", 0) == "timeout")
    check("S4 an error is never a proof", classify("ERROR: something", 1) == "error")
    check("S5 silence is never a proof", classify("nothing relevant", 0) == "error")
    check("S6 the command echo does not read as a timeout", classify("sat -timeout 20 -seq 4", 1) == "error")
    check("S7 resets are found, and none is fine",
          resets_in("input logic rst_n, input logic rst_n_b,") == ["rst_n", "rst_n_b"] and resets_in("input logic a") == [])
    reset_ports = ("module child(input logic rst_n);\nendmodule\n"
                   "module top(input logic clk, input logic rst, input logic rst_n_b, input logic [7:0] rst_data);\n"
                   "    child u(.rst_n(rst_n_b));\nendmodule\n")
    resets = resets_in(reset_ports)
    check("the proof asserts only the top's scalar reset ports at their active levels",
          resets == ["rst", "rst_n_b"] and "-set-at 1 in_rst 1 -set-at 1 in_rst_n_b 0"
          in sat_command(4, resets, 30, START_ZERO, None))
    clock_inputs = {f"in_{name}": {1: "0"}
                    for name in ("tick", "clk_b", "clk_n_b", "clk_n_unused", "rst", "rst_n_b")}
    clocks = replay_clocks("always_ff @(negedge tick or posedge rst)\n"
                           "always @(posedge clk_b or negedge rst_n_b)\n"
                           "always_ff @(posedge clk_n_b)\n"
                           "// always @(negedge clk_n_b)\n", clock_inputs)
    check("primary clock events override naming, and reset events stay separate",
          clocks == {"tick": 0, "clk_b": 1, "clk_n_b": 1, "clk_n_unused": 0})
    inverted = plant_mismatch("module t(input logic a, input logic b, output logic o_0);\n    assign o_0 = a & b;\nendmodule\n")
    check("S8 a plant inverts one top output", inverted is not None and "~(a & b)" in inverted)
    packed = """typedef struct packed { logic [3:0] data; logic flag; } result_t;
module t(input logic [3:0] a, output result_t o);
    assign o.data = a;
    assign o.flag = ^a;
endmodule
"""
    check("a packed-output plant inverts one member and leaves the other drive intact",
          top_outputs(packed) == ["o"] and plant_mismatch(packed) == packed.replace("o.data = a;", "o.data = ~(a);"))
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
          any(c[3] != c[4] for c in INSTRUMENT_CASES) and len(INSTRUMENT_CASES) == 6)
    vcd = work_vcd = SCRATCH.parent / "rtl-netlist-equiv-selftest-model.vcd"
    vcd.parent.mkdir(parents=True, exist_ok=True)
    vcd.write_text("$var wire 4 v0 \\gold.q $end\n$var wire 2 v1 \\in_a $end\n$var wire 7 v2 \\gate.q [6_0] $end\n$var wire 1 v3 \\gate.q [7] $end\n"
                   "$enddefinitions $end\n$dumpvars\n#0\nb0000 v0\n$end\nb10 v1\n#2\nb01 v1\nb0000001 v2\n1v3\n#3\n")
    read = read_model(vcd)
    check("S21 a model's values are read per step, and the start state is not a step", read["in_a"] == {1: "10", 2: "01"} and "gold.q" not in read)
    check("S22 a signal Yosys split reads back as one", read["gate.q"] == {2: "10000001"})
    vcd.write_text("$var wire 2 v0 \\\\in_a $end\n$enddefinitions $end\n$dumpvars\n#1\nb10 v0\n#2\nb01 v0\n#3\n")
    check("S30 a design with no registers has no start section, and step 1 still reads", read_model(vcd)["in_a"] == {1: "10", 2: "01"})
    work_vcd.unlink()
    model = {"in_a": {1: "01", 2: "10"}, "in_clk": {1: "0", 2: "0"}, "gold_o": {1: "11", 2: "00"}, "gate_o": {1: "11", 2: "01"}}
    text, names, count = replay_bench("t", model, {"clk": 1})
    check("S23 a bench plays each step, prints before the edge, and never drives a clock from the model",
          names == ["o"] and count == 2 and "a = 2'b01;" in text and "a = 2'b10;" in text and "clk = 2" not in text
          and "1'b" not in text and 0 <= text.find("STEP 1") < text.find("clk = 1;")
          and "reg [1:0] a;" in text and "reg [0:0] clk = 0;" in text and 0 <= text.find("#1;") < text.find("a = 2'b01;"))
    agree = compare_replay(2, ["o"], model, {1: ["11"], 2: ["00"]}, {1: ["11"], 2: ["00"]})
    check("S24 no difference is a lead, and it says why", agree["verdict"] == "lead" and agree["defined_bits"] == 4 and agree["reason"])
    differ = compare_replay(2, ["o"], model, {1: ["11"], 2: ["00"]}, {1: ["11"], 2: ["01"]})
    check("S25 a difference on a defined bit is confirmed, and names it",
          differ["verdict"] == "confirmed" and differ["first_difference"] == {"step": 2, "output": "o", "bit": 0, "rtl": "0", "netlist": "1"})
    unknown = compare_replay(2, ["o"], model, {1: ["11"], 2: ["0x"]}, {1: ["11"], 2: ["01"]})
    check("S26 a difference on a bit the RTL leaves unknown is not confirmed, and says so",
          unknown["verdict"] == "lead" and "leaves unknown" in unknown["reason"] and unknown["differences"] == 0)
    netx = compare_replay(2, ["o"], model, {1: ["11"], 2: ["00"]}, {1: ["11"], 2: ["0x"]})
    check("S27 a netlist unknown where the RTL is defined is confirmed", netx["verdict"] == "confirmed")
    none = compare_replay(1, ["o"], model, {1: ["xx"]}, {1: ["xx"]})
    check("S28 no defined bit at all compares nothing, and says so", none["verdict"] == "lead" and "defines no" in none["reason"])
    parted = compare_replay(2, ["o"], model, {1: ["10"], 2: ["00"]}, {1: ["10"], 2: ["00"]})
    check("S29 a replay says where it left the model", parted["follows_model_through"] == 0 and "left the model after step 0" in parted["reason"])
    def floor_fires(controls: list[dict]) -> bool:
        try:
            replay_floor(controls)
        except Floor:
            return True
        return False
    check("S31 no plant confirmed is a floor, and one confirmed is not",
          floor_fires([]) and floor_fires([{"replay": {"verdict": "lead"}}, {"verdict": "timeout"}])
          and not floor_fires([{"replay": {"verdict": "lead"}}, {"replay": {"verdict": "confirmed"}}]))
    candidate = {"verdict": "confirmed", "reason": "x", "first_difference": {"step": 3, "output": "o", "bit": 1, "rtl": "1", "netlist": "x"}}
    two = lambda rtl, net, *runs: compare_two_state(1, ["o"], {1: [rtl]}, {1: [net]}, [({1: [a]}, {1: [b]}) for a, b in runs])
    settled = settle_candidate(candidate, two("10", "x0", ("00", "00"), ("10", "10")))
    check("S33 a bit that moves with the start state is a lead, and it says an unknown decided it",
          settled["verdict"] == "lead" and "an unknown decided it" in settled["reason"] and settled["first_difference"] is None
          and settled["icarus_first_difference"]["step"] == 3 and settled["decided_by_an_unknown"] == 1)
    settled = settle_candidate(candidate, two("10", "00", ("10", "00"), ("10", "00")))
    check("S34 a steady bit the netlist gets wrong is confirmed, and names that bit",
          settled["verdict"] == "confirmed" and settled["first_difference"] == {"step": 1, "output": "o", "bit": 1, "rtl": "1", "netlist": "0"})
    settled = settle_candidate(candidate, two("10", "00", ("10", "10"), ("10", "00")))
    check("S35 a defined netlist bit wrong from only some starts moved with them, so it is a lead, as all-live seed 4 measured",
          settled["verdict"] == "lead" and settled["decided_by_an_unknown"] == 1)
    settled = settle_candidate(candidate, two("10", "x0", ("10", "10"), ("10", "00")))
    check("S49 a netlist x wrong from one start, with nothing in the RTL moving, is confirmed",
          settled["verdict"] == "confirmed" and settled["first_difference"]["netlist"] == "x")
    earlier = compare_two_state(2, ["o"], {1: ["10"], 2: ["10"]}, {1: ["10"], 2: ["x0"]},
                                [({1: ["10"], 2: ["10"]}, {1: ["10"], 2: ["10"]}), ({1: ["11"], 2: ["10"]}, {1: ["11"], 2: ["00"]})])
    check("S48 an output that moved at an earlier step still counts against a netlist x", earlier["shared_differences"] == 0 and earlier["decided_by_an_unknown"] == 1)
    check("S36 a steady RTL that is not what Icarus read was still decided by an unknown",
          two("10", "x0", ("00", "00"), ("00", "00"))["shared_differences"] == 0 and two("10", "00", ("00", "00"), ("00", "00"))["shared_differences"] == 0)
    settled = settle_candidate(candidate, two("10", "x0", ("10", "10"), ("11", "10")))
    check("S43 a netlist x beside an RTL output that moves is a lead, though its own bit holds steady", settled["verdict"] == "lead" and settled["decided_by_an_unknown"] == 1)
    settled = settle_candidate(candidate, two("10", "00", ("10", "00"), ("11", "00")))
    check("S44 a defined netlist bit wrong beside an output that moves is still confirmed", settled["verdict"] == "confirmed")
    check("S41 a bit the RTL leaves unknown is no candidate", two("x1", "01", ("01", "11"))["candidates"] == 0)
    settled = settle_candidate(candidate, two("10", "x0", ("10", "10"), ("10", "10")))
    check("S42 a netlist x the two-state runs all read as the RTL's value is a lead", settled["verdict"] == "lead" and settled["decided_by_an_unknown"] == 0)
    settled = settle_candidate(candidate, "verilator is not installed")
    check("S37 no second run is a lead, and it says why", settled["verdict"] == "lead" and "could not say: verilator is not installed" in settled["reason"])
    reset_model = {"in_clk": {1: "0"}, "in_rst_n": {1: "0"}, "gold_o": {1: "1"}}
    high_bench, _, _ = replay_bench("t", reset_model, {"clk": 1}, frozenset({"rst_n"}))
    plain_bench, _, _ = replay_bench("t", reset_model, {"clk": 1})
    check("S38 a two-state bench starts a reset high, and the other leaves it unknown",
          "reg [0:0] rst_n = 1'b1;" in high_bench and "reg [0:0] rst_n;" in plain_bench and "rst_n = 1'b0;" in high_bench)
    try:
        printed_steps("STEP 1 01\n", 2, 1)
        refused = False
    except ValueError as exc:
        refused = "steps [1] of 2" in str(exc)
    check("S39 a two-state run that printed too few steps is refused too", refused)
    try:
        printed_steps("STEP 1 01\nSTEP 1 10\n", 1, 1)
        refused = False
    except ValueError as exc:
        refused = "duplicate" in str(exc)
    check("S81 duplicate samples cannot read as a complete trace", refused)
    ports = {"a": {"direction": "input", "bits": list(range(160))},
             "rst_n": {"direction": "input", "bits": [160]}, "rst_b": {"direction": "input", "bits": [161]}}
    samples = sampled_stimulus(ports)
    check("S82 random stimulus is repeatable and drives every input bit after reset",
          samples == sampled_stimulus(ports) and samples["in_rst_n"][1] == "0"
          and set(samples["in_rst_n"][step] for step in range(2, SIMULATION_STEPS + 1)) == {"1"}
          and samples["in_rst_b"][1] == "1"
          and set(samples["in_rst_b"][step] for step in range(2, SIMULATION_STEPS + 1)) == {"0"}
          and all(set(lane) == {"0", "1"} for lane in zip(*samples["in_a"].values())))
    check("S45 two-state runs with Verilator's DFG off, and every unknown follows the start state",
          "-fno-dfg" in TWO_STATE_FLAGS and TWO_STATE_FLAGS.count("unique") == 2 and len(TWO_STATE_STARTS) == 18)
    stub = SCRATCH.parent / "rtl-netlist-equiv-selftest-stub"
    shutil.rmtree(stub, ignore_errors=True)
    (stub / "bin").mkdir(parents=True)
    (stub / "bench.sv").write_text("")
    (stub / "design.sv").write_text("")
    fake = stub / "bin" / "verilator"
    was_path = os.environ["PATH"]
    os.environ["PATH"] = f"{stub / 'bin'}{os.pathsep}{was_path}"
    def refused_with(script: str) -> str:
        fake.write_text(script)
        fake.chmod(0o755)
        try:
            simulate_two_state(stub / "design.sv", stub / "bench.sv", stub / "work", 1, 1)
        except (ValueError, OSError) as exc:
            return str(exc)
        return ""
    build_fails = refused_with("#!/bin/bash\nexit 3\n")
    run_fails = refused_with("#!/bin/bash\nmkdir -p obj\nprintf '#!/bin/bash\\nexit 7\\n' > obj/Vreplay_tb\nchmod +x obj/Vreplay_tb\n")
    os.environ["PATH"] = was_path
    shutil.rmtree(stub, ignore_errors=True)
    check("S46 a two-state build that fails is refused, and says so", "verilator exited 3" in build_fails)
    check("S47 a two-state run that exits nonzero is refused, and says so", "exited 7" in run_fails)
    if shutil.which("iverilog"):
        partial = SCRATCH.parent / "rtl-netlist-equiv-selftest-partial"
        shutil.rmtree(partial, ignore_errors=True)
        partial.mkdir(parents=True)
        (partial / "bench.sv").write_text('module replay_tb; initial begin $display("STEP 1 01"); $finish; end endmodule\n')
        try:
            simulate([], partial / "bench.sv", partial, 2, 1)
            refused = False
        except ValueError as exc:
            refused = "steps [1] of 2" in str(exc)
        check("S32 a simulation that printed fewer steps than asked is refused, and not compared", refused)
        shutil.rmtree(partial, ignore_errors=True)
    else:
        print("SKIP  S32 iverilog is not installed")
    check("S57 smaller bounds are half and half again", bounds_below(4) == [2, 1] and bounds_below(8) == [4, 2, 1] and bounds_below(3) == [1] and bounds_below(1) == [])
    asked_from = SCRATCH.parent / "rtl-netlist-equiv-selftest-ask"
    shutil.rmtree(asked_from, ignore_errors=True)
    asked_from.mkdir(parents=True)
    real_run_case, real_run_yosys, real_run = globals()["run_case"], globals()["run_yosys"], subprocess.run

    def scripted(first: dict, answers: list[dict]) -> tuple[dict, list[str]]:
        """`ask` with Yosys replaced: `first` answers the question at the bound, and `answers` the smaller ones, in order."""
        globals()["run_case"] = lambda *args, **kwargs: dict(first)
        asked: list[str] = []

        def fake(script: pathlib.Path, limit: int, work: pathlib.Path) -> dict:
            asked.append(work.name)
            # Asked more than was scripted reads as an error, so the row that counts the questions says so rather than a crash.
            if len(asked) > len(answers):
                return {"verdict": "error", "seconds": 0.0, "error": "asked beyond the script", "reached_solver": False}
            return dict(answers[len(asked) - 1])

        globals()["run_yosys"] = fake
        try:
            work = asked_from / f"case-{len(list(asked_from.iterdir()))}"
            work.mkdir()
            (work / "miter.il").write_text("kept")
            return ask(pathlib.Path("g"), pathlib.Path("h"), "synth -noabc", 4, [], 1, work), asked
        finally:
            globals()["run_case"], globals()["run_yosys"] = real_run_case, real_run_yosys

    out_of_time = {"verdict": "timeout", "seconds": 1.0, "error": "", "reached_solver": True}
    proved_row = {"verdict": "proved", "seconds": 1.0, "error": "", "reached_solver": True}
    found_row = {"verdict": "counterexample", "seconds": 1.0, "error": "", "reached_solver": True}
    broken_row = {"verdict": "error", "seconds": 1.0, "error": "ERROR: no", "reached_solver": False}
    got, asked = scripted(proved_row, [])
    check("S58 a proof at the bound asks nothing smaller, and its depth is the bound", got["verdict"] == "proved" and got["proved_cycles"] == 4 and asked == [])
    got, asked = scripted(out_of_time, [proved_row])
    check("S59 a timeout stays a timeout, with the depth a proof reached, and asks no further once one has",
          got["verdict"] == "timeout" and got["proved_cycles"] == 2 and asked == ["cycles-2"] and got["seconds"] == 2.0)
    got, asked = scripted(out_of_time, [out_of_time, found_row])
    check("S60 a difference at a smaller bound is a counterexample, and says where",
          got["verdict"] == "counterexample" and got["found_at_cycles"] == 1 and got["proved_cycles"] == 0 and asked == ["cycles-2", "cycles-1"])
    got, asked = scripted(out_of_time, [out_of_time, out_of_time])
    check("S61 no answer anywhere reads as no answer, with no depth", got["verdict"] == "timeout" and got["proved_cycles"] == 0 and len(asked) == 2)
    got, asked = scripted(out_of_time, [broken_row])
    check("S62 an error at a smaller bound is never a proof, and is reported", got["verdict"] == "timeout" and got["proved_cycles"] == 0 and got["error"] == "ERROR: no" and asked == ["cycles-2"])
    got, asked = scripted({**out_of_time, "reached_solver": False}, [proved_row])
    check("S63 a build that never reached its solver asks nothing smaller, since nothing was built to ask", got["proved_cycles"] == 0 and asked == [])
    check("S64 the built miter does not outlive the question", not list(asked_from.glob("*/miter.il")))
    (asked_from / "m" / "cycles-1").mkdir(parents=True)
    check("S65 a model left at a smaller bound is found", models_under(asked_from / "m") == [asked_from / "m", asked_from / "m" / "cycles-1"])
    seen: dict[str, object] = {}

    def fake_run(argv: list[str], **kwargs: object) -> subprocess.CompletedProcess:
        seen.update(kwargs)
        return subprocess.CompletedProcess(argv, 0, "SAT proof finished - no model found: SUCCESS!\nSolving problem with 1 variables", "")

    subprocess.run = fake_run
    try:
        answered = run_yosys(asked_from / "none.ys", 7, asked_from)
    finally:
        subprocess.run = real_run
    check("S66 the limit is the solver's: a build has its own on top of it", seen["timeout"] == 7 + BUILD_LIMIT and answered["verdict"] == "proved" and answered["reached_solver"] is True)

    def killed_run(argv: list[str], **kwargs: object) -> subprocess.CompletedProcess:
        raise subprocess.TimeoutExpired(argv, 1, output=b"building and not solving")

    subprocess.run = killed_run
    try:
        killed = run_yosys(asked_from / "none.ys", 7, asked_from)
    finally:
        subprocess.run = real_run
    check("S67 a run killed in its build reads as a timeout that never reached the solver", killed["verdict"] == "timeout" and killed["reached_solver"] is False)
    question = question_script(pathlib.Path("m.il"), 2, ["rst_n"], 30, START_ZERO, pathlib.Path("v.vcd"))
    whole = equiv_script(pathlib.Path("g.sv"), pathlib.Path("h.sv"), "synth -noabc", 2, ["rst_n"], 30, START_ZERO, pathlib.Path("v.vcd"), pathlib.Path("m.il"))
    sat_line = sat_command(2, ["rst_n"], 30, START_ZERO, pathlib.Path("v.vcd"))
    check("S68 a smaller bound asks the same question on the same miter", sat_line in question and sat_line in whole and 'read_rtlil "m.il"' in question and 'write_rtlil "m.il"' in whole
          and whole.index("write_rtlil") < whole.index("sat -verify"))
    shutil.rmtree(asked_from, ignore_errors=True)
    if shutil.which("yosys"):
        plan = ywc.plans_from_source(ywc.DOWNSTREAM.read_text(encoding="utf-8"))["without-abc"]
        work = SCRATCH.parent / "rtl-netlist-equiv-selftest"
        shutil.rmtree(work, ignore_errors=True)
        rows = instrument_checks(plan, work)
        for row in rows:
            check(f"S18 on the real tool: {row['name']} (zero {row['zero']}, unknown {row['unknown']}, replay {row['replay']})", row["ok"])
        direct = replay_only_checks(plan, work / "direct")
        for row in direct:
            check(f"S40 on the real tools: {row['name']} reads {row['verdict']}: {row['why']}", row["ok"])
        for row in bound_checks(plan, work / "bounds"):
            check(f"S69 on the real tool: {row['name']}: {row['why']}", row["ok"])
        relative = (work / "relative").relative_to(pathlib.Path.cwd()) if work.is_relative_to(pathlib.Path.cwd()) else None
        if relative is not None:
            relative.mkdir(parents=True)
            (relative / "t.sv").write_text("module t(input logic clk, input logic [1:0] a, output logic [1:0] o);\n    assign o = a;\nendmodule\n")
            plain_bench, _, _ = replay_bench("t", {"in_clk": {1: "0"}, "in_a": {1: "10"}, "gold_o": {1: "xx"}}, {"clk": 1})
            (relative / "bench.sv").write_text(plain_bench)
            try:
                from_relative = simulate_two_state(relative / "t.sv", relative / "bench.sv", relative / "run", 1, 1)
                why = f"{len(from_relative)} runs, step 1 reads {from_relative[0][1]}"
                ok = len(from_relative) == len(TWO_STATE_STARTS) and all(run[1] == ["10"] for run in from_relative)
            except ValueError as exc:
                why, ok = str(exc)[:120], False
            check(f"S72 the second simulator runs from a relative directory: {why}", ok)
        else:
            check("S72 the self-test runs from the checkout, so a relative directory can be tried", False)
        mixed = work / "mixed-edge"
        mixed.mkdir()
        source = """module mixed(input logic clk, input logic clk_n, input logic rst_n, input logic d,
                            output logic o);
    logic first, crossing;
    always_ff @(posedge clk or negedge rst_n) begin
        if (!rst_n) first <= 0;
        else first <= d;
    end
    always_ff @(negedge clk_n or negedge rst_n) begin
        if (!rst_n) begin
            crossing <= 0;
            o <= 0;
        end else begin
            crossing <= first;
            o <= crossing;
        end
    end
endmodule
"""
        stimulus = {f"in_{name}": dict(enumerate(bits, 1))
                    for name, bits in {"clk": "0", "clk_n": "0", "rst_n": "0111111", "d": "0110000"}.items()}
        expected = dict(enumerate("0000110", 1))
        stimulus["gold_o"] = expected
        rtl, bench = mixed / "mixed.sv", mixed / "bench.sv"
        rtl.write_text(source)
        text, names, steps = replay_bench("mixed", stimulus, replay_clocks(source, stimulus))
        bench.write_text(text)
        try:
            trace = simulate([rtl], bench, mixed / "rtl", steps, len(names))
            check(f"S83 mixed clock edges advance together: {trace}",
                  trace == {step: [bit] for step, bit in expected.items()})
        except ValueError as exc:
            check(f"S83 mixed clock edge replay could not run: {exc}", False)
        reread = work / "reread"
        reread.mkdir()
        (reread / "g.sv").write_text("module t(input logic clk, input logic rst_n, input logic [3:0] a, output logic [3:0] o);\n    assign o = a + 4'd1;\nendmodule\n")
        (reread / "h.sv").write_text("module t(input logic clk, input logic rst_n, input logic [3:0] a, output logic [3:0] o);\n    assign o = a + 4'd2;\nendmodule\n")
        answers = {}
        for gate in ("g", "h"):
            direct_answer = run_case(reread / "g.sv", reread / f"{gate}.sv", plan, 2, ["rst_n"], 20, reread / f"{gate}-whole", miter=reread / f"{gate}.il")
            (reread / f"{gate}-again").mkdir()
            script_again = reread / f"{gate}-again" / "q.ys"
            script_again.write_text(question_script(reread / f"{gate}.il", 2, ["rst_n"], 20, START_ZERO, None))
            answers[gate] = (direct_answer["verdict"], run_yosys(script_again, 20, reread / f"{gate}-again")["verdict"])
        check(f"S70 a miter read back answers as the one built, both ways: {answers}", answers == {"g": ("proved", "proved"), "h": ("counterexample", "counterexample")})
        # The real path with the second simulator broken: a build that "works" and leaves nothing to run. It reads a lead and ends no census.
        broken = work / "second-run-broken"
        (broken / "bin").mkdir(parents=True)
        (broken / "bin" / "verilator").write_text("#!/bin/bash\nexit 0\n")
        (broken / "bin" / "verilator").chmod(0o755)
        os.environ["PATH"] = f"{broken / 'bin'}{os.pathsep}{was_path}"
        got = replay_only_checks(plan, broken / "cases")[1]
        os.environ["PATH"] = was_path
        check(f"S50 a second run that cannot start leaves a lead, and says why: {got['why']}",
              got["verdict"] == "lead" and ("the second run could not say" in got["why"] or got["why"].startswith("they agree")))
        no_sim = work / "no-simulator"
        (no_sim / "bin").mkdir(parents=True)
        (no_sim / "bin" / "yosys").write_text(f'#!/bin/bash\nexec "{shutil.which("yosys")}" "$@"\n')
        (no_sim / "bin" / "yosys").chmod(0o755)
        os.environ["PATH"] = str(no_sim / "bin")
        got = replay_only_checks(plan, no_sim / "cases")[1]
        os.environ["PATH"] = was_path
        check(f"S55 no simulator leaves a lead, and says why: {got['why'][:70]}", got["verdict"] == "lead" and got["why"].startswith("not replayed: "))
        unit = work / "unit"
        unit.mkdir()
        (unit / "t.sv").write_text("module t(input logic clk, input logic rst_n, input logic [7:0] a, output logic [7:0] o);\n    assign o = a ^ 8'h5a;\nendmodule\n")
        (unit / "m.sv").write_text(OPT_MUXTREE_MISCOUNT)
        def json_out(*argv: str) -> tuple[int, dict]:
            done = subprocess.run([sys.executable, str(pathlib.Path(__file__).resolve()), *argv], capture_output=True, text=True, timeout=900)
            return done.returncode, json.loads(done.stdout.splitlines()[-1])
        code, clean = json_out("--design", str(unit / "t.sv"), "--work", str(unit / "clean"), "--plant", "--cycles", "2", "--limit", "20")
        check("S51 --design answers for both plans, states its bound, and a plant reads confirmed",
              code == 0 and [r["verdict"] for r in clean["rows"]] == ["proved", "proved"] and [r["plan"] for r in clean["rows"]] == ["without-abc", "with-abc"]
              and clean["cycles"] == 2 and clean["limit_s"] == 20 and clean["control"]["replay"]["verdict"] == "confirmed")
        (unit / "packed.sv").write_text(packed)
        code, packed_result = json_out("--design", str(unit / "packed.sv"), "--work", str(unit / "packed"),
                                        "--plant", "--cycles", "2", "--limit", "20")
        packed_replay = (packed_result.get("control") or {}).get("replay", {})
        witness = packed_replay.get("first_difference") or {}
        check("--design confirms the planted field and identifies its packed output bit",
              code == 0 and [row["verdict"] for row in packed_result["rows"]] == ["proved", "proved"]
              and packed_replay.get("verdict") == "confirmed" and (witness.get("output"), witness.get("bit")) == ("o", 4))
        code, bug = json_out("--design", str(unit / "m.sv"), "--work", str(unit / "bug"), "--cycles", "2", "--limit", "20")
        check("S52 --design carries a counterexample and its replay in the JSON, and exits 0, since it is a verdict and not a floor",
              code == 0 and bug["control"] is None and all(r["verdict"] in ("counterexample", "proved") for r in bug["rows"])
              and all(r["replay"]["verdict"] == "confirmed" for r in bug["rows"] if r["verdict"] == "counterexample"))
        check("a confirmed opt_muxtree counterexample names the nested pass on both plans",
              all(r["replay"].get("localization", {}).get("pass") == "opt_muxtree"
                  for r in bug["rows"] if r["verdict"] == "counterexample"))
        staged = localization_check(unit / "localization").get("localization", {})
        check("a skipped checkpoint stays visible and a later plant names its own pass",
              staged.get("verdict") == "observed_difference" and staged.get("pass") == "plant"
              and any(stage["pass"] == "unsimulatable" for stage in staged["skipped"]))
        code, held = json_out("--instruments", "--work", str(unit / "instruments"))
        check("S53 --instruments holds, counts 20 small designs, and names what this host carries",
              code == 0 and held["small_designs"] == 20 and held["wrong"] == [] and isinstance(held["known_tool_bugs"], list))
        from unittest.mock import patch
        hierarchical = unit / "instruments" / "hierarchy" / "gold.sv"
        stalled = {"verdict": "timeout", "seconds": 0, "proved_cycles": 1, "error": "whole-design timeout"}
        with patch.object(sys.modules[__name__], "ask", return_value=stalled):
            fallback = verify_plan(hierarchical, hierarchical.read_text(), "synth -noabc", 3, ["rst_n"], 5, unit / "fallback")
        check("a timeout becomes a hierarchical proof only after every cut module proves",
              fallback["verdict"] == "proved_hierarchical" and fallback["proved_cycles"] == 3
              and fallback["hierarchical"]["checked"] == fallback["hierarchical"]["proved"] == 2 and "error" not in fallback)
        # A plant that changes nothing must read as proved, and that has to stop the run, or a proof here means nothing.
        real_plant = globals()["plant_mismatch"]
        globals()["plant_mismatch"] = lambda source: source
        stdout = io.StringIO()
        with contextlib.redirect_stdout(stdout):
            floored = design_json([unit / "t.sv"], 2, 20, unit / "floor", True)
        globals()["plant_mismatch"] = real_plant
        check("S56 --design stops on a plant that reads as proved, and says why", floored == 2 and "read as proved" in stdout.getvalue())
        # So must a plant that reads as proved at a smaller bound, since a plant differs from its first step.
        real_ask = globals()["ask"]

        def proves_a_plant(gold: pathlib.Path, gate: pathlib.Path, *args: object, **kwargs: object) -> dict:
            answered = real_ask(gold, gate, *args, **kwargs)
            return {**answered, "verdict": "timeout", "proved_cycles": 1} if gate.name == "broken.sv" else answered

        globals()["ask"] = proves_a_plant
        stdout = io.StringIO()
        with contextlib.redirect_stdout(stdout):
            shallow_floor = design_json([unit / "t.sv"], 2, 20, unit / "floor2", True)
        globals()["ask"] = real_ask
        check("S71 a plant proved at a smaller bound stops the run too", shallow_floor == 2 and "read as proved" in stdout.getvalue())
        for row in simulation_checks(plan, unit / "simulation"):
            check(row["name"], row["ok"])
        missing = subprocess.run([sys.executable, str(pathlib.Path(__file__).resolve()), "--design", str(unit / "t.sv")], capture_output=True, text=True, timeout=120)
        check("S54 --design with nowhere to write is refused", missing.returncode == 2 and "--work" in missing.stderr)
    else:
        print("SKIP  S18 yosys is not installed, so the small designs did not run")
    print(f"rtl-netlist-equiv self-test: {total - failures} of {total} rows passed")
    return 1 if failures else 0


def bound_checks(plan: str, work: pathlib.Path) -> list[dict]:
    """A question that cannot answer at its bound and can below it, on the real tool."""
    work.mkdir(parents=True, exist_ok=True)
    (work / "hard.sv").write_text(HARD_ONLY_AT_FOUR)
    hard = ask(work / "hard.sv", work / "hard.sv", plan, 4, ["rst_n"], 3, work / "hard")
    return [{"name": "no answer at the bound, a proof at half of it", "verdict": hard["verdict"], "proved_cycles": hard["proved_cycles"],
             "why": f"read {hard['verdict']} with proved_cycles {hard['proved_cycles']}", "ok": hard["verdict"] == "timeout" and hard["proved_cycles"] == 2}]


def hierarchy_checks(plan: str, work: pathlib.Path) -> list[dict]:
    child = ("module child(input logic clk, input logic rst_n, input logic a, output logic y);\n"
             "always_ff @(posedge clk or negedge rst_n) if (!rst_n) y <= 0; else y <= a;\n"
             "endmodule\n")
    top = ("module top(input logic clk, input logic rst_n, input logic a, output logic y);\n"
           "child u(.clk(clk), .rst_n(rst_n), .a(a), .y(y));\n"
           "endmodule\n")
    work.mkdir(parents=True, exist_ok=True)
    gold, gate = work / "gold.sv", work / "gate.sv"
    gold.write_text(child + top)
    parent_output = top.replace("child u(", "logic child_y;\n    child u(").replace(
        ".y(y));", ".y(child_y));\n    assign y = ~child_y;")
    cases = [
        ("the matched hierarchy proves at every module", child + top, (2, 2, None), None),
        ("a mismatch inside the child remains visible",
         child.replace("y <= a", "y <= ~a") + top, (1, 0, "\\child"), "y"),
        ("a mismatch in the parent's output remains visible",
         child + parent_output, (2, 1, "\\top"), "y"),
        ("an input wired differently at the parent remains visible",
         child + top.replace(".a(a)", ".a(~a)"), (2, 1, "\\top"), "u_cut_a"),
        ("a removed child cannot give a hierarchical proof",
         child + top.replace("child u(.clk(clk), .rst_n(rst_n), .a(a), .y(y));", "assign y = a;"), (0, 0, None), None),
    ]
    rows = []
    for index, (name, source, counts_and_module, output) in enumerate(cases):
        gate.write_text(source)
        got = prove_hierarchy(gold, gate, plan, 3, 5, work / f"case-{index}", original_source=child + top)
        replayed = got.get("replay", {})
        rows.append({"name": name, **got, "ok": (got["checked"], got["proved"], got["first_difference"]) == counts_and_module
                     and bool(got["reason"]) == (got["checked"] != got["proved"] or got["checked"] == 0)
                     and replayed.get("verdict") == ("confirmed" if output else None)
                     and (replayed.get("first_difference") or {}).get("output") == output})

    gate.write_text(child + top.replace(".a(a)", ".a(~a)"))
    prefixed = "`default_nettype none\n" + child + top
    gold.write_text(prefixed)
    unsupported = prove_hierarchy(gold, gate, plan, 3, 5, work / "unsupported", original_source=prefixed)
    replayed = unsupported.get("replay", {})
    rows.append({"name": "an unsupported source rewrite keeps a lead", **unsupported,
                 "ok": replayed.get("verdict") == "lead" and "depends on preprocessing" in replayed.get("reason", "")})

    body = ("module child(input logic clk, input logic [7:0] a, output logic [7:0] o, output logic [7:0] p);\n"
            "assign p = a;\n{}\nendmodule\n")
    parent = ("module top(input logic clk, input logic [7:0] a, output logic [7:0] o, output logic [7:0] p);\n"
              "child u(.clk(clk), .a(a), .o(o), .p(p));\nendmodule\n")
    _, unknown_rtl, unknown_netlist, _, _ = INSTRUMENT_CASES[2]
    original = body.format(unknown_rtl) + parent
    gold.write_text(original)
    gate.write_text(body.format(unknown_netlist) + parent)
    refined = prove_hierarchy(gold, gate, plan, 3, 5, work / "unknown", original_source=original)
    rows.append({"name": "a local unknown refinement needs a caught plant", **refined,
                 "ok": refined.get("refined_unknown") == ["\\child"] and refined["first_difference"] is None})

    bug_rtl = OPT_MUXTREE_MISCOUNT + (
        "module top(input logic clk, input logic rst_n, input logic [6:0] a, output logic [6:0] o);\n"
        "t u(.clk(clk), .rst_n(rst_n), .a(a), .o(o));\nendmodule\n")
    gold.write_text(bug_rtl)
    bug = prove_hierarchy(gold, gold, plan, 3, 5, work / "nested-bug", original_source=bug_rtl)
    replayed = bug.get("replay", {})
    bit = (replayed.get("first_difference") or {}).get("bit")
    rows.append({"name": "opt_muxtree inside a child agrees or replays bit 1", **bug,
                 "ok": bug["proved"] == bug["checked"] == 2 or (bug["first_difference"] == "\\t"
                       and replayed.get("verdict") == "confirmed" and bit == 1)})
    gold.write_text(child + top)
    return rows


def all_instruments(plan: str, work: pathlib.Path) -> list[dict]:
    """Every small design with a known answer, on the real tools. Any row not `ok` means the bench is wrong."""
    return (instrument_checks(plan, work) + replay_only_checks(plan, work / "direct")
            + bound_checks(plan, work / "bounds") + hierarchy_checks(plan, work / "hierarchy")
            + simulation_checks(plan, work / "simulation"))


def simulation_checks(plan: str, work: pathlib.Path) -> list[dict]:
    """After a simulated proof timeout, the real synthesis and simulation instruments must still answer correctly."""
    work.mkdir(parents=True, exist_ok=True)
    declaration = "module t(input logic [159:0] a, output wire [159:0] o);\n"
    source = declaration + "assign o = a;\nendmodule\n"
    gold, gate = work / "gold.sv", work / "gate.sv"
    gold.write_text(source)
    timeout = {"verdict": "timeout", "seconds": 3.0, "proved_cycles": 2, "reached_solver": True}
    rows = []
    for label, rhs, verdict, defined in (("agreement", "a", "simulated_agree", SIMULATION_STEPS * 160),
                                        ("inversion", "~a", "counterexample", SIMULATION_STEPS * 160),
                                        ("all unknown", "'x", "timeout", 0)):
        gold_text = declaration + "assign o = 'x;\nendmodule\n" if defined == 0 else source
        gold.write_text(gold_text)
        gate.write_text(declaration + f"assign o = {rhs};\nendmodule\n")
        got = after_timeout(dict(timeout), gold, gate, gold_text, plan, 4, 3, work / label)
        sample = got["simulation"]
        ok = (got["verdict"] == verdict and got["proved_cycles"] == 2 and sample.get("defined_bits") == defined
              and sample.get("steps") == SIMULATION_STEPS
              and (verdict != "counterexample" or got["replay"]["verdict"] == "confirmed"))
        rows.append({"name": f"sampled simulation after timeout: {label}", "why": sample["reason"], "ok": ok})
    return rows


def known_tool_bugs(rows: list[dict]) -> list[str]:
    """What the small designs say about this host's tools, so a reader can weigh a `confirmed`."""
    return ["yosys opt_muxtree miscount, fixed in 0.69"] if any(r["name"] == "the shape Yosys 0.68 miscompiles" and r["verdict"] == "confirmed" for r in rows) else []


def instruments_json(work: pathlib.Path) -> int:
    """The floor for a run that measures one design at a time. Exit `0` holds and `2` does not, and a reader gets the reason either way."""
    plan = ywc.plans_from_source(ywc.DOWNSTREAM.read_text(encoding="utf-8"))["without-abc"]
    rows = all_instruments(plan, work)
    wrong = [r for r in rows if not r["ok"]]
    print(json.dumps({"small_designs": len(rows), "wrong": [r["name"] for r in wrong], "known_tool_bugs": known_tool_bugs(rows)}))
    return 2 if wrong else 0


def design_json(files: list[pathlib.Path], cycles: int, limit: int, work: pathlib.Path, plant: bool) -> int:
    """One unit through both plans, as JSON, and a plant if asked. Exit `2` only for a floor: a counterexample is a verdict in the JSON."""
    if not files:
        print(json.dumps({"error": "no design files"}))
        return 2
    plans = ywc.plans_from_source(ywc.DOWNSTREAM.read_text(encoding="utf-8"))
    work.mkdir(parents=True, exist_ok=True)
    source = "\n".join(path.read_text(encoding="utf-8") for path in files)
    joined = work / "joined.sv"
    joined.write_text(source)
    resets = resets_in(source)
    rows = []
    for mode, plan in plans.items():
        result = verify_plan(joined, source, plan, cycles, resets, limit, work / mode)
        rows.append({"plan": mode, **result})
    control = None
    broken_text = plant_mismatch(source) if plant else None
    if broken_text:
        broken = work / "broken.sv"
        broken.write_text(broken_text)
        plan = plans["without-abc"]
        control_work = work / "control"
        result = after_timeout(ask(joined, broken, plan, cycles, resets, limit, control_work),
                               joined, broken, source, plan, cycles, limit, control_work)
        control = {"plan": "without-abc", **result}
        if planted_proved(result):
            print(json.dumps({"error": "a planted mismatch read as proved, so no proof here means anything", "control": control}))
            return 2
        if result["verdict"] == "counterexample" and "replay" not in result:
            run_case(joined, broken, plan, result.get("found_at_cycles", cycles), resets, limit, work / "control-unknown", start=START_UNKNOWN)
            control["replay"] = replay(joined, broken, source, plan, [work / "control-unknown", *models_under(work / "control")], work / "control-replay")
    print(json.dumps({"cycles": cycles, "limit_s": limit, "rows": rows, "control": control}))
    return 0


def replay_floor(controls: list[dict]) -> None:
    """A plant on an output the RTL leaves unknown is a fair lead, so one is not a floor. None confirmed anywhere is."""
    if not any(c.get("replay", {}).get("verdict") == "confirmed" for c in controls):
        raise Floor(f"no planted mismatch was confirmed in a simulator, so a replay here means nothing: {controls}")


def census(seeds: int, cycles: int, limit: int, profiles: list[str],
           *, progress_stream: TextIO) -> tuple[list[dict], dict]:
    if shutil.which("yosys") is None:
        raise Floor("yosys is not installed")
    subprocess.run(["cargo", "build", "--release", "--bin", "anvil", "--quiet"], cwd=ROOT, check=True, timeout=1800)
    plans = ywc.plans_from_source(ywc.DOWNSTREAM.read_text(encoding="utf-8"))
    configs = hunt_sweep.derive_all(BINARY, profiles)
    shutil.rmtree(SCRATCH, ignore_errors=True)
    SCRATCH.mkdir(parents=True)
    wrong = [r for r in all_instruments(plans["without-abc"], SCRATCH / "instruments") if not r["ok"]]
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
                result = verify_plan(joined, source, plan, cycles, resets, limit, out / mode)
                rows.append({"profile": profile, "seed": seed, "plan": mode, "bytes": len(source), **result})
                progress.write(json.dumps(rows[-1]) + "\n")
                progress.flush()
                replayed = f" replay {result['replay']['verdict']}: {result['replay']['reason']}" if "replay" in result else ""
                shallower = f" (proved to {result['proved_cycles']})" if result["verdict"] == "timeout" and result["proved_cycles"] else ""
                print(f"{profile}/{seed} {mode}: {result['verdict']}{shallower} {result['seconds']}s{replayed}",
                      file=progress_stream, flush=True)
            if not controlled:
                broken_text = plant_mismatch(source)
                if broken_text:
                    broken = out / "broken.sv"
                    broken.write_text(broken_text)
                    plan = plans["without-abc"]
                    control_work = out / "control"
                    result = after_timeout(ask(joined, broken, plan, cycles, resets, limit, control_work),
                                           joined, broken, source, plan, cycles, limit, control_work)
                    controls.append({"profile": profile, "seed": seed, **result})
                    progress.write(json.dumps({"control": True, **controls[-1]}) + "\n")
                    progress.flush()
                    if planted_proved(result):
                        raise Floor(f"a planted mismatch read as proved, so no proof here means anything: {controls[-1]}")
                    if result["verdict"] == "counterexample":
                        if "replay" not in result:
                            again = run_case(joined, broken, plan, result.get("found_at_cycles", cycles), resets, limit, out / "control-unknown", start=START_UNKNOWN)
                            # The output may be one the RTL leaves unknown, which this question ignores.
                            controls[-1]["unknown_start"] = again["verdict"]
                            controls[-1]["replay"] = replay(joined, broken, source, plan, [out / "control-unknown", *models_under(out / "control")], out / "control-replay")
                        print(f"{profile}/{seed} planted mismatch: {controls[-1]['replay']['verdict']}: "
                              f"{controls[-1]['replay']['reason']}", file=progress_stream, flush=True)
                        progress.write(json.dumps({"control": True, **controls[-1]}) + "\n")
                        progress.flush()
                    controlled = result["verdict"] == "counterexample"
            if not any(r["verdict"] == "counterexample" and r["profile"] == profile and r["seed"] == seed for r in rows):
                shutil.rmtree(out, ignore_errors=True)
    if not rows:
        raise Floor("no case ran")
    if not any(c["verdict"] == "counterexample" for c in controls):
        raise Floor(f"no planted mismatch was caught, so a proof here means nothing: {controls or 'no control ran'}")
    replay_floor(controls)
    return rows, {"controls": controls, "plans": list(plans)}


def census_coverage(rows: list[dict], profiles: list[str], plans: list[str],
                    seeds: int, cycles: int) -> dict:
    """Keep distinct seed verdicts by profile, plan and scope of evidence."""
    cohorts = collections.defaultdict(dict)
    for row in rows:
        cohorts[row["profile"], row["plan"]][row["seed"]] = row

    coverage = {}
    for profile in profiles:
        coverage[profile] = {}
        for plan in plans:
            observed = cohorts[profile, plan].values()
            counts = collections.Counter(row["verdict"] for row in observed)
            direct = sum(row["verdict"] == "proved" and row["proved_cycles"] >= cycles for row in observed)
            hierarchical = sum(
                row["verdict"] == "proved_hierarchical" and row["proved_cycles"] >= cycles
                for row in observed
            )
            refinements = sum(
                row["verdict"] == "refines_unknown" and row.get("found_at_cycles", cycles) >= cycles
                for row in observed
            )
            sampled, counterexamples = counts["simulated_agree"], counts["counterexample"]
            resolved = direct + hierarchical + refinements + sampled + counterexamples
            cohort = {
                "requested_seeds": seeds,
                "missing_seeds": seeds - len(observed),
                "direct_proofs_at_requested_bound": direct,
                "hierarchical_proofs_at_requested_bound": hierarchical,
                "refinements_at_requested_bound": refinements,
                "smaller_bound_proofs": sum(0 < row.get("proved_cycles", 0) < cycles for row in observed),
                "sampled_agreements": sampled,
                "counterexamples": counterexamples,
                "unresolved_seeds": len(observed) - resolved,
                "verdict_counts": dict(counts),
            }
            if counterexamples == 0:
                cohort["zero_counterexample_sensitivity"] = hunt_sweep.detection_sensitivity(direct)
            coverage[profile][plan] = cohort
    return coverage


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("--seeds", type=int, default=5)
    parser.add_argument("--cycles", type=int, default=4)
    parser.add_argument("--limit", type=int, default=30, help="seconds for the solver, per question: a build has its own limit")
    parser.add_argument("--profiles", help="comma-separated subset of hunt_sweep's profiles")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--design", nargs="+", type=pathlib.Path, help="one unit's files, for tool_matrix: answers as JSON")
    parser.add_argument("--instruments", action="store_true", help="the small designs alone, for tool_matrix: answers as JSON")
    parser.add_argument("--work", type=pathlib.Path, help="where --design and --instruments write")
    parser.add_argument("--plant", action="store_true", help="with --design, also plant a mismatch and read what it does")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.instruments or args.design:
        if args.work is None:
            parser.error("--design and --instruments need --work")
        if args.instruments:
            return instruments_json(args.work)
        return design_json(args.design, args.cycles, args.limit, args.work, args.plant)
    profiles = args.profiles.split(",") if args.profiles else [p for p in hunt_sweep.PROFILES if p not in SKIP_PROFILES]
    try:
        rows, extra = census(args.seeds, args.cycles, args.limit, profiles,
                             progress_stream=sys.stderr if args.json else sys.stdout)
    except Floor as exc:
        print(f"rtl-netlist-equiv: FLOOR: {exc}", file=sys.stderr)
        return 2
    tally = collections.Counter(r["verdict"] for r in rows)
    by_profile = collections.defaultdict(collections.Counter)
    for r in rows:
        by_profile[r["profile"]][r["verdict"]] += 1
    summary = {"cases": len(rows), "cycles": args.cycles, "limit_s": args.limit, "tally": dict(tally),
               "proved_shallower": collections.Counter(r["proved_cycles"] for r in rows if r["verdict"] == "timeout" and r["proved_cycles"]),
               "never_reached_solver": sum(1 for r in rows if r["verdict"] == "timeout" and not r["reached_solver"]),
               "refines_unknown": [r for r in rows if r["verdict"] == "refines_unknown"],
               "by_profile": {k: dict(v) for k, v in sorted(by_profile.items())},
               "by_profile_and_plan": census_coverage(rows, profiles, extra["plans"], args.seeds, args.cycles),
               "controls": extra["controls"],
               "counterexamples": [r for r in rows if r["verdict"] == "counterexample"],
               "confirmed": [r for r in rows if r.get("replay", {}).get("verdict") == "confirmed"],
               "errors": [r for r in rows if r["verdict"] == "error"][:20]}
    (SCRATCH / "summary.json").write_text(json.dumps({"summary": summary, "rows": rows}, indent=1))
    if args.json:
        print(json.dumps(summary, indent=1))
    else:
        print(f"rtl-netlist-equiv: {dict(tally)} over {len(rows)} cases, within {args.cycles} cycles")
        for profile, plans in summary["by_profile_and_plan"].items():
            for plan, cohort in plans.items():
                print(f"  {profile} {plan} across {cohort['requested_seeds']} seeds. "
                      f"Whole-design proofs {cohort['direct_proofs_at_requested_bound']}, "
                      f"hierarchical proofs {cohort['hierarchical_proofs_at_requested_bound']}, "
                      f"refinements {cohort['refinements_at_requested_bound']}, "
                      f"smaller proofs {cohort['smaller_bound_proofs']}, "
                      f"sampled agreements {cohort['sampled_agreements']}, "
                      f"counterexamples {cohort['counterexamples']}, "
                      f"unresolved {cohort['unresolved_seeds']}, missing {cohort['missing_seeds']}.")
                if sensitivity := cohort.get("zero_counterexample_sensitivity"):
                    print(f"    Whole-design proof cohort. {hunt_sweep.sensitivity_description(sensitivity)}")
    return 1 if tally.get("counterexample") else 0


if __name__ == "__main__":
    sys.exit(main())
