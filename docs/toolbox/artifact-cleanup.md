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
| `log` | an ignored `*.log` under `.cache/` or `target/tmp/` | no tracked file mentions its basename |
| `incremental` | a whole `target/<profile>/incremental` tree, which holds the `.bin` files | cargo regenerates it, and cargo's build lock for that profile is free |
| `dead-process` | a `.cache/anvil-sandbox/*-p<pid>` fixture directory | its process is gone, and the next run mints its own |

**Basename matching over-counts citations, on purpose.** A generic name like `run.log` keeps
every log of that name, including ones nothing really cites. The opposite error would delete
evidence, so this is the direction to be wrong in.

**It asks cargo's lock, not "is cargo running".** This host runs other projects. The first draft
used `pgrep -x cargo`, read a `cargo test` in another repository as busy, and skipped the
incremental class for no reason. `target/<profile>/.cargo-lock` is the fact that matters.

**A recycled pid keeps a dead directory.** A pid can belong to an unrelated process by the time
this runs, so the first run kept one such directory. That errs on the safe side and clears on a
later run. Nothing here tries to tell the two cases apart.

**What it refuses, whatever the class says:** anything git tracks (the run stops if `.cache/` or
`target/` holds a tracked path), any symlink, and three stores that are not scratch:
`.cache/local-references`, `.cache/mdbook` and `.cache/negative-control`.

**`.cache/scratch/` is not swept beyond its logs.** `untracked_producer_census.py` finds published
claims citing scripts in there, and it says plainly that it is no cleanup instruction.

**NOT a gate.** It reads the clock for the record's date and it deletes ignored files, so it fails
`DOCTRINE_ENFORCEMENT.md` §4(3) and §4(4) by design. The exit code is instrument health: `0` ran,
`2` refused or a floor tripped.

## Output

A table of paths, files and bytes per class, then what was kept and why. `--apply` deletes,
re-checks that no removed path survived, and prints a one-line summary. `--record` overwrites
`docs/ARTIFACT_CLEANUP.md` with today's date and that line.

**17 rung-R1 `--self-test` rows**, on constructed inputs and a throwaway tree. Three are the ones
to read: `S2` a cited basename keeps every log of that name, `S8` the exempt stores contribute
nothing, and `S16` a held lock reads as locked while `S15` an unheld one does not.

## Running it

```bash
python3 scripts/artifact_cleanup.py                   # what would go, deleting nothing
python3 scripts/artifact_cleanup.py --apply --record  # delete, then overwrite the record
```
