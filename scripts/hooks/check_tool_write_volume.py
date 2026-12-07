#!/usr/bin/env python3
"""Check the filesystem device of a Claude Code file write request."""

import json
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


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
    if event.get("tool_name") not in ("Write", "Edit"):
        return 0
    tool_input = event.get("tool_input")
    if not isinstance(tool_input, dict):
        return 0
    file_path = tool_input.get("file_path")
    if not isinstance(file_path, str) or not Path(file_path).is_absolute():
        return 0

    try:
        different_device = destination_device(Path(file_path)) != ROOT.stat().st_dev
    except (OSError, RuntimeError, ValueError):
        return 0
    if different_device:
        print("ANVIL scratch belongs under .cache/scratch/ on the checkout volume.",
              file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
