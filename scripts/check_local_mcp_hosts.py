#!/usr/bin/env python3
"""Exercise installed MCP clients against the local ANVIL release binaries."""

import argparse
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import queue
import shlex
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time


ROOT = Path(__file__).resolve().parents[1]
RELEASE = ROOT / "target/release"
SCRATCH = ROOT / ".cache/scratch/agent-app-integration/regression"
MARKER = "ANVIL_LOCAL_HOST_TRIAL"
PROMPT = f"{MARKER}. Generate a default ANVIL DUT with seed 42 and return its artifact URI."
MODEL = "claude-sonnet-4-6"
TIMEOUT = 40


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def verify_descriptor(value, reference):
    require(value.get("run_id") == reference["request"]["run_id"], "unexpected seed-42 run ID")
    require(value.get("kind") == "module", "the generated artifact is not a module")
    require(value.get("resources", {}).get("sv") == reference["artifact"]["sv"]["uri"],
            "unexpected SystemVerilog URI")


@contextmanager
def child(args, workspace, env, **streams):
    process = subprocess.Popen(
        args, cwd=workspace, env=env, text=True, encoding="utf-8",
        start_new_session=True, **streams,
    )
    try:
        yield process
    finally:
        if process.poll() is None:
            try:
                os.killpg(process.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        process.wait(timeout=5)


def run(args, workspace, env, log):
    with child(
        args, workspace, env, stdin=subprocess.DEVNULL,
        stdout=subprocess.PIPE, stderr=subprocess.PIPE,
    ) as process:
        stdout, stderr = process.communicate(timeout=TIMEOUT)
    with log.open("a", encoding="utf-8") as file:
        file.write(f"$ {shlex.join(map(str, args))}\n{stdout}{stderr}\n")
    require(process.returncode == 0, f"{args[0]} exited {process.returncode}; see {log.relative_to(ROOT)}")
    return stdout


def isolated_environment(workspace):
    for name in ("profile", "tmp", "sandbox", "state"):
        (workspace / name).mkdir()
    env = {name: os.environ[name] for name in ("HOME", "USER", "LANG", "TERM") if name in os.environ}
    env.update(
        PATH=f"{RELEASE}:/usr/bin:/bin",
        TMPDIR=str(workspace / "tmp"),
        ANVIL_SANDBOX_ROOT=str(workspace / "sandbox"),
        XDG_CONFIG_HOME=str(workspace / "state"),
        XDG_CACHE_HOME=str(workspace / "state"),
        XDG_STATE_HOME=str(workspace / "state"),
        HTTP_PROXY="http://127.0.0.1:1",
        HTTPS_PROXY="http://127.0.0.1:1",
        NO_PROXY="127.0.0.1",
    )
    return env


class MessagesHandler(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def reply(self, body, content_type="application/json", status=200):
        payload = body if isinstance(body, bytes) else json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def do_GET(self):
        self.reply({"object": "list", "data": []})

    def do_POST(self):
        request = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        path = self.path.split("?", 1)[0]
        if path == "/v1/messages/count_tokens":
            self.reply({"input_tokens": 100})
            return
        if path != "/v1/messages":
            self.reply({"type": "error", "error": {"message": "unknown fixture endpoint"}}, status=404)
            return
        try:
            block = self.answer(request)
        except (RuntimeError, ValueError, KeyError, TypeError) as error:
            self.server.failure = str(error)
            self.reply({"type": "error", "error": {"message": str(error)}}, status=400)
            return
        self.send_message(request, block)

    def answer(self, request):
        messages = request.get("messages", [])
        results = {
            block["tool_use_id"]: block["content"]
            for message in messages
            if isinstance(message.get("content"), list)
            for block in message["content"]
            if block.get("type") == "tool_result"
        }
        if "toolu_anvil_validate" in results:
            result = tool_result_json(results["toolu_anvil_validate"])
            require(result.get("ok") is False and result.get("declined"), "expected declined validation")
            require(
                [entry["tool"] for entry in result["tools_not_run"]] == ["verilator"],
                "the missing validator was not identified",
            )
            self.server.checked_absence = True
        elif "toolu_anvil_generate" in results:
            verify_descriptor(tool_result_json(results["toolu_anvil_generate"]), self.server.reference)
            self.server.generated = True
            if self.server.validator:
                return {
                    "type": "tool_use", "name": self.server.validator, "id": "toolu_anvil_validate",
                    "input": {"seed": 42, "tools": ["verilator"]},
                }
        elif MARKER in json.dumps(messages):
            offered = {tool["name"] for tool in request.get("tools", [])}
            require(self.server.generator in offered, "the host did not discover ANVIL generate")
            if self.server.validator:
                require(self.server.validator in offered, "the host did not discover ANVIL validate")
            return {
                "type": "tool_use", "name": self.server.generator, "id": "toolu_anvil_generate",
                "input": {"seed": 42},
            }
        return {"type": "text", "text": "ANVIL local host test completed."}

    def send_message(self, request, block):
        is_tool = block["type"] == "tool_use"
        stop = "tool_use" if is_tool else "end_turn"
        message = {
            "id": f"msg_anvil_{stop}", "type": "message", "role": "assistant", "model": request["model"],
            "content": [block], "stop_reason": stop, "stop_sequence": None,
            "usage": {"input_tokens": 5, "output_tokens": 5},
        }
        if not request.get("stream"):
            self.reply(message)
            return

        def event(kind, **fields):
            return f"event: {kind}\ndata: {json.dumps(dict(type=kind, **fields))}\n\n"

        if is_tool:
            start = {**block, "input": {}}
            delta = {"type": "input_json_delta", "partial_json": json.dumps(block["input"])}
        else:
            start = {**block, "text": ""}
            delta = {"type": "text_delta", "text": block["text"]}
        stream = (
            event("message_start", message={**message, "content": [], "stop_reason": None})
            + event("content_block_start", index=0, content_block=start)
            + event("content_block_delta", index=0, delta=delta)
            + event("content_block_stop", index=0)
            + event("message_delta", delta={"stop_reason": stop, "stop_sequence": None},
                    usage={"output_tokens": 5})
            + event("message_stop")
        )
        self.reply(stream.encode(), "text/event-stream")


def tool_result_json(content):
    if isinstance(content, list):
        content = next((block["text"] for block in content if block.get("type") == "text"), "")
    start = content.find("{")
    require(start >= 0, "the host did not return a JSON tool result")
    value, _ = json.JSONDecoder().raw_decode(content[start:])
    return value


@contextmanager
def messages_fixture(reference, generator, validator=None):
    with ThreadingHTTPServer(("127.0.0.1", 0), MessagesHandler) as server:
        server.reference = reference
        server.generator = generator
        server.validator = validator
        server.generated = False
        server.checked_absence = False
        server.failure = None
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        try:
            yield server, f"http://127.0.0.1:{server.server_port}"
            require(not server.failure, server.failure)
            require(server.generated, "the host did not return the generated artifact")
            require(not validator or server.checked_absence, "the missing-validator result was not received")
        finally:
            server.shutdown()
            thread.join(timeout=5)


def check_claude(executable, workspace, env, log, reference):
    env.update(CLAUDE_CONFIG_DIR=str(workspace / "profile"), DISABLE_AUTOUPDATER="1",
               CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC="1", ENABLE_TOOL_SEARCH="false")
    stage = run([sys.executable, ROOT / "scripts/stage_claude_marketplace.py"], ROOT, env, log).strip()
    marketplace = ROOT / stage
    run([executable, "plugin", "validate", marketplace], workspace, env, log)
    run([executable, "plugin", "marketplace", "add", marketplace], workspace, env, log)
    run([executable, "plugin", "install", "anvil@anvil-local"], workspace, env, log)
    health = run([executable, "mcp", "list"], workspace, env, log)
    require(any("plugin:anvil:anvil" in line and "Connected" in line for line in health.splitlines()),
            "the installed Claude MCP server did not connect")
    tool = "mcp__plugin_anvil_anvil__generate"
    with messages_fixture(reference, tool) as (_, url):
        env.update(ANTHROPIC_API_KEY="fixture-key", ANTHROPIC_BASE_URL=url)
        run([executable, "-p", "--no-session-persistence", "--model", MODEL,
             "--permission-mode", "default", "--allowedTools", tool,
             "--disallowedTools", "Bash,WebFetch,WebSearch", "--", PROMPT],
            workspace, env, log)


def check_kimi(executable, workspace, env, log, reference):
    profile = workspace / "profile"
    shutil.copyfile(ROOT / "integrations/kimi/mcp.json", profile / "mcp.json")
    bin_dir = workspace / "bin"
    bin_dir.mkdir()
    launch = bin_dir / "anvil-mcp"
    server_path = shlex.quote(str(RELEASE / "anvil-mcp"))
    launch.write_text(f'#!/bin/sh\nexport PATH=/usr/bin:/bin\nexec {server_path} "$@"\n', encoding="utf-8")
    launch.chmod(0o700)
    env.update(KIMI_CODE_HOME=str(profile), KIMI_CODE_NO_AUTO_UPDATE="1",
               KIMI_DISABLE_TELEMETRY="1", KIMI_DISABLE_CRON="1", PATH=f"{bin_dir}:/usr/bin:/bin")
    generator = "mcp__anvil__generate"
    validator = "mcp__anvil__validate"
    with messages_fixture(reference, generator, validator) as (_, url):
        (profile / "config.toml").write_text(f"""
default_model = "fixture"
[providers.fixture]
type = "anthropic"
base_url = "{url}"
api_key = "fixture-key"
[models.fixture]
provider = "fixture"
model = "{MODEL}"
max_context_size = 100000
[mcp]
startup_wait_ms = 10000
[[permission.rules]]
decision = "allow"
pattern = "{generator}"
[[permission.rules]]
decision = "allow"
pattern = "{validator}"
""", encoding="utf-8")
        run([executable, "-p", PROMPT + " Also check whether Verilator is available."],
            workspace, env, log)
    require(not any((workspace / "sandbox").iterdir()), "the validation sandbox was left behind")


def read_messages(process, responses, transcript):
    try:
        with transcript.open("w", encoding="utf-8") as log:
            for line in process.stdout:
                log.write(line)
                responses.put(json.loads(line))
    except (OSError, ValueError) as error:
        responses.put(error)
    finally:
        responses.put(None)


def app_server_request(process, responses, identifier, method, params):
    process.stdin.write(json.dumps({"id": identifier, "method": method, "params": params}) + "\n")
    process.stdin.flush()
    deadline = time.monotonic() + 15
    while time.monotonic() < deadline:
        try:
            reply = responses.get(timeout=max(0.1, deadline - time.monotonic()))
        except queue.Empty:
            break
        if isinstance(reply, Exception):
            raise RuntimeError(f"Codex could not be read during {method}") from reply
        require(reply is not None, f"Codex closed its protocol stream during {method}")
        if reply.get("id") == identifier:
            require("error" not in reply, f"{method}: {reply.get('error')}")
            return reply["result"]
    raise RuntimeError(f"Codex did not answer {method}")


def check_codex(executable, workspace, env, log, reference):
    env["CODEX_HOME"] = str(workspace / "profile")
    command = [executable, "app-server", "--listen", "stdio://"]
    for setting in (
        'mcp_servers.anvil.command="anvil-mcp"',
        "mcp_servers.anvil.required=true",
        "features.hooks=false",
        "features.plugins=false",
        "features.remote_plugin=false",
        "analytics.enabled=false",
        "feedback.enabled=false",
        'web_search="disabled"',
    ):
        command.extend(["-c", setting])
    responses = queue.Queue()
    with log.open("a", encoding="utf-8") as errors:
        with child(command, workspace, env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                   stderr=errors) as process:
            reader = threading.Thread(
                target=read_messages, args=(process, responses, workspace / "app-server.jsonl"), daemon=True,
            )
            reader.start()

            def call(identifier, method, params):
                return app_server_request(process, responses, identifier, method, params)

            call(1, "initialize", {"clientInfo": {"name": "anvil_local_trial", "version": "0.1.0"}})
            process.stdin.write('{"method":"initialized"}\n')
            process.stdin.flush()
            entries = call(2, "mcpServerStatus/list", {"serverName": "anvil"})["data"]
            require(len(entries) == 1 and entries[0]["name"] == "anvil", "Codex did not discover ANVIL")
            require("generate" in entries[0]["tools"], "Codex did not discover ANVIL generate")
            started = call(3, "thread/start", {
                "cwd": str(workspace), "ephemeral": True, "sandbox": "read-only", "approvalPolicy": "never",
            })
            thread_id = started["thread"]["id"]
            generated = call(4, "mcpServer/tool/call", {
                "threadId": thread_id, "server": "anvil", "tool": "generate", "arguments": {"seed": 42},
            })
            descriptor = generated.get("structuredContent") or tool_result_json(generated["content"])
            verify_descriptor(descriptor, reference)
            result = call(5, "mcpServer/resource/read", {
                "threadId": thread_id, "server": "anvil", "uri": reference["artifact"]["sv"]["uri"],
            })
            source = run([RELEASE / "anvil", "--seed", "42"], workspace, env, log)
            require(result["contents"][0]["text"] == source, "Codex resource differed from CLI output")
            process.stdin.close()
            require(process.wait(timeout=5) == 0, "Codex did not exit cleanly")
    reader.join(timeout=5)


def main():
    checks = {"claude": check_claude, "kimi": check_kimi, "codex": check_codex}
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--host", choices=checks, action="append", help="check this host; default checks all three")
    options = parser.parse_args()
    require(os.name == "posix", "the local host checks require a macOS or Linux shell")
    for name in ("anvil", "anvil-mcp"):
        binary = (RELEASE / name).resolve()
        require(binary.is_file() and os.access(binary, os.X_OK), f"build the release {name} binary first")
        require(binary.is_relative_to(ROOT) and binary.stat().st_dev == ROOT.stat().st_dev,
                f"the {name} binary must be in the repository and on its volume")
    location = SCRATCH.resolve()
    require(location.is_relative_to(ROOT), "scratch must be inside the repository")
    ancestor = next(path for path in (location, *location.parents) if path.exists())
    require(ancestor.stat().st_dev == ROOT.stat().st_dev, "scratch must be on the repository volume")
    location.mkdir(parents=True, exist_ok=True)
    workspace = Path(tempfile.mkdtemp(prefix="hosts-", dir=location))
    print(f"Trial data: {workspace.relative_to(ROOT)}", flush=True)
    reference_dir = workspace / "reference"
    reference_dir.mkdir()
    reference = json.loads(run([RELEASE / "anvil", "--seed", "42", "--introspect"], reference_dir,
                               isolated_environment(reference_dir), reference_dir / "cli.log"))
    for name in dict.fromkeys(options.host or checks):
        executable = shutil.which(name)
        require(executable, f"install {name} and place it on PATH")
        host_dir = workspace / name
        host_dir.mkdir()
        env = isolated_environment(host_dir)
        log = host_dir / "client.log"
        checks[name](executable, host_dir, env, log, reference)
        version = run([executable, "--version"], host_dir, env, log).strip()
        print(f"{name} ({version}): verified local ANVIL generation for seed 42", flush=True)


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, subprocess.SubprocessError, ValueError, KeyError) as error:
        print(f"Local MCP host check failed: {error}", file=sys.stderr)
        sys.exit(1)
