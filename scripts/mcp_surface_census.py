#!/usr/bin/env python3
"""Read ANVIL's shipped help and live MCP schemas.

Run after building the release binaries with `cargo build --release --bins`.
The report is JSON on stdout and can be saved under .cache/scratch/.
"""

from __future__ import annotations

import argparse
from collections import Counter
import copy
import json
import os
from pathlib import Path
import re
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[1]
OPTION_LINE = re.compile(r"^ {2,6}(?:(-[A-Za-z0-9]), )?(--[a-z][a-z0-9-]*)(?:\s|$)")
SHORT_OPTION_LINE = re.compile(r"^ {2,6}(-[A-Za-z0-9])(?:\s|$)")
COMMAND_LINE = re.compile(r"^ {2}([a-z][a-z0-9-]*) {2,}\S")

CONFIG_WITNESSES = {
    "--bare-generate": ("bare_generate", ()),
    "--defparam-overrides": ("defparam_overrides", ()),
    "--gate-primitives": ("gate_primitives", ()),
    "--group-design-modules": (
        "group_design_modules", ("--hierarchy-depth", "1", "--num-leaf-modules", "1"),
    ),
    "--inline-genvar": ("inline_genvar", ()),
    "--instance-arrays": ("instance_arrays", ()),
    "--instance-connection-style": ("instance_connection_style", ("wildcard",)),
    "--memory-form": ("memory_form", ("byte-write",)),
    "--no-port-module": ("no_port_module", ()),
    "--non-ansi-ports": ("non_ansi_ports", ()),
    "--output-generate-form": ("output_generate_form", ("if",)),
    "--positional-param-overrides": ("positional_param_overrides", ()),
    "--steer": ("steering", ("flop_prob=1.5",)),
}

def run(
    args: list[str | Path], *, request: str | None = None, env: dict | None = None,
) -> subprocess.CompletedProcess[str]:
    output = subprocess.run(
        args, cwd=ROOT, input=request, capture_output=True, text=True, timeout=30, env=env,
    )
    if output.returncode:
        raise ValueError(f"{args[0]} exited {output.returncode}: {output.stderr.strip()}")
    return output


def release_binaries() -> dict[str, Path]:
    cargo_home = ROOT / ".cache" / "scratch" / "cargo-home"
    cargo_home.mkdir(parents=True, exist_ok=True)
    env = {**os.environ, "CARGO_HOME": str(cargo_home)}
    metadata = json.loads(run(
        ["cargo", "metadata", "--offline", "--locked", "--no-deps", "--format-version", "1"],
        env=env,
    ).stdout)
    packages = [
        package for package in metadata["packages"]
        if Path(package["manifest_path"]).resolve() == ROOT / "Cargo.toml"
    ]
    if len(packages) != 1:
        raise ValueError("the census expects one package for the repository manifest")
    release = Path(metadata["target_directory"]).resolve() / "release"
    if not release.is_relative_to(ROOT):
        raise ValueError("build the release binaries under the ANVIL workspace")
    suffix = ".exe" if os.name == "nt" else ""
    binaries = {
        target["name"]: release / (target["name"] + suffix)
        for target in packages[0]["targets"]
        if "bin" in target["kind"]
    }
    if not {"anvil", "anvil-mcp"}.issubset(binaries):
        raise ValueError("the binary list lacks anvil or anvil-mcp")
    return binaries


def help_entries(binary: str, text: str) -> dict:
    options: dict[str, list[str]] = {}
    commands: list[str] = []
    section = None
    for line in text.splitlines():
        if line in ("Options:", "Commands:"):
            section = line
        elif line and not line.startswith(" "):
            section = None
        elif section == "Options:":
            if match := OPTION_LINE.match(line):
                short, long = match.groups()
                options[long] = [short] if short else []
            elif match := SHORT_OPTION_LINE.match(line):
                options[match[1]] = []
        elif section == "Commands:" and (match := COMMAND_LINE.match(line)):
            commands.append(match[1])

    if not options and "USAGE:" in text:
        launcher_option = re.compile(rf"^ +{re.escape(binary)} +(--[a-z][a-z0-9-]*)(?:\s|$)")
        options = {
            match[1]: [] for line in text.splitlines()
            if (match := launcher_option.match(line))
        }
    if "--help" not in options:
        raise ValueError(f"{binary} help has no recognized --help entry")
    return {"options": dict(sorted(options.items())), "commands": sorted(commands)}


