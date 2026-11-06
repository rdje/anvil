#!/usr/bin/env python3
"""Clean up generated artifacts, deleting only what is PROVED safe to delete.

`ARTIFACT-CLEANUP.1`. The owner's session-start directive asks for a roughly daily cleanup of
logs, `.bin` files and other stray artifacts, "only when deletion is 100% safe". Safety here is
a property each deleted path has to EARN, because `CI-GATE-HEALTH.14` recorded what the
alternative costs: "looks disposable" was how a summary line nearly carried a deletion past a
citation that was really there.

THREE CLASSES, each with its own reason a deletion cannot lose anything:

  log           an ignored `*.log` under `.cache/` or `target/tmp/` whose BASENAME no tracked
                file mentions. Basename matching over-counts citations, and that is the safe
                direction: a generic name keeps a log nothing really cites, never the reverse.
  incremental   a `target/<profile>/incremental` tree. It holds the `.bin` files the directive
                names, and cargo regenerates all of it. It goes whole, because removing single
                files from a session directory leaves a state cargo did not write. Skipped while
                cargo holds that profile's build lock. The lock is what is asked, and not "is any
                cargo running", because this host runs other projects: the first draft read a
                `cargo test` in another repository as busy.
  dead-process  a `.cache/anvil-sandbox/*-p<pid>` directory whose process is gone. These are
                the per-process test fixtures `crate::paths::process_scratch` mints; the next
                run mints its own. Skipped when the pid is alive.

WHAT IT REFUSES TO TOUCH, whatever the class says: anything git tracks (the run refuses outright
if `.cache/` or `target/` holds a tracked path), anything that is a symlink, and the three stores
that are not scratch — `.cache/local-references` (the LRM cache), `.cache/mdbook` (the on-volume
toolchain `scripts/book_gate.sh` looks for) and `.cache/negative-control` (restore backups).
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
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RECORD = "docs/ARTIFACT_CLEANUP.md"
SANDBOX = ".cache/anvil-sandbox"
EXEMPT_STORES = (".cache/local-references", ".cache/mdbook", ".cache/negative-control")
PROCESS_DIR = re.compile(r"-p(\d+)$")


def git(*args: str) -> str:
    return subprocess.run(
        ["git", *args], cwd=ROOT, check=True, capture_output=True, text=True, errors="replace"
    ).stdout


def is_exempt(rel: str) -> bool:
    return any(rel == s or rel.startswith(s + "/") for s in EXEMPT_STORES)


def find_logs(root: str) -> list[str]:
    """Every `*.log` under the two scratch roots, as root-relative paths. Symlinks are skipped."""
    found: list[str] = []
    for base in (".cache", "target/tmp"):
        for dirpath, dirnames, filenames in os.walk(os.path.join(root, base)):
            rel_dir = os.path.relpath(dirpath, root)
            dirnames[:] = [d for d in dirnames if not is_exempt(os.path.join(rel_dir, d))]
            for name in filenames:
                full = os.path.join(dirpath, name)
                if name.endswith(".log") and not os.path.islink(full):
                    found.append(os.path.relpath(full, root))
    return sorted(found)


def find_incremental(root: str) -> list[str]:
    target = os.path.join(root, "target")
    if not os.path.isdir(target):
        return []
    paths = (os.path.join("target", p, "incremental") for p in sorted(os.listdir(target)))
    return [p for p in paths if os.path.isdir(os.path.join(root, p))
            and not os.path.islink(os.path.join(root, p))]


def profile_unlocked(root: str, incremental: str) -> bool:
    """Whether cargo's build lock for this profile is free. The probe releases it on close."""
    lock = os.path.join(root, os.path.dirname(incremental), ".cargo-lock")
    try:
        fd = os.open(lock, os.O_RDWR)
    except FileNotFoundError:
        return True
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        return False
    finally:
        os.close(fd)
    return True


def find_process_dirs(root: str) -> list[tuple[str, int]]:
    sandbox = os.path.join(root, SANDBOX)
    if not os.path.isdir(sandbox):
        return []
    found = []
    for name in sorted(os.listdir(sandbox)):
        match = PROCESS_DIR.search(name)
        full = os.path.join(sandbox, name)
        if match and os.path.isdir(full) and not os.path.islink(full):
            found.append((os.path.join(SANDBOX, name), int(match.group(1))))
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
        "w", dir=os.path.join(ROOT, ".cache"), suffix=".patterns", delete=False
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


def partition(logs, process_dirs, cited, alive):
    """Pure decision: which candidates go, and why each kept one stays."""
    remove_logs = [p for p in logs if os.path.basename(p) not in cited]
    kept_logs = [p for p in logs if os.path.basename(p) in cited]
    remove_dirs = [p for p, pid in process_dirs if not alive(pid)]
    kept_dirs = [p for p, pid in process_dirs if alive(pid)]
    return remove_logs, kept_logs, remove_dirs, kept_dirs


