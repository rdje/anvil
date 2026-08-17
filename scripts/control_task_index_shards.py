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

MIXED RUNGS, DECLARED. Rows `E`–`G` are rung **R1** (`0047`): they rebind a constant or build a
key path in process, so there is no substitution to mis-apply. Rows `A`–`D` need a real file to
be edited, deleted or added, because *file existence* is the subject — so they mutate the
working tree and restore it from a `.cache/` backup under a `finally`, the shape
`control_book_link_targets.sh` uses, with row `T1` proving the tree byte-identical either side.

THE EXIT CODE IS DISCRIMINATED, never merely tested for nonzero: `1` is a breach, `0` is
silent, anything else is THE CHECK IS BROKEN. `TOOLBOX.md` §6 records what conflating those cost
another control — four PASSes it had not earned, on a bash syntax error.

Deterministic: no clock, no randomness, no network.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import gen_task_index as G  # noqa: E402  (the producer; reused, never forked)

BACKUP = os.path.join(ROOT, ".cache", "scratch", "task-index-shard-control")
PARITY = ["bash", "scripts/check_enumeration_parity.sh"]
GENCHECK = [sys.executable, "scripts/gen_task_index.py", "--check"]

rows: list[tuple[str, str, str, str]] = []


def verdict(rc: int) -> str:
    return {0: "silent", 1: "fires"}.get(rc, "broken")


def row(rid: str, want: str, rc: int, desc: str) -> None:
    rows.append((rid, want, verdict(rc), desc))


def run(cmd: list[str]) -> int:
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True).returncode


def porcelain() -> str:
    return subprocess.run(["git", "-C", ROOT, "status", "--porcelain"],
                          capture_output=True, text=True, check=True).stdout


def shard_paths() -> list[str]:
    d = os.path.join(ROOT, G.shard_dir())
    return sorted(f"{G.shard_dir()}/{n}" for n in os.listdir(d) if n.endswith(".md"))


def main() -> int:
    before = porcelain()
    shards = shard_paths()
    if len(shards) < 2:
        print("control_task_index_shards: BROKEN: the tree carries "
              f"{len(shards)} shard(s); this control needs at least 2 to mutate one and "
              "leave the set meaningful — the emission is broken, not this control",
              file=sys.stderr)
        return 2

    victim = shards[0]
    vpath = os.path.join(ROOT, victim)
    os.makedirs(BACKUP, exist_ok=True)
    saved = os.path.join(BACKUP, os.path.basename(victim))
    shutil.copy2(vpath, saved)
    extra = f"{G.shard_dir()}/zzz-control-stale.md"
    xpath = os.path.join(ROOT, extra)

    try:
        # S0 — THE LIVE TREE FIRST (`TOOLBOX.md` §7's saturated-instrument trap: a control on
        # a surface a check is already failing on proves nothing about the mutation).
        row("S0a", "silent", run(GENCHECK), "the live set reproduces (`--check` silent)")
        row("S0b", "silent", run(PARITY), "and the live set is in parity (both pairs silent)")

        # A — DIFFERS: one id inside a shard changed. Both mechanisms must fire: the bytes
        # moved AND the union no longer equals the collection's declared domain.
        text = open(vpath, encoding="utf-8").read()
        assert "- ID: `" in text, "the victim shard carries no id row"
        mutated = text.replace("- ID: `", "- ID: `X", 1)
        assert mutated != text, "the DIFFERS mutation did not land"
        open(vpath, "w", encoding="utf-8").write(mutated)
        row("A1", "fires", run(GENCHECK), "an EDITED shard ⇒ `--check` fires (DIFFERS)")
        row("A2", "fires", run(PARITY), "and the union no longer matches ⇒ parity fires")
        shutil.copy2(saved, vpath)
        row("A3", "silent", run(GENCHECK), "restored ⇒ silent again (the mutation was the cause)")

        # B — MISSING: the generator emits a shard the tree lacks.
        os.remove(vpath)
        row("B1", "fires", run(GENCHECK), "a DELETED shard ⇒ `--check` fires (MISSING)")
        row("B2", "fires", run(PARITY), "and its ids leave the union ⇒ parity fires")
        shutil.copy2(saved, vpath)

        # C — STALE: the tree carries a shard the generator no longer emits. This is the
        # direction a one-sided diff cannot see, and the ids it carries are foreign, so the
        # REVERSE parity direction is what catches it.
        with open(xpath, "w", encoding="utf-8") as fh:
            fh.write(f"# stale\n\n<!--enum:{G.ID_DOMAIN_SET}-->\n"
                     "- ID: `ZZZ-CONTROL-GHOST`\n"
                     f"<!--/enum:{G.ID_DOMAIN_SET}-->\n")
        subprocess.run(["git", "-C", ROOT, "add", "--intent-to-add", extra],
                       capture_output=True, check=False)
        row("C1", "fires", run(GENCHECK), "a STALE shard ⇒ `--check` fires (the reverse "
                                          "direction a one-sided diff is silent on)")
        row("C2", "fires", run(PARITY), "and it names an id the collection does not declare "
                                        "⇒ parity fires in reverse")
        subprocess.run(["git", "-C", ROOT, "rm", "-q", "--cached", "--force", extra],
                       capture_output=True, check=False)
        os.remove(xpath)

        # D — THE NEAR MISS THAT SEPARATES THE TWO MECHANISMS. An edit to a shard's PROSE
        # leaves every id in place, so the SETS are unchanged: `--check` fires on the bytes and
        # parity stays SILENT. That is `0059`'s honest limit made executable rather than
        # asserted, and it is why `0080` §(e) does not claim parity covers the bound.
        open(vpath, "w", encoding="utf-8").write(text.replace("One node of the id-domain",
                                                              "ONE node of the id-domain", 1))
        row("D1", "fires", run(GENCHECK), "a PROSE-only shard edit ⇒ `--check` fires (bytes)")
        row("D2", "silent", run(PARITY), "and parity stays SILENT — it decides the SETS, not "
                                         "the layout (`0059`'s honest limit, executable)")
        shutil.copy2(saved, vpath)
    finally:
        if os.path.exists(saved):
            shutil.copy2(saved, vpath)
        if os.path.exists(xpath):
            subprocess.run(["git", "-C", ROOT, "rm", "-q", "--cached", "--force", extra],
                           capture_output=True, check=False)
            os.remove(xpath)
        shutil.rmtree(BACKUP, ignore_errors=True)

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
    row("T1", "silent", 0 if before == after else 1,
        "the working tree is byte-identical either side of this control")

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