def collect_cli(binaries: dict[str, Path]) -> dict:
    surfaces = {}
    pending = [(name, ()) for name in sorted(binaries)]
    while pending:
        binary, command = pending.pop()
        name = " ".join((binary, *command))
        reply = run([binaries[binary], *command, "--help"])
        entry = help_entries(binary, reply.stdout + reply.stderr)
        surfaces[name] = entry
        pending.extend(
            (binary, (*command, action)) for action in entry["commands"] if action != "help"
        )
    return dict(sorted(surfaces.items()))


def mcp_requests(binary: Path, calls: list[tuple[str, dict]]) -> list:
    request = "".join(
        json.dumps({"jsonrpc": "2.0", "id": index, "method": method, "params": params}) + "\n"
        for index, (method, params) in enumerate(calls)
    )
    replies = [json.loads(line) for line in run([binary], request=request).stdout.splitlines()]
    if len(replies) != len(calls) or {reply.get("id") for reply in replies} != set(range(len(calls))):
        raise ValueError("the MCP server did not return one reply per census request")
    for reply in replies:
        if "error" in reply:
            raise ValueError(f"MCP request {reply['id']} failed: {reply['error']['message']}")
    results = {reply["id"]: reply["result"] for reply in replies}
    return [results[index] for index in range(len(calls))]


def collect_mcp(binary: Path) -> dict:
    results = mcp_requests(binary, [
        ("initialize", {}),
        ("tools/list", {}),
        ("resources/read", {"uri": "anvil://catalog/knob-schema"}),
        ("tools/call", {"name": "dump_config", "arguments": {"seed": 0}}),
        ("resources/read", {"uri": "anvil://catalog/matrix-gates"}),
    ])
    if results[0]["serverInfo"]["name"] != "anvil-mcp":
        raise ValueError("the MCP server identified as a different program")
    tools = results[1]["tools"]
    definitions = {
        tool["name"]: tool["inputSchema"]["properties"]
        for tool in tools
    }
    core_tools = {"generate", "introspect", "dump_config", "matrix_plan", "matrix_run"}
    if len(definitions) != len(tools) or not core_tools <= definitions.keys():
        raise ValueError("the MCP tool list is missing core tools or contains duplicate names")

    knobs = json.loads(results[2]["contents"][0]["text"])["knobs"]
    cli_knobs = {knob["name"]: knob["cli_flag"] for knob in knobs}
    if not cli_knobs or len(cli_knobs) != len(knobs) or not all(type(flag) is bool for flag in cli_knobs.values()):
        raise ValueError("the live knob catalog is empty or has invalid CLI entries")
    cli_options = {knob["name"]: knob.get("cli_option") for knob in knobs if knob["cli_flag"]}
    if not all(isinstance(option, str) and option.startswith("--") for option in cli_options.values()):
        raise ValueError("a knob with a CLI flag has no option spelling")
    if len(set(cli_options.values())) != len(cli_options):
        raise ValueError("different knobs advertise the same CLI flag")
    config = json.loads(results[3]["content"][0]["text"])
    if not isinstance(config, dict) or config.get("seed") != 0:
        raise ValueError("dump_config did not return the effective seed-zero configuration")
    gate_flags = [gate["flag"] for gate in json.loads(results[4]["contents"][0]["text"])["gates"]]
    choices = definitions["matrix_plan"]["gate"]["enum"]
    if not gate_flags or len(set(gate_flags)) != len(gate_flags) or gate_flags != choices:
        raise ValueError("matrix gate catalog differs from the matrix_plan gate choices")
    if definitions["matrix_run"]["plan"]["properties"] != definitions["matrix_plan"]:
        raise ValueError("matrix_run plan arguments differ from matrix_plan")
    return {
        "tools": {name: sorted(properties) for name, properties in definitions.items()},
        "knobs": cli_knobs,
        "cli_options": cli_options,
        "config_fields": sorted(config),
        "matrix_gates": sorted(gate_flags),
    }


def config_witnesses(binaries: dict[str, Path]) -> list[str]:
    verified = []
    for option, (field, values) in CONFIG_WITNESSES.items():
        expected = json.loads(run([binaries["anvil"], "--seed", "0", option, *values, "--dump-config"]).stdout)
        if field not in expected:
            raise ValueError(f"{option} did not emit its config field {field}")
        # Witnesses are independent. Send one per initialized session so a
        # burst of configs never fills the server's bounded input queue.
        _, echoed = mcp_requests(binaries["anvil-mcp"], [
            ("initialize", {}),
            ("tools/call", {"name": "dump_config", "arguments": {"seed": 0, "config": expected}}),
        ])
        if echoed.get("isError") or json.loads(echoed["content"][0]["text"]) != expected:
            raise ValueError(f"the MCP configuration did not round-trip the {field} option")
        verified.append(field)
    return sorted(verified)