def size_of(root: str, rel: str) -> tuple[int, int]:
    """(files, bytes) under one path, without following symlinks."""
    full = os.path.join(root, rel)
    if os.path.isfile(full):
        return 1, os.lstat(full).st_size
    files = size = 0
    for dirpath, _, filenames in os.walk(full):
        for name in filenames:
            files += 1
            size += os.lstat(os.path.join(dirpath, name)).st_size
    return files, size


def remove(root: str, rel: str) -> None:
    full = os.path.join(root, rel)
    if os.path.isdir(full):
        shutil.rmtree(full)
    else:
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
    tracked_files = len(git("ls-files").splitlines())
    if tracked_files == 0:  # A citation search over nothing would clear every log.
        print("artifact-cleanup: FLOOR: no tracked files to search for citations", file=sys.stderr)
        return 2

    logs = find_logs(ROOT)
    cited = cited_basenames({os.path.basename(p) for p in logs})
    remove_logs, kept_logs, remove_dirs, kept_dirs = partition(
        logs, find_process_dirs(ROOT), cited, pid_alive)

    incremental, locked = [], []
    for tree in find_incremental(ROOT):
        (incremental if profile_unlocked(ROOT, tree) else locked).append(tree)

    classes = [("log", remove_logs), ("incremental", incremental), ("dead-process", remove_dirs)]
    rows = [(name, len(paths), *map(sum, zip(*(size_of(ROOT, p) for p in paths))))
            if paths else (name, 0, 0, 0) for name, paths in classes]

    print(f"artifact-cleanup: citations searched in {tracked_files} tracked files; "
          f"{len(logs)} logs found, {len(cited)} distinct basenames cited")
    print(f"{'class':<14}{'paths':>8}{'files':>9}{'size':>14}")
    for name, count, files, size in rows:
        print(f"{name:<14}{count:>8}{files:>9}{mib(size):>14}")
    print(f"kept: {len(kept_logs)} cited logs, {len(kept_dirs)} live-process dirs"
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
               f"in all; kept {len(kept_logs)} cited logs")
    print(f"applied: {summary}")
    if record:
        with open(os.path.join(ROOT, RECORD), "w", encoding="utf-8") as fh:
            fh.write(f"# Artifact cleanup — latest run\n\n"
                     f"- date: `{datetime.date.today().isoformat()}`\n"
                     f"- summary: {summary}\n")
        print(f"recorded: {RECORD}")
    return 0


def self_test() -> int:
    """Rung R1: constructed inputs and a throwaway tree under `.cache/`, no real candidates."""
    failures = 0

    def check(label: str, ok: bool) -> None:
        nonlocal failures
        print(f"{'PASS' if ok else 'FAIL'}  {label}")
        failures += 0 if ok else 1

    logs = [".cache/a/keep.log", ".cache/b/drop.log", "target/tmp/x/keep.log"]
    dirs = [(f"{SANDBOX}/fix-p1", 1), (f"{SANDBOX}/fix-p2", 2)]
    gone, kept, gone_dirs, kept_dirs = partition(logs, dirs, {"keep.log"}, lambda pid: pid == 1)
    check("S1 an uncited log is removed", gone == [".cache/b/drop.log"])
    check("S2 a cited basename keeps every log of that name", len(kept) == 2)
    check("S3 a dead pid's dir is removed", gone_dirs == [f"{SANDBOX}/fix-p2"])
    check("S4 a live pid's dir is kept", kept_dirs == [f"{SANDBOX}/fix-p1"])

    gone, kept, _, _ = partition(logs, [], set(), lambda pid: True)
    check("S5 with no citation everything is a candidate (denominator held)",
          len(gone) == 3 and not kept)
    check("S6 this process counts as alive", pid_alive(os.getpid()))

    os.makedirs(os.path.join(ROOT, ".cache"), exist_ok=True)
    with tempfile.TemporaryDirectory(dir=os.path.join(ROOT, ".cache")) as tree:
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
        check("S14 a profile with no lock file counts as unlocked",
              profile_unlocked(tree, "target/debug/incremental"))
        with open(lock_path, "w", encoding="utf-8") as held:
            check("S15 an unheld lock file counts as unlocked",
                  profile_unlocked(tree, "target/debug/incremental"))
            fcntl.flock(held, fcntl.LOCK_EX)
            check("S16 a held lock counts as locked",
                  not profile_unlocked(tree, "target/debug/incremental"))

        remove(tree, "target/debug/incremental")
        remove(tree, ".cache/scratch/run.log")
        check("S13 remove takes exactly what it was given",
              not os.path.exists(os.path.join(tree, "target/debug/incremental"))
              and not os.path.exists(os.path.join(tree, ".cache/scratch/run.log"))
              and os.path.exists(os.path.join(tree, "target/debug/deps/lib.rlib"))
              and os.path.exists(os.path.join(tree, ".cache/scratch/keep.sv")))

    # The fabricated name must not appear whole in this file either, or the row reads itself.
    fabricated = "no-such-basename" + "-in-this-tree.log"
    self_ref = cited_basenames({"MEMORY.md", fabricated})
    check("S17 the citation search finds a real citation and not a fabricated one",
          self_ref == {"MEMORY.md"})

    print(f"artifact-cleanup self-test: {17 - failures} of 17 rows passed")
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
