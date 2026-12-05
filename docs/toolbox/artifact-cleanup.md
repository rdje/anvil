# `scripts/artifact_cleanup.py`

Catalogued under **9. Where an instrument's by-products go** of
[`TOOLBOX.md`](../../TOOLBOX.md) Part 1, which carries this instrument's one-line summary
and its invocation.

## What it pinpoints

**the scratch that is due to go, and why each path is safe to delete.** The owner asks for a
roughly daily cleanup of logs, `.bin` files and other stray artifacts, "only when deletion is
100% safe", and `docs/ARTIFACT_CLEANUP.md` records when it last ran. Three classes can leave:

| class | what it is | why deleting it loses nothing |
| --- | --- | --- |
| `log` | an ignored `*.log` under `.cache/` or `target/tmp/` | its basename is uncited and the log lies outside protected fixtures |
| `incremental` | a whole `target/<profile>/incremental` tree, which holds the `.bin` files | Cargo regenerates it and cleanup holds the profile's build lock through deletion |
| `dead-process` | a `.cache/anvil-sandbox/*-p<pid>` fixture directory | its process is gone and the tree contains no protected files |

**Basename matching over-counts citations, on purpose.** A generic name like `run.log` keeps
every log of that name, including ones nothing really cites. The opposite error would delete
evidence, so this is the direction to be wrong in.

Cleanup acquires `target/<profile>/.cargo-lock` for the whole incremental deletion.
A profile already locked by Cargo stays in place. A dry run checks a missing lock
without creating it.

**A recycled pid keeps a dead directory.** A pid can belong to an unrelated process by the time
this runs, so the first run kept one such directory. That errs on the safe side and clears on a
later run. Nothing here tries to tell the two cases apart.

The run refuses tracked paths under `.cache/` or `target/`. A nested checkout,
linked worktree or bare repository excludes its subtree. Recursively removed
directories must contain only local regular files and directories. The log scan
also keeps `.cache/local-references`, `.cache/mdbook` and `.cache/negative-control`.
An uncited log inside a protected process fixture stays with the fixture.
Eligible recursive removals count their contents once.

**`.cache/scratch/` is not swept beyond its logs.** `untracked_producer_census.py` finds published
claims citing scripts in there, and it says plainly that it is no cleanup instruction.

**NOT a gate.** It reads the clock for the record's date and it deletes ignored files, so it fails
`DOCTRINE_ENFORCEMENT.md` §4(3) and §4(4) by design. The exit code is instrument health: `0` ran,
`2` refused or a floor tripped.

## Output

A table of paths, files and bytes per class, then what was kept and why. `--apply` deletes,
re-checks that no removed path survived, and prints a one-line summary. `--record` overwrites
`docs/ARTIFACT_CLEANUP.md` with today's date and that line.

The `--self-test` exercises 24 controls in a throwaway tree under `.cache/scratch/`.
They cover the citation search, nested repositories, symlinks, fixture protection,
counting and Cargo lock lifetime.

## Running it

```bash
python3 scripts/artifact_cleanup.py                   # what would go, deleting nothing
python3 scripts/artifact_cleanup.py --apply --record  # delete, then overwrite the record
```
