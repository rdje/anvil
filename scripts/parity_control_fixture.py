"""Prepare private inputs for a control that runs the enumeration parity gate."""

import os
from pathlib import Path
import shutil
import subprocess
import sys


def prepare_parity_fixture(repo: Path, fixture: Path) -> dict[str, str]:
    """Copy the tracked sources and regenerate the two index views the gate reads."""
    git_dir = subprocess.check_output(
        ["git", "rev-parse", "--absolute-git-dir"], cwd=repo, text=True
    ).strip()
    git_index = subprocess.check_output(
        ["git", "rev-parse", "--path-format=absolute", "--git-path", "index"],
        cwd=repo, text=True,
    ).strip()
    paths = subprocess.check_output(["git", "ls-files", "-z"], cwd=repo).split(b"\0")
    for path in filter(None, paths):
        relative = Path(os.fsdecode(path))
        source = repo / relative
        if source.is_symlink() or source.is_file():
            target = fixture / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, target, follow_symlinks=False)

    env = {
        **os.environ,
        "GIT_DIR": git_dir,
        "GIT_INDEX_FILE": git_index,
        "GIT_WORK_TREE": str(fixture),
        "GIT_OPTIONAL_LOCKS": "0",
        "PYTHONDONTWRITEBYTECODE": "1",
    }
    for script in ("scripts/gen_task_index.py", "scripts/gen_dev_notes_index.py"):
        result = subprocess.run(
            [sys.executable, script], cwd=fixture, env=env, capture_output=True, text=True
        )
        if result.returncode != 0:
            raise RuntimeError(f"{script} failed to generate the fixture\n{result.stderr}")
    return env
