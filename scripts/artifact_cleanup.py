#!/usr/bin/env python3
"""Clean up generated artifacts, deleting only what is PROVED safe to delete.

`ARTIFACT-CLEANUP.1`. The owner's session-start directive asks for a roughly daily cleanup of
logs, `.bin` files and other stray artifacts, "only when deletion is 100% safe". Safety here is
a property each deleted path has to EARN, because `CI-GATE-HEALTH.14` recorded what the
alternative costs: "looks disposable" was how a summary line nearly carried a deletion past a
citation that was really there.

THREE CLASSES, each with its own reason a deletion cannot lose anything:

  log           an ignored `*.log` under `.cache/` or `target/tmp/` whose BASENAME no tracked
                file mentions and whose process fixture is eligible for cleanup. A generic
                basename can keep multiple logs because citations take precedence.
  incremental   a `target/<profile>/incremental` tree. It holds the `.bin` files the directive
                names, and cargo regenerates all of it. It goes whole, because removing single
                files from a session directory leaves a state cargo did not write. Cleanup holds
                the profile's Cargo lock through deletion and skips a profile already locked.
  dead-process  a `.cache/anvil-sandbox/*-p<pid>` directory whose process is gone. These are
                the per-process test fixtures `crate::paths::process_scratch` mints; the next
                run mints its own. Live processes, cited logs and protected contents keep the tree.

The run refuses tracked paths under `.cache/` or `target/`. All classes exclude nested Git
repositories, symlinks, and paths on other volumes. The log walk also keeps `.cache/local-references`,
`.cache/mdbook` and `.cache/negative-control`.
`.cache/scratch/` directories are not removed wholesale: `untracked_producer_census.py` finds
published claims citing scripts in there, and that census says plainly it is no cleanup
instruction.

DRY RUN BY DEFAULT. `--apply` deletes, and re-censuses afterward so "removed" is measured rather
than asserted. `--record` also overwrites `docs/ARTIFACT_CLEANUP.md` with today's date and the
one-line summary this run computed.

NOT A GATE, and absent from `scripts/check_doctrines.sh`: the exit code is instrument health, the
clock is read for the record's date, and it mutates ignored files. `0` ran, `2` refused or a floor
tripped. `--self-test` runs on constructed inputs and needs no real candidates.
"""

from __future__ import annotations

import argparse
import datetime
import fcntl
import os
import re
import shutil
import stat
import subprocess
import sys
import tempfile
from contextlib import ExitStack, contextmanager
from pathlib import PurePath

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RECORD = "docs/ARTIFACT_CLEANUP.md"
SANDBOX = ".cache/anvil-sandbox"
SCRATCH = ".cache/scratch"
EXEMPT_STORES = (".cache/local-references", ".cache/mdbook", ".cache/negative-control")
PROCESS_DIR = re.compile(r"-p(\d+)$")


def git(*args: str) -> str:
    return subprocess.run(
        ["git", *args], cwd=ROOT, check=True, capture_output=True, text=True, errors="replace"
    ).stdout


def is_exempt(rel: str) -> bool:
    return any(rel == s or rel.startswith(s + "/") for s in EXEMPT_STORES)


def owned_directory(path: str, device: int) -> bool:
    try:
        info = os.lstat(path)
    except OSError:
        return False
    if not stat.S_ISDIR(info.st_mode) or info.st_dev != device:
        return False
    if os.path.lexists(os.path.join(path, ".git")):
        return False
    return not all(os.path.lexists(os.path.join(path, name))
                   for name in ("HEAD", "objects", "refs"))


def owned_scratch_path(root: str, rel: str, device: int) -> bool:
    relative = PurePath(rel)
    if relative.is_absolute() or not relative.parts or ".." in relative.parts:
        return False
    path = root
    for part in relative.parts:
        path = os.path.join(path, part)
        if not owned_directory(path, device):
            return False
    return True


def regular_file(path: str, device: int) -> bool:
    try:
        info = os.lstat(path)
    except OSError:
        return False
    return stat.S_ISREG(info.st_mode) and info.st_dev == device


