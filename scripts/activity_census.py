#!/usr/bin/env python3
"""How much of a generated design moves? Per profile, the nets that never change after reset, and why.

`TRUST-HARDENING.35`. A net that never moves cannot reveal a wrong value, so this bounds what every oracle here can see:
simulator agreement and an equivalence proof both say little about logic that holds one value. A file's size says even
less. Nothing else reports this.

THE STIMULUS IS STATED, BECAUSE THE ANSWER DEPENDS ON IT. Each design runs in Icarus under the testbench `--diff-sim` uses,
from the same defined start, for `--vectors` samples: all-zeros, all-ones, walking-1, then seeded pseudo-random. So
"never moved" means under this stimulus, which is a lead and not a proof.

THE SPLIT SAYS WHOSE PROBLEM IT IS. Each net that never moved is looked up in the netlist Yosys writes through the harness's
own plan. `constant`: Yosys drives it from a literal, so no stimulus can move it there, which points at the generator.
`computed`: Yosys still computes it, so a stimulus might, as with `a == 64'h...`, which points at the stimulus. `gone`: Yosys
removed it, as unused or an alias of another net, which says nothing either way. `constant` can undercount for that reason.

A MEMORY GETS ITS OWN ROW. `live` requires a change between fully defined read values after reset. An unchanging nonzero
read and unresolved reads are separate. If the read stays at a defined zero, sampled ports can explain why: `never written`,
`only zero written`, or `never reads a word written non-zero`. Unresolved port samples receive their own reasons.

A RUN MEASURES NOTHING IF IT CANNOT FAIL. A small design with one net of each kind goes through the real tools first, and a
wrong answer is a floor, and so is an empty denominator. Exit `0` measured, `2` a floor.

NOT A GATE: it builds and shells out, and a full run takes over ten minutes. Scratch goes under
`.cache/scratch/activity-census/`, in a separate directory for each run.
"""

from __future__ import annotations

import argparse
import collections
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

import hunt_sweep  # noqa: E402
import rtl_netlist_equiv as rne  # noqa: E402
import yosys_warning_census as ywc  # noqa: E402

SCRATCH = ROOT / ".cache" / "scratch" / "activity-census"
BINARY = ROOT / "target" / "release" / "anvil"
BENCH = ROOT / "target" / "release" / "examples" / "diff_sim_bench"
DEFAULT_EXCLUSIONS = {"sv2023-upopts": "Icarus cannot parse union soft"}
PLAN = "without-abc"
# The harness holds reset through 4 rising edges, then waits 2 more, before its first vector.
FIRST_RISE_AFTER_RESET = 5


class Floor(Exception):
    """A condition under which the run's numbers would mean nothing."""


def parse_vcd(path: pathlib.Path) -> dict[str, list[tuple[int, str]]]:
    """Each net's changes, by its full dotted name. Every alias of one code gets every change."""
    ids: dict[str, list[str]] = {}
    scope: list[str] = []
    series: dict[str, list[tuple[int, str]]] = {}
    time = 0
    for raw in path.open(errors="replace"):
        line = raw.strip()
        if not line:
            continue
        if line.startswith("$scope"):
            scope.append(line.split()[2])
        elif line.startswith("$upscope"):
            scope.pop()
        elif line.startswith("$var"):
            parts = line.split()
            full = ".".join([*scope, parts[4]])
            ids.setdefault(parts[3], []).append(full)
            series[full] = []
        elif line[0] == "#":
            time = int(line[1:])
        elif line[0] in "01xzXZ":
            for full in ids.get(line[1:], ()):
                series[full].append((time, line[0].lower()))
        elif line[0] in "bB":
            value, code = line[1:].split()
            for full in ids.get(code, ()):
                series[full].append((time, value.lower()))
    return series


def moved(events: list[tuple[int, str]], after: int) -> bool:
    """Did it hold more than one value from `after` on? What it held going in counts as the first."""
    inside = {value for time, value in events if time >= after}
    before = [value for time, value in events if time < after]
    return len(inside | set(before[-1:])) > 1