def classifications(cli: dict, mcp: dict) -> dict:
    rules = {}

    def add(scope, entries, status, **attributes):
        for entry in entries:
            rules[scope, entry] = {"status": status, **attributes}

    for scope, help_text in cli.items():
        local = {"--help", "--version"} & help_text["options"].keys()
        add(scope, local, "local", reason="Command-line documentation and version display")

    for field, option in mcp["cli_options"].items():
        add("anvil", [option], "mcp", paths=[f"generate.config.{field}"])
    for option, (field, _) in CONFIG_WITNESSES.items():
        add("anvil", [option], "mcp", paths=[f"generate.config.{field}"])

    generation_routes = {
        "generate": ("generate",),
        "hunt": ("hunt",),
        "plan-target": ("plan_target",),
        "--artifact": ("generate.lane", "introspect.lane"),
        "--config": ("generate.config",),
        "--count": ("generate_batch.count",),
        "--dump-config": ("dump_config",),
        "--introspect": ("introspect",),
        "--lane-n-children": ("generate.n_children", "introspect.n_children"),
        "--lane-n-params": ("generate.n_params", "introspect.n_params"),
        "--metrics": ("introspect",),
        "--profile": ("generate.profile",),
        "--seed": ("generate.seed",),
        "--trace": ("generate.trace",),
        "--full-factorization": ("generate.config.identity_mode", "generate.config.factorization_level"),
        "--no-full-factorization": ("generate.config.identity_mode", "generate.config.factorization_level"),
    }
    for entry, paths in generation_routes.items():
        add("anvil", [entry], "mcp", paths=list(paths))
    add("anvil", ["help"], "local", reason="Command-line documentation")
    add("anvil", ["--out"], "local", reason="CLI filesystem export; MCP publishes artifact resources")
    add("anvil", ["--trace-file"], "local",
        reason="CLI filesystem export; MCP clients can save the returned trace text")

    hunt_fields = {
        "--budget": "max_oracle_calls", "--config": "config", "--diff-sim": "diff_sim",
        "--divergence": "divergence", "--no-minimize": "minimize", "--profile": "profile",
        "--seed": "seed", "--seeds": "seeds", "--tools": "tools", "--yosys-mode": "yosys_mode",
    }
    for option, field in hunt_fields.items():
        add("anvil hunt", [option], "mcp", paths=[f"hunt.{field}"])
    add("anvil hunt", ["--out"], "local", reason="CLI bundle directory; MCP publishes artifact resources")

    add("anvil-mcp", ["serve", "--http"], "local", reason="Server startup and transport selection")
    add("anvil-mcp", ["--generation-preview"], "local", reason="Operator sets the server profile at startup")
    add("environment", ["ANVIL_MCP_TOKEN"], "local", reason="Server startup credential configuration")
    add("environment", ["ANVIL_TOOL_DEADLINE_SECS"], "local",
        reason="Process-level tool deadline configuration")

    gate_flags = sorted(option for option in cli["tool_matrix"]["options"] if option.endswith("-gate"))
    if mcp["matrix_gates"] != gate_flags:
        raise ValueError("matrix gate catalog differs from CLI help")
    add("tool_matrix", gate_flags, "mcp", paths=["matrix_plan.gate"])
    for option in ("base_seed", "fail_on_coverage_gap", "modules_per_scenario"):
        add("tool_matrix", ["--" + option.replace("_", "-")], "mcp", paths=[f"matrix_plan.{option}"])
    add("tool_matrix", ["--list-scenarios"], "mcp", paths=["matrix_plan"])
    add("tool_matrix", ["run"], "mcp", paths=["matrix_run"])
    add("tool_matrix", ["--out"], "local",
        reason="The CLI writes a persistent corpus. MCP returns a report from a temporary workspace")
    add("tool_matrix", ["--resume"], "local",
        reason="The CLI reuses checkpoints from the persistent corpus across runs")
    add("tool_matrix", ["--diff-sim", "--divergence"], "local",
        reason="Optional comparison columns use the local matrix toolchain and corpus")
    add("tool_matrix", ["--netlist-equiv", "--netlist-equiv-cycles", "--netlist-equiv-limit"], "local",
        reason="Netlist equivalence uses the local solver setup and its dedicated run limits")
    add("tool_matrix", """
        --iverilog-bin --netlist-equiv-python --netlist-equiv-script --slang-bin
        --sv2v-bin --verilator-bin --yosys-bin
    """.split(), "local", reason="Executable or script selection belongs to the local runner")
    add("tool_matrix", """
        --iverilog-compile --skip-verilator --skip-yosys --slang --sv2v
    """.split(), "mcp", paths=["matrix_run.tools"])
    add("tool_matrix", ["--yosys-mode"], "mcp", paths=["matrix_run.yosys_mode"])
    return rules


