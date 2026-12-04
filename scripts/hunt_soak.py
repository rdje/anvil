#!/usr/bin/env python3
"""Run the serial local hunt cohort once per UTC day when the host has room."""

from __future__ import annotations

import argparse
from collections import Counter
import datetime as dt
import fcntl
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

from hunt_sweep import finding_signature, swarm_findings


ROOT = Path(__file__).resolve().parents[1]
SCRATCH = ROOT / ".cache/scratch"
STATE = ".cache/scratch/hunt-soak"
PROFILES = ("default", "arithmetic-heavy")
SEEDS_PER_PROFILE = 2
TOOLS = "verilator,iverilog"
EXPECTED_ARMS = 2 * len(PROFILES) * SEEDS_PER_PROFILE
POLL_SECONDS = 900
EXIT_CODES = {"clean": 0, "finding": 1, "incomplete": 2, "deferred": 2}


def host_used_percent() -> float | None:
    """Use the same host-wide memory measurements as ram_guard."""
    try:
        if sys.platform == "darwin":
            sample = subprocess.run(["memory_pressure"], capture_output=True, text=True, timeout=5, check=True)
            free = re.search(r"memory free percentage:\s*(\d+)%", sample.stdout)
            return 100 - int(free[1]) if free else None
        if sys.platform.startswith("linux"):
            readings = dict(re.findall(r"^(MemTotal|MemAvailable):\s+(\d+)", Path("/proc/meminfo").read_text(), re.M))
            return 100 * (1 - int(readings["MemAvailable"]) / int(readings["MemTotal"]))
    except (OSError, KeyError, ValueError, ZeroDivisionError, subprocess.SubprocessError):
        return None
    return None


def campaign_rows(work: Path) -> tuple[list[dict], str | None]:
    """Read the final campaign or the completed-arm journal after an interruption."""
    report = work / "campaign.json"
    try:
        data = json.loads((ROOT / report).read_text(encoding="utf-8"))
        rows = data["runs"]
        if isinstance(rows, list) and all(isinstance(row, dict) and "outcome" in row for row in rows):
            return rows, report.as_posix()
    except (OSError, ValueError, KeyError, TypeError):
        pass

    journal = next((ROOT / work / "config").glob("swarm-*/progress.jsonl"), None)
    if journal is None:
        return [], None
    rows = []
    with journal.open(encoding="utf-8") as source:
        for line in source:
            try:
                row = json.loads(line)
            except json.JSONDecodeError:
                break
            if not isinstance(row, dict) or "outcome" not in row:
                break
            rows.append(row)
    return rows, journal.relative_to(ROOT).as_posix()


def run_campaign(state: Path, day: dt.date, lock_fd: int) -> dict:
    work = Path(tempfile.mkdtemp(prefix=f"{day}-", dir=state)).relative_to(ROOT)
    tmp = ROOT / work / "tmp"
    tmp.mkdir()
    seed = day.toordinal() * SEEDS_PER_PROFILE
    command = [
        "scripts/ram_guard.sh", "--threshold", "85", "--interval", "2", "--",
        "gtimeout", "-k", "4s", "150s", "sh", "-c", 'out=$1; shift; exec "$@" > "$out"',
        "hunt-soak", str(work / "campaign.json"), sys.executable, "scripts/hunt_sweep.py",
        "--swarm", "--profiles", ",".join(PROFILES), "--base-seed", str(seed),
        "--seeds", str(SEEDS_PER_PROFILE), "--tools", TOOLS, "--diff-sim", "--timeout", "15",
        "--config-dir", str(work / "config"), "--out", str(work / "bundles"), "--json",
    ]
    env = {**os.environ, "TMPDIR": str(tmp), "PYTHONDONTWRITEBYTECODE": "1",
           "ANVIL_SANDBOX_ROOT": str(work / "sandbox"), "ANVIL_TOOL_DEADLINE_SECS": "10"}
    with (ROOT / work / "runner.log").open("w", encoding="utf-8") as log:
        try:
            result = subprocess.run(command, cwd=ROOT, env=env, stdin=subprocess.DEVNULL,
                                    stdout=log, stderr=subprocess.STDOUT, pass_fds=(lock_fd,))
            exit_code = result.returncode
        except OSError as exc:
            print(exc, file=log)
            exit_code = None

    rows, evidence = campaign_rows(work)
    outcomes = Counter(row["outcome"] for row in rows)
    findings = []
    for row in rows:
        observations = [finding_signature(row["failures"][0])] if row["outcome"] == "generator_finding" else swarm_findings(row)
        for tool, detection, message in observations:
            findings.append({"case": row["profile"], "run_id": row["run_id"], "tool": tool,
                             "detection": detection, "message": message.replace(f"{ROOT}/", "")})
    expected_cases = {f"{profile}/{case_seed}/{arm}" for profile in PROFILES
                      for case_seed in range(seed, seed + SEEDS_PER_PROFILE) for arm in ("curated", "subset")}
    observed_cases = {row.get("profile") for row in rows}
    if findings:
        verdict = "finding"
    elif exit_code == 0 and outcomes == {"clean": EXPECTED_ARMS} and observed_cases == expected_cases:
        verdict = "clean"
    else:
        verdict = "incomplete"
    return {"verdict": verdict, "day": day.isoformat(), "base_seed": seed, "expected_arms": EXPECTED_ARMS,
            "outcomes": dict(outcomes), "findings": findings, "campaign_exit": exit_code, "evidence": evidence}


def due_run(state: Path) -> dict:
    state.mkdir(parents=True, exist_ok=True)
    with (state / "run.lock").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return {"verdict": "deferred", "reason": "another soak is running"}
        day = dt.datetime.now(dt.timezone.utc).date()
        today = state / f"{day}.json"
        if today.is_file():
            return {**json.loads(today.read_text(encoding="utf-8")), "already_run": True}
        used = host_used_percent()
        if used is None or used >= 80:
            return {"verdict": "deferred", "day": day.isoformat(), "host_used_percent": used,
                    "reason": "host memory reading unavailable or usage at least 80%"}
        result = run_campaign(state, day, lock.fileno())
        pending = today.with_suffix(".tmp")
        pending.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
        pending.replace(today)
        return result


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--status", action="store_true", help="read the newest saved verdict")
    mode.add_argument("--watch", action="store_true", help="check the schedule every 15 minutes")
    parser.add_argument("--state-dir", default=STATE, help="directory under .cache/scratch for the lock and results")
    args = parser.parse_args()
    state = (ROOT / args.state_dir).resolve()
    if state == SCRATCH or not state.is_relative_to(SCRATCH):
        parser.error("--state-dir must be a directory under .cache/scratch")
    os.chdir(ROOT)
    if args.status:
        latest = max(state.glob("????-??-??.json"), default=None)
        if latest is None:
            print(json.dumps({"verdict": "deferred", "reason": "no saved run"}))
            return 2
        result = json.loads(latest.read_text(encoding="utf-8"))
    elif args.watch:
        try:
            while True:
                result = due_run(state)
                if not result.get("already_run"):
                    print(json.dumps(result), flush=True)
                time.sleep(POLL_SECONDS)
        except KeyboardInterrupt:
            return 0
    else:
        result = due_run(state)
    print(json.dumps(result))
    return EXIT_CODES[result["verdict"]]


if __name__ == "__main__":
    sys.exit(main())