def owned_scratch_tree(root: str, rel: str, device: int) -> bool:
    if not owned_scratch_path(root, rel, device):
        return False
    errors = []
    for path, dirs, files in os.walk(os.path.join(root, rel), onerror=errors.append):
        if any(not owned_directory(os.path.join(path, name), device) for name in dirs):
            return False
        if any(not regular_file(os.path.join(path, name), device) for name in files):
            return False
    return not errors


def temporary_scratch_root() -> str:
    device = os.stat(ROOT).st_dev
    for rel in (".cache", SCRATCH):
        path = os.path.join(ROOT, rel)
        if not os.path.lexists(path):
            os.mkdir(path)
        if not owned_directory(path, device):
            raise SystemExit(f"artifact-cleanup: REFUSED: {rel} is outside owned scratch")
    return os.path.join(ROOT, SCRATCH)


def find_logs(root: str) -> list[str]:
    """Find local regular logs outside protected folders and nested repositories."""
    device = os.stat(root).st_dev
    found: list[str] = []
    for base in (".cache", "target/tmp"):
        if not owned_scratch_path(root, base, device):
            continue
        for dirpath, dirnames, filenames in os.walk(os.path.join(root, base)):
            rel_dir = os.path.relpath(dirpath, root)
            dirnames[:] = [d for d in dirnames if not is_exempt(os.path.join(rel_dir, d))
                           and owned_directory(os.path.join(dirpath, d), device)]
            for name in filenames:
                full = os.path.join(dirpath, name)
                if name.endswith(".log") and regular_file(full, device):
                    found.append(os.path.relpath(full, root))
    return sorted(found)


def find_incremental(root: str) -> list[str]:
    target = os.path.join(root, "target")
    device = os.stat(root).st_dev
    if not owned_directory(target, device):
        return []
    paths = (os.path.join("target", p, "incremental") for p in sorted(os.listdir(target)))
    return [p for p in paths if owned_scratch_tree(root, p, device)]


@contextmanager
def lock_profile(root: str, incremental: str, create: bool = False):
    """Hold the Cargo profile lock while the caller works with its incremental tree."""
    lock = os.path.join(root, os.path.dirname(incremental), ".cargo-lock")
    flags = os.O_RDWR | os.O_NOFOLLOW
    if create:
        flags |= os.O_CREAT
    try:
        fd = os.open(lock, flags, 0o600)
    except FileNotFoundError:
        yield not create
        return
    except OSError:
        yield False
        return
    try:
        info = os.fstat(fd)
        if not stat.S_ISREG(info.st_mode) or info.st_dev != os.stat(root).st_dev:
            yield False
            return
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            yield False
        else:
            yield True
    finally:
        os.close(fd)


def find_process_dirs(root: str) -> list[tuple[str, int]]:
    sandbox = os.path.join(root, SANDBOX)
    device = os.stat(root).st_dev
    if not owned_scratch_path(root, SANDBOX, device):
        return []
    found = []
    for name in sorted(os.listdir(sandbox)):
        match = PROCESS_DIR.search(name)
        rel = os.path.join(SANDBOX, name)
        if match and owned_directory(os.path.join(root, rel), device):
            found.append((rel, int(match.group(1))))
    return found


def pid_alive(pid: int) -> bool:
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        return True
    return True


def cited_basenames(basenames: set[str]) -> set[str]:
    """The subset of `basenames` some tracked file mentions, by fixed-string search."""
    if not basenames:
        return set()
    with tempfile.NamedTemporaryFile(
        "w", dir=temporary_scratch_root(), suffix=".patterns", delete=False
    ) as fh:
        fh.write("\n".join(sorted(basenames)) + "\n")
        patterns = fh.name
    try:
        proc = subprocess.run(
            ["git", "grep", "-I", "-h", "-o", "-F", "-f", patterns],
            cwd=ROOT, capture_output=True, text=True, errors="replace",
        )
        if proc.returncode not in (0, 1):  # 1 is git grep's "no match"; anything else is broken.
            raise SystemExit(f"artifact-cleanup: git grep failed: {proc.stderr.strip()}")
        return set(proc.stdout.split("\n")) & basenames
    finally:
        os.unlink(patterns)


