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
    handler = direct["Write"][0]
    if handlers(current, "Bash").count(handler) != 1 or handler in handlers(prior, "Bash"):
        parser.exit(1, "Expected one Bash route to the destination handler in the candidate.\n")

    same = ROOT / ".cache/scratch/volume probe/new.txt"
    outside = other.resolve() / "anvil-volume-probe/missing/new.txt"
    file_cases = (
        ("new file on the project volume", "Write", same, 0),
        ("existing file on the project volume", "Edit", ROOT / "README.md", 0),
        ("new file on another device", "Write", outside, 2),
        ("edit request on another device", "Edit", outside, 2),
        ("read on another device", "Read", outside, 0),
    )
    external = shlex.quote(str(outside.parent / "quoted destination.txt"))
    local = shlex.quote(str(same))
    shell_cases = (
        ("shell output on another device", f"printf x > {external}", 2),
        ("shell append on another device", f"printf x >> {external}", 2),
        ("combined output on another device", f"printf x &> {external}", 2),
        ("later output on another device", f"printf x > {local}; printf y 2>{external}", 2),
        ("shell output on project volume", f"printf x > {local} 2>&1", 0),
        ("shell input on another device", f"cat < {external}", 0),
        ("quoted redirection text", f"printf '%s' {shlex.quote(f'> {external}')}", 0),
        ("redirection text in a comment", f"true # printf x > {external}", 0),
        ("redirection text in a here-document", f"cat <<'DOC'\n> {external}\nDOC", 0),
        ("test expression with a comparison", f"[[ a > {external} ]]", 0),
        ("ordinary output sink", f"printf x > {os.devnull} 2>&1", 0),
    )
    cases = [
        (label, "PreToolUse", tool, {"file_path": str(path)}, expected)
        for label, tool, path, expected in file_cases
    ]
    cases.append(("runtime event", "SessionStart", "Write", {"file_path": str(outside)}, 0))
    cases.extend(
        (label, "PreToolUse", "Bash", {"command": command}, expected)
        for label, command, expected in shell_cases
    )
    failures = 0
    for label, event, tool, tool_input, expected in cases:
        result = invoke(handler, {
            "hook_event_name": event,
            "tool_name": tool,
            "tool_input": tool_input,
        })
        diagnostic = GUIDANCE in result.stderr if expected == 2 else not result.stderr
        passed = result.returncode == expected and not result.stdout and diagnostic
        print(f"{'PASS' if passed else 'FAIL'} {label} (exit {result.returncode})")
        failures += not passed
    print(f"scratch destination probe: {len(cases) - failures}/{len(cases)} cases passed")
    return int(bool(failures))


if __name__ == "__main__":
    raise SystemExit(main())
