#!/usr/bin/env python3
"""Exercise the scratch destination check with Claude Code hook inputs."""

import argparse
import json
import os
import shlex
import subprocess
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
SETTINGS = ".claude/settings.json"
BASELINE = "73341f88"
GUIDANCE = ".cache/scratch/"


def handlers(settings: dict, tool: str) -> list[list[str]]:
    commands = []
    for rule in settings["hooks"]["PreToolUse"]:
        if tool not in rule["matcher"].split("|"):
            continue
        for hook in rule["hooks"]:
            argv = shlex.split(hook["command"])
            commands.append([part.replace("${CLAUDE_PROJECT_DIR}", str(ROOT)) for part in argv])
    return commands


def invoke(argv: list[str], event: dict) -> subprocess.CompletedProcess:
    return subprocess.run(argv, cwd=ROOT, input=json.dumps(event),
                          capture_output=True, text=True, timeout=10)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--other-device", type=Path, default=os.environ.get("TMPDIR"),
                        help="existing directory on a different device for a read-only test")
    args = parser.parse_args()
    other = args.other_device
    if other is None or not other.is_dir() or other.stat().st_dev == ROOT.stat().st_dev:
        parser.exit(2, "Specify --other-device with an existing directory on another device.\n")

    current = json.loads((ROOT / SETTINGS).read_text(encoding="utf-8"))
    prior = json.loads(subprocess.check_output(["git", "show", f"{BASELINE}:{SETTINGS}"],
                                               cwd=ROOT, text=True))
    direct = {tool: handlers(current, tool) for tool in ("Write", "Edit", "Read")}
    if any(handlers(prior, tool) for tool in direct):
        parser.exit(1, "The baseline has a file-tool handler.\n")
    if len(direct["Write"]) != 1 or direct["Edit"] != direct["Write"] or direct["Read"]:
        parser.exit(1, "Expected one shared Write and Edit handler.\n")

    same = ROOT / ".cache/scratch/volume probe/new.txt"
    outside = other.resolve() / "anvil-volume-probe/missing/new.txt"
    cases = (
        ("new file on the project volume", "PreToolUse", "Write", same, 0),
        ("existing file on the project volume", "PreToolUse", "Edit", ROOT / "README.md", 0),
        ("new file on another device", "PreToolUse", "Write", outside, 2),
        ("edit request on another device", "PreToolUse", "Edit", outside, 2),
        ("read on another device", "PreToolUse", "Read", outside, 0),
        ("runtime event", "SessionStart", "Write", outside, 0),
    )
    failures = 0
    for label, event, tool, path, expected in cases:
        result = invoke(direct["Write"][0], {
            "hook_event_name": event,
            "tool_name": tool,
            "tool_input": {"file_path": str(path)},
        })
        diagnostic = GUIDANCE in result.stderr if expected == 2 else not result.stderr
        passed = result.returncode == expected and not result.stdout and diagnostic
        print(f"{'PASS' if passed else 'FAIL'} {label} (exit {result.returncode})")
        failures += not passed
    print(f"scratch destination probe: {len(cases) - failures}/{len(cases)} cases passed")
    return int(bool(failures))


if __name__ == "__main__":
    raise SystemExit(main())
