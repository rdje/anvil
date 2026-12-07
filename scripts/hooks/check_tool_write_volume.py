#!/usr/bin/env python3
"""Check the filesystem device of a Claude Code file write request."""

import json
import os
import re
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
from reverify_field import comment_start, scan


REDIRECT = re.compile(r"(?<![<>])(?:&>>|&>|>>|>\||>)")
OUTPUT_PATH = re.compile(
    r"""[ \t]*(?:"(/[^"\\$`]*)"|'(/[^']*)'|(/[^ \t<>&|;()\\'"$`*?\[\]{}]+))"""
    r"""(?=$|[ \t;<>&|()])"""
)


def shell_destinations(command: str) -> list[Path]:
    """Find absolute literal output paths in a single shell line."""
    line = command.strip()
    if "\n" in line:
        return []
    line = line[:comment_start(line)]
    bare = {index for index, _, state, escaped in scan(line) if state == "bare" and not escaped}
    if any(line.startswith(("<<", "[[", "(", "#"), index) for index in bare):
        return []

    paths = []
    for redirect in REDIRECT.finditer(line):
        if not all(index in bare for index in range(redirect.start(), redirect.end())):
            continue
        word = OUTPUT_PATH.match(line, redirect.end())
        if word:
            target = next(value for value in word.groups() if value is not None)
            if target != os.devnull:
                paths.append(Path(target))
    return paths


def destination_device(path: Path) -> int:
    resolved = path.resolve()
    for candidate in (resolved, *resolved.parents):
        try:
            return candidate.stat().st_dev
        except FileNotFoundError:
            # A new file inherits the device of its nearest existing parent.
            continue
    raise FileNotFoundError(resolved)


def main() -> int:
    try:
        event = json.load(sys.stdin)
    except ValueError:
        return 0
    if not isinstance(event, dict) or event.get("hook_event_name") != "PreToolUse":
        return 0
    tool_input = event.get("tool_input")
    if not isinstance(tool_input, dict):
        return 0
    tool = event.get("tool_name")
    if tool == "Bash" and isinstance(command := tool_input.get("command"), str):
        paths = shell_destinations(command)
    elif tool in ("Write", "Edit") and isinstance(file_path := tool_input.get("file_path"), str):
        path = Path(file_path)
        paths = [path] if path.is_absolute() else []
    else:
        paths = []

    for path in paths:
        try:
            different_device = destination_device(path) != ROOT.stat().st_dev
        except (OSError, RuntimeError, ValueError):
            continue
        if different_device:
            print("ANVIL scratch belongs under .cache/scratch/ on the checkout volume.",
                  file=sys.stderr)
            return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
