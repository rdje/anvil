#!/usr/bin/env python3
"""Read ANVIL's shipped help and live MCP schemas.

Run after building the release binaries with `cargo build --release --bins`.
The report is JSON on stdout and can be saved under .cache/scratch/.
"""

from __future__ import annotations

import argparse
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


def collect_mcp(binary: Path) -> dict:
    calls = [
        ("initialize", {}),
        ("tools/list", {}),
        ("resources/read", {"uri": "anvil://catalog/knob-schema"}),
        ("tools/call", {"name": "dump_config", "arguments": {"seed": 0}}),
    ]
    request = "".join(
        json.dumps({"jsonrpc": "2.0", "id": index, "method": method, "params": params}) + "\n"
        for index, (method, params) in enumerate(calls)
    )
    replies = [json.loads(line) for line in run([binary], request=request).stdout.splitlines()]
    if len(replies) != len(calls) or {reply.get("id") for reply in replies} != set(range(len(calls))):
        raise ValueError("the MCP server did not return one reply per census request")
    results = {reply["id"]: reply["result"] for reply in replies}
    if results[0]["serverInfo"]["name"] != "anvil-mcp":
        raise ValueError("the MCP server identified as a different program")
    tools = results[1]["tools"]
    properties = {
        tool["name"]: sorted(tool["inputSchema"]["properties"])
        for tool in tools
    }
    if len(properties) != len(tools) or not {"generate", "introspect", "dump_config"} <= properties.keys():
        raise ValueError("the MCP tool list is missing core tools or contains duplicate names")

    knobs = json.loads(results[2]["contents"][0]["text"])["knobs"]
    cli_knobs = {knob["name"]: knob["cli_flag"] for knob in knobs}
    if not cli_knobs or len(cli_knobs) != len(knobs) or not all(type(flag) is bool for flag in cli_knobs.values()):
        raise ValueError("the live knob catalog is empty or has invalid CLI entries")
    config = json.loads(results[3]["content"][0]["text"])
    if not isinstance(config, dict) or config.get("seed") != 0:
        raise ValueError("dump_config did not return the effective seed-zero configuration")
    return {"tools": properties, "knobs": cli_knobs, "config_fields": sorted(config)}


def main() -> int:
    argparse.ArgumentParser(description="Read ANVIL's shipped CLI and MCP surfaces").parse_args()
    try:
        binaries = release_binaries()
        cli = collect_cli(binaries)
        mcp = collect_mcp(binaries["anvil-mcp"])
    except (OSError, ValueError, KeyError, IndexError, TypeError, subprocess.TimeoutExpired) as error:
        print(f"mcp surface census: {error}", file=sys.stderr)
        return 1
    print(json.dumps({"cli": cli, "mcp": mcp}, indent=2, sort_keys=True))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