def check_surface(cli: dict, mcp: dict, verified_fields: list[str]) -> dict:
    entries = {
        (scope, entry) for scope, help_text in cli.items()
        for entry in (*help_text["options"], *help_text["commands"])
    }
    entries.update({
        ("anvil", "generate"), ("anvil-mcp", "serve"), ("tool_matrix", "run"),
        ("environment", "ANVIL_MCP_TOKEN"), ("environment", "ANVIL_TOOL_DEADLINE_SECS"),
    })
    rules = classifications(cli, mcp)
    if missing := entries - rules.keys():
        raise ValueError("unclassified CLI entries: " + ", ".join(" ".join(key) for key in sorted(missing)))
    if stale := rules.keys() - entries:
        raise ValueError("classifications for absent entries: " + ", ".join(" ".join(key) for key in sorted(stale)))
    config_fields = set(mcp["config_fields"]) | set(verified_fields)
    for key, rule in rules.items():
        for path in rule.get("paths", ()):
            tool, *fields = path.split(".")
            fields_present = (
                tool in mcp["tools"]
                and (not fields or fields[0] in mcp["tools"][tool])
                and (len(fields) < 2 or fields[1] in config_fields)
            )
            if not fields_present:
                raise ValueError(f"{' '.join(key)} references missing MCP path {path}")
    return {" ".join(key): rule for key, rule in sorted(rules.items())}


def self_test(cli: dict, mcp: dict, fields: list[str]) -> None:
    new_cli = copy.deepcopy(cli)
    new_cli["anvil"]["options"]["--new-census-fixture"] = []
    missing_route = copy.deepcopy(mcp)
    missing_route["tools"]["generate"].remove("lane")
    missing_gate = copy.deepcopy(mcp)
    missing_gate["matrix_gates"].pop()
    wrong_option = copy.deepcopy(mcp)
    wrong_option["cli_options"]["steering"] = "--steering"
    for changed_cli, changed_mcp, expected in [
        (new_cli, mcp, "unclassified CLI entries: anvil --new-census-fixture"),
        (cli, missing_route, "anvil --artifact references missing MCP path generate.lane"),
        (cli, missing_gate, "matrix gate catalog differs from CLI help"),
        (cli, wrong_option, "classifications for absent entries: anvil --steering"),
    ]:
        try:
            check_surface(changed_cli, changed_mcp, fields)
        except ValueError as error:
            if expected not in str(error):
                raise ValueError(f"self-test failed for a different reason: {error}") from error
        else:
            raise ValueError(f"self-test expected: {expected}")
    print("mcp surface census: unclassified-option, missing-route, missing-gate and flag-spelling controls passed", file=sys.stderr)


def main() -> int:
    parser = argparse.ArgumentParser(description="Check ANVIL's shipped CLI against its MCP surface")
    parser.add_argument("--surface-only", action="store_true", help="Collect help and tool schemas without classification")
    parser.add_argument("--self-test", action="store_true", help="Run the independent classification controls")
    args = parser.parse_args()
    if args.self_test and args.surface_only:
        parser.error("--self-test requires classification")
    try:
        binaries = release_binaries()
        cli = collect_cli(binaries)
        mcp = collect_mcp(binaries["anvil-mcp"])
        report = {"cli": cli, "mcp": mcp}
        if not args.surface_only:
            fields = config_witnesses(binaries)
            rows = check_surface(cli, mcp, fields)
            report["classifications"] = rows
            report["counts"] = dict(Counter(rule["status"] for rule in rows.values()))
            if args.self_test:
                self_test(cli, mcp, fields)
    except (OSError, ValueError, KeyError, IndexError, TypeError, subprocess.TimeoutExpired) as error:
        print(f"mcp surface census: {error}", file=sys.stderr)
        return 1
    print(json.dumps(report, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
