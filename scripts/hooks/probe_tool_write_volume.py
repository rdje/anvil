#!/usr/bin/env python3
"""Exercise the scratch destination check with Claude Code hook inputs."""

import argparse
import json
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
import threading
from http.server import ThreadingHTTPServer
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
SETTINGS = ".claude/settings.json"
BASELINE = "73341f88"
GUIDANCE = ".cache/scratch/"


def handlers(settings: dict, tool: str) -> list[str]:
    commands = []
    for rule in settings["hooks"]["PreToolUse"]:
        if tool not in rule["matcher"].split("|"):
            continue
        commands.extend(hook["command"] for hook in rule["hooks"])
    return commands


def invoke(command: str, event: dict, cwd: Path = ROOT) -> subprocess.CompletedProcess:
    # Execute the configured callback, using the tool call only as JSON input.
    env = dict(os.environ, CLAUDE_PROJECT_DIR=str(ROOT))
    return subprocess.run(["bash", "-c", command], cwd=cwd, input=json.dumps(event),
                          env=env, capture_output=True, text=True, timeout=10)


def live_probe() -> int:
    sys.path.insert(0, str(ROOT / "scripts"))
    from check_local_mcp_hosts import MODEL, MessagesHandler, isolated_environment, require, run

    cli = shutil.which("claude")
    if not cli:
        print("Claude Code is required for the live probe.", file=sys.stderr)
        return 2
    scratch = ROOT / ".cache/scratch/agent-scratch-volume"
    scratch.mkdir(parents=True, exist_ok=True)
    workspace = Path(tempfile.mkdtemp(prefix="claude-hooks-", dir=scratch))
    (workspace / "home").mkdir()
    file = workspace / "fixture.txt"
    shell_file = workspace / "shell.txt"
    trace = workspace / "debug.log"
    log = workspace / "cli.txt"
    env = isolated_environment(workspace)
    env.update(HOME=str(workspace / "home"), CLAUDE_CONFIG_DIR=str(workspace / "profile"),
               DISABLE_AUTOUPDATER="1", CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1",
               ENABLE_TOOL_SEARCH="false", PATH=str(Path(sys.executable).parent) + ":" + env["PATH"])

    calls = [
        ("Write", {"file_path": str(file), "content": "initial\n"}),
        ("Edit", {"file_path": str(file), "old_string": "initial", "new_string": "edited"}),
        ("Bash", {"command": f"printf scratch > {shlex.quote(str(shell_file))}"}),
    ]
    prompt = "ANVIL_SCRATCH_ROUTE_FIXTURE. Run the supplied local scratch fixture."

    class ScratchFixture(MessagesHandler):
        def answer(self, request):
            messages = request.get("messages", [])
            if prompt not in json.dumps(messages):
                return {"type": "text", "text": "The ANVIL scratch route fixture is ready."}
            results = {
                block["tool_use_id"]: block for message in messages
                if isinstance(message.get("content"), list)
                for block in message["content"] if block.get("type") == "tool_result"
            }
            for name, tool_input in calls:
                tool_id = f"toolu_anvil_{name.lower()}"
                if tool_id not in results:
                    available = {tool["name"] for tool in request.get("tools", [])}
                    require(name in available, f"Claude Code did not offer {name}")
                    return {"type": "tool_use", "name": name, "id": tool_id, "input": tool_input}
                require(not results[tool_id].get("is_error"), f"on-volume {name} did not succeed")
            self.server.checked_writes = True
            return {"type": "text", "text": "The ANVIL scratch route fixture completed."}

    with ThreadingHTTPServer(("127.0.0.1", 0), ScratchFixture) as server:
        server.failure = None
        server.checked_writes = False
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            env.update(ANTHROPIC_API_KEY="fixture-key",
                       ANTHROPIC_BASE_URL=f"http://127.0.0.1:{server.server_port}")
            version = run([cli, "--version"], ROOT, env, log).strip()
            run([cli, "-p", "--no-session-persistence", "--model", MODEL,
                 "--setting-sources", "project", "--permission-mode", "default",
                 "--allowedTools", "Write,Edit,Bash", "--disallowedTools", "WebFetch,WebSearch",
                 "--strict-mcp-config", "--mcp-config", '{"mcpServers":{}}',
                 "--debug-file", str(trace), "--", prompt],
                ROOT, env, log)
            require(server.checked_writes and not server.failure, "local scratch fixture did not finish")
            require(file.read_text() == "edited\n", "unexpected Write/Edit fixture contents")
            require(shell_file.read_text() == "scratch", "unexpected Bash fixture contents")
            events = [line for line in trace.read_text().splitlines()
                      if "check_tool_write_volume.py" in line and "finished with status 0" in line]
            for name, _ in calls:
                require(any(f"PreToolUse:{name}" in line for line in events), f"{name} hook missing from trace")
            print(f"{version}: Write, Edit, and Bash returned through the live scratch hook.")
            print(f"Local fixture and diagnostics: {workspace.relative_to(ROOT)}")
        finally:
            server.shutdown()
            thread.join(timeout=5)
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--other-device", type=Path, default=os.environ.get("TMPDIR"),
                        help="existing directory on a different device for a read-only test")
    parser.add_argument("--live", action="store_true", help="exercise Claude Code with a local fixture")
    args = parser.parse_args()
    if args.live:
        return live_probe()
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
    newly_checked = 0
    for label, event, tool, tool_input, expected in cases:
        request = {
            "hook_event_name": event,
            "tool_name": tool,
            "tool_input": tool_input,
        }
        # Also call the destination handler directly for events it should ignore.
        commands = handlers(current, tool) or [handler]
        results = [invoke(command, request) for command in commands]
        blocked = [result for result in results if result.returncode == 2]
        silent = all(not result.stdout and (not result.stderr or result.returncode == 2)
                     and result.returncode in (0, 2) for result in results)
        expected_blocks = 1 if expected == 2 else 0
        passed = silent and len(blocked) == expected_blocks
        if expected == 2:
            previous = [invoke(command, request) for command in handlers(prior, tool)]
            previously_allowed = all(result.returncode == 0 and not result.stderr
                                     and not result.stdout for result in previous)
            passed = passed and previously_allowed and GUIDANCE in blocked[0].stderr
            newly_checked += passed
        verdicts = ",".join(str(result.returncode) for result in results)
        print(f"{'PASS' if passed else 'FAIL'} {label} (exit {verdicts})")
        failures += not passed

    subdirectory = ROOT / "scripts/hooks"
    relocated = invoke(handler, {
        "cwd": str(subdirectory),
        "hook_event_name": "PreToolUse",
        "tool_name": "Write",
        "tool_input": {"file_path": str(outside)},
    }, cwd=subdirectory)
    passed = relocated.returncode == 2 and not relocated.stdout and GUIDANCE in relocated.stderr
    print(f"{'PASS' if passed else 'FAIL'} nested working directory (exit {relocated.returncode})")
    failures += not passed
    print(f"scratch destination probe: {newly_checked} cases declined that the baseline allowed")
    total = len(cases) + 1
    print(f"scratch destination probe: {total - failures}/{total} cases passed")
    return int(bool(failures))


if __name__ == "__main__":
    raise SystemExit(main())
