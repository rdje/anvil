"""Run a bounded downstream tool with repository-local scratch."""

from __future__ import annotations

import contextlib
import os
import pathlib
import signal
import subprocess
import time


def run_replay_tool(command: list[str], work: pathlib.Path, timeout: int,
                    deadline: float | None = None, *, cwd: pathlib.Path | None = None) -> subprocess.CompletedProcess:
    """Use the remaining simulation budget, with on-volume scratch and descendant cleanup."""
    work = work.resolve()
    tmp = work / "tmp"
    tmp.mkdir(parents=True, exist_ok=True)
    if deadline is not None:
        timeout = min(timeout, deadline - time.monotonic())
        if timeout <= 0:
            raise subprocess.TimeoutExpired(command, 0)
    with subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, errors="replace",
                          cwd=cwd or work, env={**os.environ, "TMPDIR": str(tmp)}, stdin=subprocess.DEVNULL) as child:
        try:
            stdout, stderr = child.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            # Keep the host RAM guard's process group. Collect descendants before killing their parent.
            pids = [child.pid]
            for pid in pids:
                try:
                    below = subprocess.run(["pgrep", "-P", str(pid)], capture_output=True, text=True, timeout=1)
                    pids.extend(int(line) for line in below.stdout.splitlines() if line.isdigit())
                except (OSError, subprocess.TimeoutExpired):
                    break
            for pid in pids:
                with contextlib.suppress(ProcessLookupError):
                    os.kill(pid, signal.SIGKILL)
            raise
    return subprocess.CompletedProcess(command, child.returncode, stdout, stderr)
