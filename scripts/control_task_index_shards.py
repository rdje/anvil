#!/usr/bin/env python3
"""Can the task-index shard set's gates FIRE — and do they stay SILENT on the near misses?

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-2.6b2`. Decision
[`0080`](../docs/decisions/0080-a-monotone-front-door-sheds-its-lookup-set-first.md) made
`docs/TASK_TREE_INDEX.md` a root plus a trie of bounded shards, so the subject of two
mechanisms went from ONE file to a SET — and a check that still compared one file would leave
every shard ungated while printing the same reassuring line. This control is what makes that
claim re-checkable.

THREE DIRECTIONS, AND THE THIRD IS THE ONE A ONE-SIDED DIFF CANNOT SEE. `DIFFERS` (a shard
whose bytes changed) and `MISSING` (a shard the generator emits that the tree lacks) are the
two anyone would write. `STALE` — the tree carrying a shard the generator no longer emits — is
the one that needs the reverse comparison, and it is not hypothetical: the split is a pure
recomputation, so registering one node id can divide a node, MOVE a file, and leave the old
path behind. `-2.5b2` paid for that lesson on the sibling surface.

THE TWO MECHANISMS COVER DIFFERENT THINGS, AND ROW `D` IS WHERE THAT BECOMES EXECUTABLE RATHER
THAN A SENTENCE. `ENUMERATION-PARITY` decides the two SETS; `gen_task_index.py --check` decides
the BYTES. An edit to a shard's prose that leaves every id in place therefore fires the second
and not the first — which is `0059`'s honest limit, and the reason `0080` §(e) leaves the
unconditional byte assertion with the containment checker `-2.7`/`-2.8` owe rather than
claiming `ENUMERATION-PARITY` covers it.

Rows S0 and A–D use the production generator and parity check on private index views.
The control modifies only those views. Rows E–G exercise the generator in process,
using constructed bounds or key paths.

THE EXIT CODE IS DISCRIMINATED, never merely tested for nonzero: `1` is a breach, `0` is
silent, anything else is THE CHECK IS BROKEN. `TOOLBOX.md` §6 records what conflating those cost
another control — four PASSes it had not earned, on a bash syntax error.

Deterministic: no clock, no randomness, no network.
"""

from __future__ import annotations

import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import gen_task_index as G  # noqa: E402  (the producer; reused, never forked)

from parity_control_fixture import prepare_parity_fixture  # noqa: E402

SCRATCH = Path(ROOT) / ".cache/scratch"
PARITY = ["bash", "scripts/check_enumeration_parity.sh"]
GENCHECK = [sys.executable, "scripts/gen_task_index.py", "--check"]

rows: list[tuple[str, str, str, str]] = []


def verdict(rc: int) -> str:
    return {0: "silent", 1: "fires"}.get(rc, "broken")


def row(rid: str, want: str, rc: int, desc: str) -> None:
    rows.append((rid, want, verdict(rc), desc))


def porcelain() -> str:
    return subprocess.check_output(
        ["git", "status", "--porcelain"], cwd=ROOT, text=True,
        env={**os.environ, "GIT_OPTIONAL_LOCKS": "0"},
    )


def check_shards(fixture: Path, env: dict[str, str]) -> None:
    def check(rid: str, want: str, cmd: list[str], desc: str, *needles: str) -> bool:
        result = subprocess.run(cmd, cwd=fixture, env=env, capture_output=True, text=True)
        got = verdict(result.returncode)
        transcript = result.stdout + result.stderr
        missing = [needle for needle in needles if needle not in transcript]
        if got == want and missing:
            got = f"{got} (diagnostic lacks {missing!r})"
        elif got != want and transcript:
            desc += f" [last output: {transcript.splitlines()[-1]}]"
        rows.append((rid, want, got, desc))
        return got == want

    shards = sorted((fixture / G.shard_dir()).glob("*.md"))
    if len(shards) < 2:
        raise RuntimeError(f"need at least two generated shards, found {len(shards)}")

    for victim in shards:
        text = victim.read_text(encoding="utf-8")
        declared = re.search(r"^- ID: `([A-Z][A-Za-z0-9.-]*)`$", text, re.MULTILINE)
        if declared:
            break
    else:
        raise RuntimeError("no shard carries a declared node ID")
    relative = victim.relative_to(fixture).as_posix()
    name = declared.group(1)
    changed = "ZZZ-CONTROL-EDITED"
    extra = f"{G.shard_dir()}/zzz-control-stale.md"
    stale = fixture / extra
    if stale.exists():
        raise RuntimeError(f"fixture path already occupied: {extra}")

    generated = check("S0a", "silent", GENCHECK, "the fresh fixture reproduces")
    parity = check("S0b", "silent", PARITY, "the fresh fixture is in parity")
    if not (generated and parity):
        raise RuntimeError("the baseline must pass before testing the mutations")

    # A — Change one ID. The generator and the two directions of parity must speak.
    edited = text[:declared.start(1)] + changed + text[declared.end(1):]
    victim.write_text(edited, encoding="utf-8")
    check("A1", "fires", GENCHECK, "an edited shard differs", f"DIFFERS: {relative}")
    check("A2", "fires", PARITY, "parity reports the old and new IDs",
          f"MISSING from docs/TASK_TREE_INDEX.md (fenced: task-node-ids): {name}",
          f"NOT in docs/tasks/ (declared `- ID:` nodes): {changed}")
    victim.write_text(text, encoding="utf-8")
    check("A3", "silent", GENCHECK, "restoring the edited shard clears the diagnostic")

    # B — Remove a shard the generator still emits.
    victim.unlink()
    check("B1", "fires", GENCHECK, "a deleted shard is missing",
          f"MISSING (emitted, absent locally): {relative}")
    check("B2", "fires", PARITY, "parity reports the missing IDs", "MISSING from", name)
    victim.write_text(text, encoding="utf-8")

    # C — Add a shard the generator would not emit. The parity checker reads it from disk.
    stale.write_text(f"# Stale fixture\n\n<!--enum:{G.ID_DOMAIN_SET}-->\n"
                     "- ID: `ZZZ-CONTROL-GHOST`\n"
                     f"<!--/enum:{G.ID_DOMAIN_SET}-->\n", encoding="utf-8")
    check("C1", "fires", GENCHECK, "an unexpected shard is stale",
          f"STALE (local, no longer emitted): {extra}")
    check("C2", "fires", PARITY, "reverse parity reports the foreign ID",
          "NOT in docs/tasks/ (declared `- ID:` nodes): ZZZ-CONTROL-GHOST")
    stale.unlink()

    # D — Add prose outside the ID fence. The bytes move and the set holds.
    victim.write_text(text + "\nPrivate prose edit.\n", encoding="utf-8")
    check("D1", "fires", GENCHECK, "a prose-only edit changes the bytes", f"DIFFERS: {relative}")
    check("D2", "silent", PARITY, "the ID set is unchanged")
    victim.write_text(text, encoding="utf-8")
    check("T1", "silent", GENCHECK, "the fixture reproduces after restoring all cases")