def reset_end(series: dict[str, list[tuple[int, str]]], vectors: int) -> int:
    """When reset is over. A combinational testbench has no clock and no reset to wait for."""
    clk = next((name for name in series if name.endswith("dut.clk")), None)
    if clk is None:
        return 0
    rises = [time for time, value in series[clk] if value == "1"]
    required = max(vectors, FIRST_RISE_AFTER_RESET + 1)
    if len(rises) < required:
        raise Floor(f"the testbench ran {len(rises)} clock edges, fewer than the {required} required")
    return rises[FIRST_RISE_AFTER_RESET]


def top_of(text: str) -> str:
    """The one module nothing instantiates."""
    span = rne.top_span(text)
    if span is None:
        raise Floor("no single top module")
    match = re.match(r"module\s+(\w+)", text[span[0]:span[1]])
    assert match is not None
    return match.group(1)


def split_still(still: list[str], netlist: str) -> collections.Counter:
    """Each net that never moved, by what the netlist does with it. VCD says tb.dut.u_1.x, and the netlist u_1.x."""
    constant = set(re.findall(r"^\s*assign\s+\\?(\S+)\s*=\s*\d+'[bdh][0-9a-fxz_]+\s*;", netlist, re.M))
    declared = set(re.findall(r"^\s*(?:wire|reg)(?:\s+\[[^\]]*\])?\s+\\?(\S+)\s*;", netlist, re.M))
    counts: collections.Counter = collections.Counter()
    for name in still:
        flat = name.split("tb.dut.", 1)[1]
        counts["constant" if flat in constant else "computed" if flat in declared else "gone"] += 1
    return counts


def sample(events: list[tuple[int, str]], times: list[int]) -> list[int | None]:
    """The value at each time, as a number, or None when it is not fully defined. Both lists are sorted."""
    out: list[int | None] = []
    index = 0
    value = None
    for time in times:
        while index < len(events) and events[index][0] <= time:
            value = events[index][1]
            index += 1
        out.append(None if value is None or set(value) & {"x", "z"} else int(value, 2))
    return out


def memory_reason(series: dict[str, list[tuple[int, str]]], name: str, times: list[int]) -> str:
    """Why this read register never left zero, from what its ports did before each rising edge."""
    if not times:
        return "no sampled edges"
    scope = name.rsplit(".", 1)[0]
    # A single-port memory reads through its one address.
    write_addr_trace = series.get(f"{scope}.waddr", [])
    read_addr_trace = series.get(f"{scope}.raddr", write_addr_trace)
    enables = sample(series.get(f"{scope}.we", []), times)
    if None in enables:
        return "write enable unresolved"
    if not any(enables):
        return "never written"
    write_data = sample(series.get(f"{scope}.wdata", []), times)
    write_addrs = sample(write_addr_trace, times)
    writes = {index: (write_addrs[index], write_data[index]) for index, enable in enumerate(enables) if enable}
    if any(data is None for _, data in writes.values()):
        return "write data unresolved"
    if any(addr is None for addr, _ in writes.values()):
        return "address unresolved"
    if all(data == 0 for _, data in writes.values()):
        return "only zero written"
    read_addrs = sample(read_addr_trace, times)
    if None in read_addrs:
        return "address unresolved"
    written = {}
    for index, addr in enumerate(read_addrs):
        # The read takes the word as it stood before this edge's write.
        if written.get(addr, 0) != 0:
            return "unexplained"
        if index in writes:
            write_addr, data = writes[index]
            written[write_addr] = data
    return "never reads a word written non-zero"


def memory_activity_reason(series: dict[str, list[tuple[int, str]]], name: str, after: int, rises: list[int]) -> str:
    """Classify the settled read values from reset end, then explain an observed steady zero."""
    events = series[name]
    times = [after, *(time for time, _ in events if time > after)]
    values = set(sample(events, times))
    if len(values - {None}) >= 2:
        return "live"
    if None in values:
        return "read values unresolved"
    if values != {0}:
        return "unchanging nonzero read"
    return memory_reason(series, name, rises)


def diagnostic(stderr: str, *, last: bool = False) -> str:
    """Select a tool diagnostic line and make repository paths relative."""
    lines = [line.strip() for line in stderr.replace(f"{ROOT}/", "").splitlines() if line.strip()]
    if not lines:
        return "no tool diagnostic"
    return lines[-1 if last else 0][:160]


