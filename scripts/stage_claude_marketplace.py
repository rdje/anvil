#!/usr/bin/env python3
"""Stage a private Claude Code marketplace from a built ANVIL server."""

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


ROOT = Path(__file__).resolve().parents[1]
MANIFESTS = ROOT / "integrations" / "claude"
MARKETPLACE_MANIFEST = Path(".claude-plugin/marketplace.json")
PLUGIN_MANIFEST = Path("plugins/anvil/.claude-plugin/plugin.json")
MCP_MANIFEST = Path("plugins/anvil/.mcp.json")
STAGING = ROOT / ".cache" / "scratch" / "agent-app-integration" / "claude"
EXECUTABLE = "anvil-mcp.exe" if os.name == "nt" else "anvil-mcp"


def server_version(binary: Path) -> str:
    initialize = {
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": {"name": "anvil-marketplace-stager", "version": "1.0.0"},
        },
    }
    reply = subprocess.run(
        [binary],
        cwd=ROOT,
        input=json.dumps(initialize) + "\n",
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    info = json.loads(reply.stdout)["result"]["serverInfo"]
    if not isinstance(info, dict) or info.get("name") != "anvil-mcp":
        raise ValueError("the executable did not identify itself as anvil-mcp")
    version = info.get("version")
    if not isinstance(version, str) or not version:
        raise ValueError("the server did not report a package version")
    return version


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--binary",
        type=Path,
        default=Path("target/release") / EXECUTABLE,
        help="path to the native anvil-mcp binary, relative to the repository root",
    )
    args = parser.parse_args()
    binary = (ROOT / args.binary).resolve()
    root_device = ROOT.stat().st_dev
    if not binary.is_relative_to(ROOT):
        parser.error("the server binary must be inside this repository")
    if not binary.is_file() or not os.access(binary, os.X_OK):
        parser.error(f"build anvil-mcp or supply an executable with --binary: {args.binary}")
    if binary.stat().st_dev != root_device:
        parser.error("the server binary must be on the repository volume")

    staging = STAGING.resolve()
    if not staging.is_relative_to(ROOT):
        parser.error("the staging directory must be inside this repository")
    ancestor = next(path for path in (staging, *staging.parents) if path.exists())
    if ancestor.stat().st_dev != root_device:
        parser.error("the staging directory must be on the repository volume")
    staging.mkdir(parents=True, exist_ok=True)

    workspace = Path(tempfile.mkdtemp(prefix="marketplace-", dir=staging))
    marketplace = workspace / "marketplace"
    try:
        for manifest in (MARKETPLACE_MANIFEST, PLUGIN_MANIFEST, MCP_MANIFEST):
            target = marketplace / manifest
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(MANIFESTS / manifest, target)
        installed_binary = marketplace / "plugins" / "anvil" / "bin" / EXECUTABLE
        installed_binary.parent.mkdir()
        shutil.copy2(binary, installed_binary)
        try:
            version = server_version(installed_binary)
        except (OSError, subprocess.SubprocessError, KeyError, TypeError, ValueError) as error:
            parser.error(f"could not read the ANVIL version from {args.binary}: {error}")

        plugin_manifest = marketplace / PLUGIN_MANIFEST
        metadata = json.loads(plugin_manifest.read_text(encoding="utf-8"))
        metadata["version"] = version
        plugin_manifest.write_text(json.dumps(metadata, indent=2) + "\n", encoding="utf-8")
        if os.name == "nt":
            manifest = marketplace / MCP_MANIFEST
            data = json.loads(manifest.read_text(encoding="utf-8"))
            data["mcpServers"]["anvil"]["command"] += ".exe"
            manifest.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    except BaseException:
        shutil.rmtree(workspace, ignore_errors=True)
        raise

    print(marketplace.relative_to(ROOT))


if __name__ == "__main__":
    main()