def main() -> int:
    before = porcelain()
    SCRATCH.mkdir(parents=True, exist_ok=True)
    try:
        with TemporaryDirectory(dir=SCRATCH, prefix="task-index-shards-control.") as tmp:
            fixture = Path(tmp)
            check_shards(fixture, prepare_parity_fixture(Path(ROOT), fixture))
    except (OSError, RuntimeError) as exc:
        for rid, want, got, desc in rows:
            print(f"  {rid:<4} observed {got} (expected {want}): {desc}")
        print(f"control_task_index_shards: BROKEN: {exc}", file=sys.stderr)
        return 2

    # E — THE GENERATOR'S HARD BOUND FLOOR, swept in process (rung R1). At a bound below what
    # any single node can reach, the generator must REFUSE rather than emit an over-bound file;
    # at the real bound it must succeed. A floor that only ever passes is indistinguishable
    # from no floor.
    real_bound = G.SHARD_BOUND
    rows_data = G.collect()
    try:
        G.SHARD_BOUND = 512
        try:
            G.render(rows_data)
            row("E1", "fires", 0, "a bound nothing can satisfy ⇒ the generator FLOORED")
        except G.Floor:
            row("E1", "fires", 1, "a bound nothing can satisfy ⇒ the generator FLOORS rather "
                                  "than emitting over it")
        G.SHARD_BOUND = real_bound
        try:
            G.render(rows_data)
            row("E2", "silent", 0, "and the real bound emits cleanly — the floor is live, "
                                   "not inert")
        except G.Floor as exc:
            row("E2", "silent", 1, f"the real bound floored: {exc}")
    finally:
        G.SHARD_BOUND = real_bound

    # F — THE FILENAME-COLLISION FLOOR. The shard name slugifies and TRUNCATES, so two key
    # paths can collide; the generator must refuse rather than overwrite one shard with
    # another. Held on constructed key paths, so no emission is needed.
    a = G.shard_name(("x" * 40 + "aaa",))
    b = G.shard_name(("x" * 40 + "bbb",))
    row("F1", "fires", 1 if a == b else 0,
        "two long key paths truncate to ONE filename — the collision the floor exists for "
        "is REACHABLE, not theoretical")
    row("F2", "silent", 0 if G.shard_name(("live",)) != G.shard_name(("local",)) else 1,
        "and two ordinary keys do not collide (the floor will not cry wolf)")

    # G — THE KEY IS TOTAL, and the terminal full id is what makes it so. Held here as well as
    # in the probe because the GENERATOR is the authority for what it emits: a rollover names a
    # successor `<TREE>-2` while its predecessor declares a node `<TREE>.2`, and those two
    # tokenize alike.
    roll = ("ALPHA-ONE-2", "ALPHA-ONE.2")
    row("G1", "fires", 1 if G.keys_of(roll[0])[:-1] == G.keys_of(roll[1])[:-1] else 0,
        "a `-2` successor and a `.2` node share every key BUT the last — the rollover "
        "collision is structural")
    row("G2", "silent", 0 if G.keys_of(roll[0]) != G.keys_of(roll[1]) else 1,
        "and the terminal full id separates them (the key is TOTAL)")

    after = porcelain()
    row("T2", "silent", 0 if before == after else 1,
        "the live worktree status is unchanged")

    failed = 0
    for rid, want, got, desc in rows:
        ok = want == got
        if ok:
            print(f"  {rid:<4} PASS  {got:<7} {desc}")
        else:
            print(f"  {rid:<4} FAIL  want {want:<7} got {got:<7} {desc}")
        failed += 0 if ok else 1
    print(f"control_task_index_shards: {len(rows) - failed} passed, {failed} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