def measure(text: str, plan: str, vectors: int, work: pathlib.Path) -> dict:
    """One design through the real tools. Raises Floor if the measurement itself failed."""
    work.mkdir(parents=True, exist_ok=True)
    joined = work / "joined.sv"
    joined.write_text(text)
    top = top_of(text)
    bench = subprocess.run([str(BENCH), str(joined), top, str(work), str(vectors)], capture_output=True, text=True, timeout=120)
    if bench.returncode == 3:
        return {"skipped": diagnostic(bench.stderr)}
    if bench.returncode:
        raise Floor(f"diff_sim_bench failed: {bench.stderr[-200:]}")
    dump = work / "dump.vcd"
    tb = (work / "tb.sv").read_text().rstrip()
    (work / "tb_dump.sv").write_text(tb[: -len("endmodule")] + f'    initial begin $dumpfile("{dump}"); $dumpvars(0, dut); end\nendmodule\n')
    compiled = subprocess.run(["iverilog", "-g2012", "-o", str(work / "d.vvp"), str(work / "dut_zeroed.sv"), str(work / "tb_dump.sv")], capture_output=True, text=True, timeout=600)
    if compiled.returncode:
        return {"skipped": f"icarus: {diagnostic(compiled.stderr)}"}
    ran = subprocess.run(["vvp", str(work / "d.vvp")], capture_output=True, text=True, timeout=900, cwd=work)
    if ran.returncode:
        raise Floor(f"vvp failed: {ran.stderr[-200:]}")
    series = parse_vcd(dump)
    if not series:
        raise Floor("the dump holds no nets")
    after = reset_end(series, vectors)
    nets = [name for name in series if name.rsplit(".", 1)[1] not in ("clk", "rst_n")]
    if not nets:
        raise Floor("no net to measure")
    still = [name for name in nets if not moved(series[name], after)]
    script = work / "net.ys"
    netlist = work / "net.v"
    script.write_text("\n".join([f'read_verilog -sv "{joined}"', "hierarchy -auto-top", *rne.plan_steps(plan), f'write_verilog -noattr "{netlist}"', ""]))
    yosys = subprocess.run(["yosys", "-q", "-s", str(script)], capture_output=True, text=True, timeout=900, env={**rne.os.environ, "TMPDIR": str(work)}, stdin=subprocess.DEVNULL)
    if yosys.returncode:
        return {"skipped": f"yosys: {diagnostic(yosys.stderr, last=True)}"}
    net_text = netlist.read_text()
    split = split_still(still, net_text)
    outputs = [f"tb.dut.{name}" for name in rne.top_outputs(text) if f"tb.dut.{name}" in series]
    outputs_still = [name for name in outputs if not moved(series[name], after)]
    row = {"nets": len(nets), "still": len(still), **{key: split.get(key, 0) for key in ("constant", "computed", "gone")},
           "outputs": len(outputs), "outputs_still": len(outputs_still), "outputs_constant": split_still(outputs_still, net_text).get("constant", 0), "bytes": len(text)}
    clk = next((name for name in series if name.endswith("dut.clk")), None)
    rises = [time - 1 for time, value in series[clk] if value == "1"] if clk else []
    reasons: collections.Counter = collections.Counter()
    for name in (n for n in series if re.search(r"\.memrd_\d+$", n)):
        reasons[memory_activity_reason(series, name, after, rises)] += 1
    row["memories"] = dict(reasons)
    dump.unlink()
    return row


KNOWN_ANSWERS = """module t (
    input logic clk,
    input logic rst_n,
    input logic [7:0] a,
    input logic [63:0] b,
    output logic [7:0] moves,
    output logic [7:0] literal,
    output logic [7:0] masked,
    output logic rare,
    output logic [7:0] q
);
    logic [7:0] flop;
    logic [7:0] rdata;
    logic [7:0] mem_0 [0:3];
    logic [7:0] memrd_0;
    logic we;
    logic [1:0] waddr;
    logic [1:0] raddr;
    logic [7:0] wdata;
    assign we = 1'b0;
    assign waddr = a[1:0];
    assign raddr = a[1:0];
    assign wdata = a;
    always_ff @(posedge clk) begin
        if (we) mem_0[waddr] <= wdata;
        memrd_0 <= mem_0[raddr];
    end
    assign rdata = memrd_0;
    assign moves = a ^ rdata;
    assign literal = 8'h5a;
    assign masked = a & 8'h00;
    assign rare = b == 64'h0123456789abcdef;
    always_ff @(posedge clk or negedge rst_n) begin
        if (!rst_n) flop <= 8'h00;
        else flop <= a;
    end
    assign q = flop;
endmodule
"""