def partition(logs, process_dirs, cited, protect_process_dir):
    """Pure decision: which candidates go, and why each kept one stays."""
    protected = {PurePath(p) for p, pid in process_dirs if protect_process_dir(p, pid)}
    kept_logs = [p for p in logs if os.path.basename(p) in cited
                 or any(parent in protected for parent in PurePath(p).parents)]
    protected_dirs = protected | {parent for p in kept_logs for parent in PurePath(p).parents}
    remove_dirs = [p for p, _ in process_dirs if PurePath(p) not in protected_dirs]
    kept_dirs = [p for p, _ in process_dirs if PurePath(p) in protected_dirs]
    recursive = set(map(PurePath, remove_dirs))
    protected_logs = set(kept_logs)
    remove_logs = [p for p in logs if p not in protected_logs
                   and not any(parent in recursive for parent in PurePath(p).parents)]
    return remove_logs, kept_logs, remove_dirs, kept_dirs


def size_of(root: str, rel: str) -> tuple[int, int]:
    """(files, bytes) under one path, without following symlinks."""
    full = os.path.join(root, rel)
    info = os.lstat(full)
    if stat.S_ISREG(info.st_mode):
        return 1, info.st_size
    if not stat.S_ISDIR(info.st_mode):
        return 0, 0
    files = size = 0
    for dirpath, _, filenames in os.walk(full):
        for name in filenames:
            files += 1
            size += os.lstat(os.path.join(dirpath, name)).st_size
    return files, size


def remove(root: str, rel: str) -> None:
    full = os.path.join(root, rel)
    device = os.stat(root).st_dev
    if stat.S_ISDIR(os.lstat(full).st_mode):
        if not owned_scratch_tree(root, rel, device):
            raise SystemExit(f"artifact-cleanup: REFUSED: unsafe tree {rel!r}")
        shutil.rmtree(full)
    else:
        if not owned_scratch_path(root, os.path.dirname(rel), device) or not regular_file(full, device):
            raise SystemExit(f"artifact-cleanup: REFUSED: unsafe file {rel!r}")
        os.unlink(full)


def mib(size: int) -> str:
    return f"{size / (1024 * 1024):,.1f} MiB"


def assert_nothing_tracked() -> None:
    tracked = git("ls-files", "--", ".cache", "target").split()
    if tracked:
        raise SystemExit(f"artifact-cleanup: REFUSED: {len(tracked)} tracked path(s) under the "
                         f"scratch roots, first {tracked[0]!r}; this tool assumes none")


def run(apply: bool, record: bool) -> int:
    assert_nothing_tracked()
    temporary_scratch_root()
    tracked_files = len(git("ls-files").splitlines())
    if tracked_files == 0:  # A citation search over nothing would clear every log.
        print("artifact-cleanup: FLOOR: no tracked files to search for citations", file=sys.stderr)
        return 2

    logs = find_logs(ROOT)
    cited = cited_basenames({os.path.basename(p) for p in logs})
    device = os.stat(ROOT).st_dev
    remove_logs, kept_logs, remove_dirs, kept_dirs = partition(
        logs, find_process_dirs(ROOT), cited,
        lambda path, pid: pid_alive(pid) or not owned_scratch_tree(ROOT, path, device))

    with ExitStack() as locks:
        incremental, locked = [], []
        for tree in find_incremental(ROOT):
            acquired = locks.enter_context(lock_profile(ROOT, tree, create=apply))
            (incremental if acquired else locked).append(tree)

        classes = [("log", remove_logs), ("incremental", incremental), ("dead-process", remove_dirs)]
        rows = [(name, len(paths), *map(sum, zip(*(size_of(ROOT, p) for p in paths))))
                if paths else (name, 0, 0, 0) for name, paths in classes]

        print(f"artifact-cleanup: citations searched in {tracked_files} tracked files; "
              f"{len(logs)} logs found, {len(cited)} distinct basenames cited")
        print(f"{'class':<14}{'paths':>8}{'files':>9}{'size':>14}")
        for name, count, files, size in rows:
            print(f"{name:<14}{count:>8}{files:>9}{mib(size):>14}")
        cited_logs = sum(os.path.basename(p) in cited for p in kept_logs)
        print(f"kept: {cited_logs} cited logs, {len(kept_logs) - cited_logs} other protected logs, "
              f"{len(kept_dirs)} protected process dirs"
              + (f"; skipped while cargo builds them: {', '.join(locked)}" if locked else ""))

        if not apply:
            print("dry run: nothing deleted (--apply deletes)")
            return 0

        for _, paths in classes:
            for rel in paths:
                remove(ROOT, rel)

        survivors = [p for _, paths in classes for p in paths if os.path.lexists(os.path.join(ROOT, p))]
        if survivors:
            print(f"artifact-cleanup: FLOOR: {len(survivors)} path(s) survived, first {survivors[0]}",
                  file=sys.stderr)
            return 2

        total = sum(row[3] for row in rows)
        summary = (f"removed {rows[0][1]} uncited logs, {rows[1][1]} incremental "
                   f"tree(s) ({rows[1][2]} files) and {rows[2][1]} dead-process dirs, {mib(total)} "
                   f"in all; kept {cited_logs} cited logs")
        print(f"applied: {summary}")
        if record:
            with open(os.path.join(ROOT, RECORD), "w", encoding="utf-8") as fh:
                fh.write(f"# Artifact cleanup — latest run\n\n"
                         f"- date: `{datetime.date.today().isoformat()}`\n"
                         f"- summary: {summary}\n")
            print(f"recorded: {RECORD}")
        return 0