def known_answers(plan: str, work: pathlib.Path) -> list[tuple[str, bool, str]]:
    """One net of each kind, through the real tools, against answers stated in advance."""
    row = measure(KNOWN_ANSWERS, plan, 32, work)
    netlist = (work / "net.v").read_text()
    constant = set(re.findall(r"^\s*assign\s+\\?(\S+)\s*=\s*\d+'[bdh][0-9a-fxz_]+\s*;", netlist, re.M))
    declared = set(re.findall(r"^\s*(?:wire|reg)(?:\s+\[[^\]]*\])?\s+\\?(\S+)\s*;", netlist, re.M))
    checks = [
        ("a literal output is constant in the netlist", "literal" in constant, ""),
        ("an output masked to zero is constant in the netlist", "masked" in constant, ""),
        ("a comparison the stimulus never satisfies is still computed", "rare" in declared and "rare" not in constant, ""),
        ("the top has 5 outputs, and 3 never move: literal, masked, rare", (row.get("outputs"), row.get("outputs_still")) == (5, 3), str(row)),
        ("of those, 2 are provably constant, and rare is not", row.get("outputs_constant") == 2, str(row)),
        ("a memory nothing writes reads as never written", row.get("memories") == {"never written": 1}, str(row.get("memories"))),
        ("some nets moved and some did not", 0 < row.get("still", 0) < row.get("nets", 0), str(row)),
    ]
    return checks


def self_test() -> int:
    failures = 0

    def check(label: str, ok: bool, detail: str = "") -> None:
        nonlocal failures
        print(f"{'PASS' if ok else 'FAIL'}  {label}" + (f"  {detail}" if detail and not ok else ""))
        failures += 0 if ok else 1

    check("S1 one value is not moved", not moved([(0, "0")], 0))
    check("S2 two values are moved", moved([(0, "0"), (5, "1")], 0))
    check("S3 a change only in reset is not moved", not moved([(0, "0"), (5, "1")], 10))
    check("S4 a change after reset against what it held going in is moved", moved([(0, "0"), (15, "1")], 10))
    check("S5 unknown to a value is moved, since it is a change", moved([(0, "x"), (5, "1")], 0))
    check("S6 no events is not moved", not moved([], 0))
    netlist = "  wire [7:0] \\u_1.x ;\n  wire y;\n  assign \\u_1.x  = 8'h00;\n  assign y = a & b;\n"
    split = split_still(["tb.dut.u_1.x", "tb.dut.y", "tb.dut.z"], netlist)
    check("S7 a net splits into constant, computed and gone", split == {"constant": 1, "computed": 1, "gone": 1}, str(split))
    check("S8 sampling holds the last value, and an unknown is no number", sample([(0, "x"), (5, "101")], [1, 5, 9]) == [None, 5, 5])
    check("S9 no clock means nothing to wait for", reset_end({"tb.dut.a": []}, 8) == 0)
    try:
        reset_end({"tb.dut.clk": [(1, "1")]}, 8)
        check("S10 too few clock edges is a floor", False)
    except Floor:
        check("S10 too few clock edges is a floor", True)
    series = {f"s.{p}": [(0, v)] for p, v in (("we", "0"), ("waddr", "0"), ("wdata", "0"))}
    check("S11 a memory with no write reads as never written", memory_reason(series, "s.memrd_0", [1]) == "never written")
    series = {"s.we": [(0, "1")], "s.waddr": [(0, "1")], "s.wdata": [(0, "0")], "s.raddr": [(0, "1")]}
    check("S12 a memory storing zero reads as only zero written", memory_reason(series, "s.memrd_0", [1, 2]) == "only zero written")
    series = {"s.we": [(0, "1")], "s.waddr": [(0, "11")], "s.wdata": [(0, "1")], "s.raddr": [(0, "00")]}
    check("S13 reading another word reads as never reading what was written", memory_reason(series, "s.memrd_0", [1, 2]) == "never reads a word written non-zero")
    series = {"s.we": [(0, "1")], "s.waddr": [(0, "1")], "s.wdata": [(0, "1")]}
    check("S14 a single-port memory reads through its one address", memory_reason(series, "s.memrd_0", [1, 2]) == "unexplained")
    memory = "s.memrd_0"
    port_cases = [
        ({"s.we": [(0, "x")]}, [1], "write enable unresolved"),
        ({"s.wdata": [(0, "x")]}, [1], "write data unresolved"),
        ({"s.we": [(0, "0")], "s.wdata": [(0, "z")]}, [1], "never written"),
        ({"s.waddr": [(0, "z")]}, [1, 2], "address unresolved"),
        ({"s.raddr": [(0, "x")]}, [1, 2], "address unresolved"),
        ({}, [1], "never reads a word written non-zero"),
        ({}, [], "no sampled edges"),
    ]
    for overrides, rises, reason in port_cases:
        actual = memory_reason(series | overrides, memory, rises)
        check(f"S15 memory port samples {overrides} at {rises}: {reason}", actual == reason, actual)
    read_cases = [
        ([], "read values unresolved"),
        ([(1, "0"), (2, "x"), (3, "z")], "read values unresolved"),
        ([(1, "0"), (2, "x"), (3, "1")], "live"),
        ([(0, "1"), (1, "10")], "unchanging nonzero read"),
        ([(0, "x"), (1, "0")], "never written"),
    ]
    read_ports = {"s.we": [(0, "0")]}
    for events, reason in read_cases:
        actual = memory_activity_reason(read_ports | {memory: events}, memory, 1, [1])
        check(f"S16 memory read changes {events} from tick 1: {reason}", actual == reason, actual)
    total = 14 + len(port_cases) + len(read_cases)
    tools = all(shutil.which(tool) for tool in ("iverilog", "vvp", "yosys"))
    if tools and BENCH.exists():
        plan = ywc.plans_from_source(ywc.DOWNSTREAM.read_text(encoding="utf-8"))[PLAN]
        SCRATCH.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix="self-test-", dir=SCRATCH) as scratch:
            for label, ok, detail in known_answers(plan, pathlib.Path(scratch)):
                check(f"S17 on the real tools: {label}", ok, detail)
                total += 1
    else:
        print("SKIP  S17 iverilog, yosys or the bench example is missing, so the known answers did not run")
    print(f"activity-census self-test: {total - failures} of {total} rows passed")
    return 1 if failures else 0


def census(seeds: int, vectors: int, profiles: list[str], work: pathlib.Path) -> list[dict]:
    for tool in ("iverilog", "vvp", "yosys"):
        if shutil.which(tool) is None:
            raise Floor(f"{tool} is not installed")
    subprocess.run(["cargo", "build", "--release", "--bin", "anvil", "--example", "diff_sim_bench", "--quiet"], cwd=ROOT, check=True, timeout=1800)
    plan = ywc.plans_from_source(ywc.DOWNSTREAM.read_text(encoding="utf-8"))[PLAN]
    for label, ok, detail in known_answers(plan, work / "known-answers"):
        if not ok:
            raise Floor(f"a design with known answers got the wrong one, so this tool is wrong: {label}: {detail}")
    configs = hunt_sweep.derive_all(BINARY, profiles)
    rows: list[dict] = []
    with (work / "rows.jsonl").open("w", encoding="utf-8") as progress:
        for profile in profiles:
            config = work / f"{profile}.json"
            config.write_text(json.dumps(configs[profile]))
            for seed in range(1, seeds + 1):
                out = work / profile / str(seed)
                out.mkdir(parents=True)
                subprocess.run([str(BINARY), "--seed", str(seed), "--config", str(config), "--out", str(out)], cwd=ROOT, check=True, capture_output=True, timeout=600)
                designs = sorted(out.glob("*.sv"))
                if not designs:
                    raise Floor(f"{profile} seed {seed} wrote nothing")
                text = "\n".join(d.read_text(encoding="utf-8") for d in designs)
                row = {"profile": profile, "seed": seed, **measure(text, plan, vectors, out / "run")}
                rows.append(row)
                progress.write(json.dumps(row) + "\n")
                progress.flush()
                status = row["skipped"] if "skipped" in row else f"{row['still']} of {row['nets']} never moved"
                print(f"{profile}/{seed}: {status}", file=sys.stderr, flush=True)
                shutil.rmtree(out, ignore_errors=True)
    return rows