def self_test() -> int:
    """Rung R1 checks in a throwaway tree under `.cache/scratch/`."""
    checks = failures = 0

    def check(label: str, ok: bool) -> None:
        nonlocal checks, failures
        checks += 1
        print(f"{'PASS' if ok else 'FAIL'}  {label}")
        failures += 0 if ok else 1

    logs = [".cache/a/keep.log", ".cache/b/drop.log", "target/tmp/x/keep.log"]
    dirs = [(f"{SANDBOX}/fix-p1", 1), (f"{SANDBOX}/fix-p2", 2)]
    gone, kept, gone_dirs, kept_dirs = partition(logs, dirs, {"keep.log"}, lambda _, pid: pid == 1)
    check("S1 an uncited log is removed", gone == [".cache/b/drop.log"])
    check("S2 a cited basename keeps every log of that name", len(kept) == 2)
    check("S3 a dead pid's dir is removed", gone_dirs == [f"{SANDBOX}/fix-p2"])
    check("S4 a live pid's dir is kept", kept_dirs == [f"{SANDBOX}/fix-p1"])

    gone, kept, _, _ = partition(logs, [], set(), lambda _, __: True)
    check("S5 with no citation everything is a candidate (denominator held)",
          len(gone) == 3 and not kept)
    check("S6 this process counts as alive", pid_alive(os.getpid()))

    with tempfile.TemporaryDirectory(dir=temporary_scratch_root()) as tree:
        def make(rel: str, body: str = "x") -> None:
            full = os.path.join(tree, rel)
            os.makedirs(os.path.dirname(full), exist_ok=True)
            with open(full, "w", encoding="utf-8") as fh:
                fh.write(body)

        make(".cache/scratch/run.log")
        make(".cache/scratch/keep.sv")
        make(".cache/local-references/sv/lrm.log")
        make(".cache/mdbook/1.0/install.log")
        make(".cache/negative-control/backup.log")
        make("target/tmp/t/run.log")
        make("target/debug/incremental/s/dep-graph.bin")
        make("target/debug/deps/lib.rlib")
        make(f"{SANDBOX}/fix-p7/file.sv")
        make(f"{SANDBOX}/evidence-bank/file.sv")
        os.symlink(os.path.join(tree, ".cache/scratch/keep.sv"),
                   os.path.join(tree, ".cache/scratch/link.log"))

        found = find_logs(tree)
        check("S7 logs are found under both roots",
              found == [".cache/scratch/run.log", "target/tmp/t/run.log"])
        check("S8 the three exempt stores contribute nothing",
              not any("local-references" in p or "mdbook" in p or "negative-control" in p
                      for p in found))
        check("S9 a symlink named *.log is not a candidate",
              ".cache/scratch/link.log" not in found)
        check("S10 incremental is found per profile",
              find_incremental(tree) == ["target/debug/incremental"])
        check("S11 only a -p<pid> directory is a process dir",
              [p for p, _ in find_process_dirs(tree)] == [f"{SANDBOX}/fix-p7"])
        check("S12 size counts files and bytes",
              size_of(tree, f"{SANDBOX}/fix-p7") == (1, 1))

        lock_path = os.path.join(tree, "target/debug/.cargo-lock")
        with lock_profile(tree, "target/debug/incremental") as acquired:
            check("S14 a dry run can inspect a profile without creating a lock",
                  acquired and not os.path.exists(lock_path))
        with lock_profile(tree, "target/debug/incremental", create=True) as acquired:
            check("S15 an apply run acquires a missing profile lock", acquired)
            remove(tree, "target/debug/incremental")
            with lock_profile(tree, "target/debug/incremental") as other:
                check("S16 the profile lock stays held during removal", not other)
        remove(tree, ".cache/scratch/run.log")
        check("S13 remove takes exactly what it was given",
              not os.path.exists(os.path.join(tree, "target/debug/incremental"))
              and not os.path.exists(os.path.join(tree, ".cache/scratch/run.log"))
              and os.path.exists(os.path.join(tree, "target/debug/deps/lib.rlib"))
              and os.path.exists(os.path.join(tree, ".cache/scratch/keep.sv")))

        make(".cache/scratch/linked/.git", "gitdir: synthetic marker")
        make(".cache/scratch/linked/linked.log")
        make(".cache/scratch/checkout/.git/HEAD")
        make(".cache/scratch/checkout/checkout.log")
        make(".cache/scratch/bare/HEAD")
        make(".cache/scratch/bare/objects/example")
        make(".cache/scratch/bare/refs/example")
        make(".cache/scratch/bare/bare.log")
        check("S18 log discovery prunes linked worktrees, checkouts and bare repositories",
              find_logs(tree) == ["target/tmp/t/run.log"])

        make("target/protected/incremental/child/.git")
        make("target/linked/.git")
        make("target/linked/incremental/keep.bin")
        check("S19 incremental discovery rejects nested repositories and repository ancestors",
              not find_incremental(tree))

        fixture = f"{SANDBOX}/fix-p7"
        make(f"{fixture}/checkout/.git")
        device = os.stat(tree).st_dev
        check("S20 recursive deletion rejects a tree containing a repository",
              not owned_scratch_tree(tree, fixture, device))
        os.symlink(os.path.join(tree, "target/tmp"), os.path.join(tree, ".cache/scratch/redirect"))
        check("S21 symlink ancestors stay outside all cleanup classes",
              not owned_scratch_path(tree, ".cache/scratch/redirect/t", device))

        p = f"{SANDBOX}/fixture-p1"
        log = f"{p}/kept.log"

        def result(cited, protected):
            return partition([log], [(p, 1)], cited, lambda _, __: protected)

        check("S22 a cited log protects its parent tree",
              result({"kept.log"}, False) == ([], [log], [], [p]))
        check("S23 a protected fixture retains its uncited log",
              result(set(), True) == ([], [log], [], [p]))
        check("S24 recursively removed logs are counted once",
              result(set(), False) == ([], [], [p], []))

    # The fabricated name must not appear whole in this file either, or the row reads itself.
    fabricated = "no-such-basename" + "-in-this-tree.log"
    self_ref = cited_basenames({"MEMORY.md", fabricated})
    check("S17 the citation search finds a real citation and not a fabricated one",
          self_ref == {"MEMORY.md"})

    print(f"artifact-cleanup self-test: {checks - failures} of {checks} rows passed")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("--apply", action="store_true", help="delete the candidates")
    parser.add_argument("--record", action="store_true",
                        help=f"with --apply, overwrite {RECORD} with today's date and the summary")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.record and not args.apply:
        parser.error("--record needs --apply: a dry run removed nothing to record")
    return run(args.apply, args.record)


if __name__ == "__main__":
    sys.exit(main())