def summarize(rows: list[dict]) -> dict:
    summary = {}
    for profile in dict.fromkeys(row["profile"] for row in rows):
        attempts = [row for row in rows if row["profile"] == profile]
        group = [row for row in attempts if "nets" in row]
        summary[profile] = {"attempted": len(attempts), "designs": len(group), "skipped": len(attempts) - len(group)}
        if not group:
            continue
        totals = {key: sum(row[key] for row in group) for key in ("nets", "still", "constant", "computed", "gone", "outputs", "outputs_still", "outputs_constant")}
        memories: collections.Counter = collections.Counter()
        for row in group:
            memories.update(row["memories"])
        summary[profile].update(totals, memory_registers=sum(memories.values()), memories=dict(memories))
    return summary


def render(report: dict) -> str:
    lines = [f"{report['vectors']} vectors per design in Icarus; Yosys plan {PLAN}"]
    for profile, reason in report["scope"]["excluded_profiles"].items():
        lines.append(f"Excluded {profile}: {reason}")
    lines.append(f"{'profile':26} {'measured':>8} {'skipped':>7} {'nets':>8} {'still':>6} {'constant':>9} {'computed':>9} {'gone':>6} {'outs still':>11} {'constant':>9}  memory registers")
    for profile, s in report["summary"].items():
        sample = f"{s['designs']}/{s['attempted']}"
        if not s["designs"]:
            lines.append(f"{profile:26} {sample:>8} {s['skipped']:7}")
            continue
        still = s["still"] or 1
        lines.append(
            f"{profile:26} {sample:>8} {s['skipped']:7} {s['nets']:8} {100 * s['still'] / s['nets']:5.1f}% {100 * s['constant'] / still:8.1f}% {100 * s['computed'] / still:8.1f}% "
            f"{100 * s['gone'] / still:5.1f}% {s['outputs_still']:>5} of {s['outputs']:<3} {s['outputs_constant']:>9}  {s['memory_registers']} {s['memories'] or '-'}"
        )
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("--seeds", type=int, default=5)
    parser.add_argument("--vectors", type=int, default=256)
    parser.add_argument("--profiles", help="comma-separated subset of hunt_sweep's profiles")
    parser.add_argument("--json", action="store_true", help="write the saved summary as one JSON document")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.seeds < 1 or args.vectors < 1:
        parser.error("--seeds and --vectors must be positive")
    excluded = DEFAULT_EXCLUSIONS if args.profiles is None else {}
    profiles = [p for p in hunt_sweep.PROFILES if p not in excluded]
    if args.profiles is not None:
        profiles = list(dict.fromkeys(name.strip() for name in args.profiles.split(",")))
        unknown = set(profiles) - set(hunt_sweep.PROFILES)
        if unknown:
            parser.error(f"unknown profile: {', '.join(sorted(unknown)) or '(empty)'}")
    SCRATCH.mkdir(parents=True, exist_ok=True)
    work = pathlib.Path(tempfile.mkdtemp(prefix="run-", dir=SCRATCH))
    print(f"Activity census reports in {work.relative_to(ROOT)}", file=sys.stderr, flush=True)
    try:
        rows = census(args.seeds, args.vectors, profiles, work)
    except Floor as exc:
        print(f"activity-census: FLOOR: {exc}", file=sys.stderr)
        return 2
    report = {
        "vectors": args.vectors,
        "seeds": args.seeds,
        "scope": {"unit": "profile and seed", "simulator": "Icarus", "synthesis_plan": PLAN, "excluded_profiles": excluded},
        "summary": summarize(rows),
        "rows": rows,
    }
    rendered = json.dumps(report, indent=1)
    pending = work / "summary.json.tmp"
    pending.write_text(rendered + "\n", encoding="utf-8")
    pending.replace(work / "summary.json")
    print(rendered if args.json else render(report))
    if any(entry["designs"] for entry in report["summary"].values()):
        return 0
    print("activity-census: FLOOR: no design was measured", file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
