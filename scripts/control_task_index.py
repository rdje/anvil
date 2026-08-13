#!/usr/bin/env python3
"""Negative control for the `.16b1` front-door artefact and the clause that gates it.

Three instruments land together, so three things have to be shown rather than asserted
(`DOCTRINE_ENFORCEMENT.md` §6.1 — a box is EARNED, not ticked):

  1. `scripts/gen_task_index.py` — its floors FIRE, its member set really comes from the
     registry's declared selector, and `--check` distinguishes a fresh index from a stale
     one instead of always agreeing;
  2. `live_doc_inventory.front_door_completeness()` — the doctrine's front-door clause,
     which must fire on each of the ways a completeness contract can be false and stay
     silent on the four real declarations;
  3. the two `ENUMERATION-PARITY` pairs — the only leg that runs on every commit, so the
     one whose ability to fire matters most.

MOST ROWS ARE RUNG R1 (decision [`0047`](../docs/decisions/0047-negative-control-carrier-is-the-mutation.md)):
the carrier is an in-process rebinding or a fabricated argument, so `negative_control.sh`'s
`exit 9` — *the substitution never matched, and a check that never ran reads exactly like a
check that correctly did not fire* — cannot occur.

THE PARITY ROWS ARE RUNG R2 AND SAY SO, because that gate is a shell script reading a fixed
tracked path: there is no parameter to sweep and nothing to rebind. So they edit the real
file, and they carry the three obligations that class of control needs — **assert the
mutation landed** (a `perl`-style silent no-match reads exactly like a check that did not
fire — `ENUMERATION-PARITY.7`), **restore in a `finally`**, and **prove the restore** by
SHA-256 against the bytes read before the first edit.

IT DISCRIMINATES THE EXIT CODE: `1` = fired, `0` = silent, anything else = the instrument
is broken. A crash read as a verdict is what cost `control_markdown_tables.sh` four
unearned PASSes (`TOOLBOX.md` §6).

IT ASSERTS THE UNMUTATED TREE SILENT FIRST (`TOOLBOX.md` §7's saturated-instrument trap):
an instrument already red would make every row below "fire" for a reason unrelated to its
carrier, so row A runs before any carrier is applied and the run aborts if it is red.

Deterministic: no clock, no randomness, no network. Scratch under `.cache/scratch/`
(decision [`0031`](../docs/decisions/0031-ssd-volume-exclusivity.md) §1).
"""

from __future__ import annotations

import contextlib
import copy
import hashlib
import io
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import gen_task_index as gen  # noqa: E402
import live_doc_inventory as inv  # noqa: E402

SCRATCH = os.path.join(ROOT, ".cache/scratch/task-index-control")
ROWS: list[str] = []
FAILED: list[str] = []


def verdict(rc: int) -> str:
    return {0: "silent", 1: "fires"}.get(rc, f"broken (exit {rc})")


def run_gen(argv: list[str]) -> tuple[int, str, str]:
    """Run the generator in-process, capturing both streams and its real exit code."""
    out, err = io.StringIO(), io.StringIO()
    saved = sys.argv
    sys.argv = ["gen_task_index.py", *argv]
    try:
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            try:
                rc = gen.main()
            except SystemExit as exc:  # a FLOOR
                rc = 1 if exc.code not in (0, None) else 0
                if isinstance(exc.code, str):
                    err.write(exc.code)
    finally:
        sys.argv = saved
    return rc, out.getvalue(), err.getvalue()


def row(rid: str, want: str, desc: str, rc: int, err: str = "", needle: str = "") -> None:
    got = verdict(rc)
    ok = got == want
    if ok and needle and needle not in err:
        ok, got = False, f"{got} (message lacks {needle!r})"
    ROWS.append(rid)
    if not ok:
        FAILED.append(rid)
    print(f"  [{'PASS' if ok else 'FAIL'}] {rid:<3} expect {want:<6} observe {got:<28} {desc}")


def assert_eq(rid: str, want, got, desc: str) -> None:
    ok = want == got
    ROWS.append(rid)
    if not ok:
        FAILED.append(rid)
    print(f"  [{'PASS' if ok else 'FAIL'}] {rid:<3} expect {want!r:<24} observe {got!r:<24} {desc}")


# ------------------------------------------------------------------ front-door fixtures


def registry_record(path: str) -> dict:
    with open(os.path.join(ROOT, inv.REGISTRY), encoding="utf-8") as fh:
        reg = json.load(fh)
    return next(r for r in reg["surfaces"] if r["path"] == path)


def completeness(path: str, mutate=None, parts=None) -> int:
    """Run the clause over one real record, optionally with a mutated declaration."""
    rec = copy.deepcopy(registry_record(path))
    lim = rec["limits"]
    if mutate:
        mutate(lim)
    if parts is None:
        parts = inv._parts(lim["part_selector"])
    err = io.StringIO()
    with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
        rc = inv.front_door_completeness(path, lim, lim["front_door"], parts, inv.tracked())
    completeness.message = err.getvalue()
    return rc


# ---------------------------------------------------------------------- R2 mutation


def sh(*args: str) -> tuple[int, str]:
    p = subprocess.run(args, cwd=ROOT, capture_output=True, text=True)
    return p.returncode, p.stdout + p.stderr


def main() -> int:
    print(__doc__.split("\n")[0])
    print()
    os.makedirs(SCRATCH, exist_ok=True)
    index_path = os.path.join(ROOT, gen.INDEX)

    # --- A. the saturated-instrument guard, BEFORE any carrier ---------------------
    rc, _, err = run_gen(["--check"])
    if rc != 0:
        print(f"  [ABORT] the generator is already nonzero (exit {rc}) on an unmutated "
              "tree — every row below would 'fire' for a reason unrelated to its carrier "
              "(TOOLBOX.md §7).", file=sys.stderr)
        print(err, file=sys.stderr)
        return 2
    row("A", "silent", "--check on the committed index", rc)

    # --- B. determinism -------------------------------------------------------------
    first, _ = gen.build()
    second, _ = gen.build()
    assert_eq("B", (True, 42), (first == second, len(hashlib.sha256(
        first.encode()).hexdigest()[:42])),
        "two renders are byte-identical")

    # --- C, D. the floors, neutered in-process (rung R1) ----------------------------
    saved_members = gen.members
    gen.members = lambda: []
    rc, _, err = run_gen(["--check"])
    gen.members = saved_members
    row("C", "fires", "the part selector matches nothing → the member floor", rc, err,
        "FLOOR")

    saved_nodes = gen.node_ids
    gen.node_ids = lambda path: []
    rc, _, err = run_gen(["--check"])
    gen.node_ids = saved_nodes
    row("D", "fires", "the id extractor matches nothing → the id floor", rc, err, "FLOOR")

    # --- E. the member set comes from the REGISTRY, not from a glob typed here ------
    base = len(gen.collect())
    saved_selector = gen.part_selector
    victim = gen.members()[0]
    gen.part_selector = lambda: {**saved_selector(),
                                 "exclude": [*saved_selector().get("exclude", []), victim]}
    narrowed = gen.collect()
    gen.part_selector = saved_selector
    assert_eq("E", (base - 1, False),
              (len(narrowed), any(m["locator"].endswith(os.path.basename(victim))
                                  for m in narrowed)),
              "one more registry exclusion removes exactly one member and its row")

    # --- F, G. the id domain is complete, and the union is a no-op TODAY ------------
    _, rows_now = gen.build()
    rendered = {i for r in rows_now for i in r["ids"]}
    saved_index_const = inv.TASK_INDEX
    from_files: set[str] = set()
    for p in gen.members():
        with open(os.path.join(ROOT, p), encoding="utf-8") as fh:
            from_files |= set(inv.LEAF_ID_RE.findall(fh.read()))
    assert_eq("F", (True, 0), (rendered == from_files, len(from_files - rendered)),
              "the rendered id domain is exactly what the member files declare")
    union, _ = inv.task_leaf_ids()
    assert_eq("G", (True, True), (from_files <= union, union == from_files),
              "task_leaf_ids() is the union of files and index — and today it adds nothing")

    # --- H. task_leaf_ids() FLOORS on an index that carries no id -------------------
    inv.TASK_INDEX = "docs/TASK_TREE.md"  # tracked, real, and declares no `- ID:` node
    try:
        inv.task_leaf_ids()
        h_rc, h_msg = 0, ""
    except SystemExit as exc:
        h_rc, h_msg = 1, str(exc.code)
    inv.TASK_INDEX = saved_index_const
    row("H", "fires", "an index declaring no node id → task_leaf_ids()'s domain floor",
        h_rc, h_msg, "FLOOR")

    # --- I, J. --check discriminates fresh from stale, and missing from present -----
    # The fixture is rendered WITH the rebinding already in effect, because `INDEX` is
    # also the base a locator is made relative to — so a byte-copy of the committed file
    # at another path is legitimately not what the generator would emit there. Found by
    # this row failing: the first draft copied the committed bytes and read `--check`'s
    # correct exit 1 as a defect in the mode.
    saved_gen_index = gen.INDEX
    fixture = os.path.join(SCRATCH, "index-fixture.md")
    gen.INDEX = os.path.relpath(fixture, ROOT)
    text, _ = gen.build()
    with open(fixture, "w", encoding="utf-8") as fh:
        fh.write(text)
    rc_fresh, _, _ = run_gen(["--check"])
    with open(fixture, "w", encoding="utf-8") as fh:
        fh.write(text.replace("| `active` |", "| `done` |", 1))
    rc_stale, _, err = run_gen(["--check"])
    gen.INDEX = "docs/no-such-index.md"
    rc_missing, _, err_missing = run_gen(["--check"])
    gen.INDEX = saved_gen_index
    assert_eq("I", (0, 1), (rc_fresh, rc_stale),
              "--check is silent on a byte-identical copy and fires on one flipped status")
    row("J", "fires", "--check on an absent index names the absence", rc_missing,
        err_missing, "does not exist")

    # --- K. the front-door clause: silent on the four real declarations -------------
    real = {p: completeness(p) for p in
            ("docs/tasks/", "docs/decisions/", "docs/knowledge/", "docs/evidence/")}
    assert_eq("K", {p: 0 for p in real}, real,
              "the clause is silent on all four declared collection front doors")

    # --- K1–K7. …and fires on every way a completeness contract can be false --------
    def drop(lim):
        lim["front_door"].pop("completeness")
    row("K1", "fires", "no completeness contract at all",
        completeness("docs/tasks/", drop), completeness.message, "states no completeness")

    def bad_kind(lim):
        lim["front_door"]["completeness"]["kind"] = "an-index-exists"
    row("K2", "fires", "a proof kind the doctrine does not name",
        completeness("docs/tasks/", bad_kind), completeness.message, "doctrine names")

    def unregistered(lim):
        lim["front_door"]["completeness"]["check"] = "NO-SUCH-DOCTRINE"
    row("K3", "fires", "a generated index whose freshness check is not in the driver",
        completeness("docs/tasks/", unregistered), completeness.message,
        "not registered")

    def no_generator(lim):
        lim["front_door"]["completeness"]["generator"] = "scripts/no_such_generator.py"
    row("K4", "fires", "a generated index naming an untracked generator",
        completeness("docs/tasks/", no_generator), completeness.message,
        "REPRODUCIBLE source")

    def wrong_glob(lim):
        lim["front_door"]["completeness"]["expansion_glob"] = "docs/evidence/*.md"
    row("K5", "fires", "a query contract whose expansion is not the part selector",
        completeness("docs/evidence/", wrong_glob), completeness.message,
        "bounds a different collection")

    def absent_rule(lim):
        lim["front_door"]["completeness"]["expansion_text"] = "every file, obviously"
    row("K6", "fires", "a query contract whose rule the document does not state",
        completeness("docs/evidence/", absent_rule), completeness.message,
        "never what the registry says")

    extra = inv._parts(registry_record("docs/tasks/")["limits"]["part_selector"])
    extra = [*extra, {"name": "docs/tasks/NOT-A-REAL-TREE.md", "lines": 1, "bytes": 1,
                      "max_line_bytes": 1}]
    row("K7", "fires", "one member the index does not name",
        completeness("docs/tasks/", parts=extra), completeness.message,
        "it proves every member or it proves none")

    # K8 is the anti-vacuity leg: the naming assertion must DIE when it matches nothing,
    # rather than reporting a comfortable "0 of 88 named, 88 missing". The carrier is a
    # `literal_toc` because that kind runs the naming assertion and nothing else — a
    # `generated_index` would fail one leg earlier, on direct navigation, and the row
    # would prove that leg instead (which is exactly what the first draft did).
    def blind(lim):
        lim["front_door"]["completeness"] = {"kind": "literal_toc",
                                             "index": ".githooks/commit-msg"}
    row("K8", "fires", "an index naming no member at all → the naming FLOOR",
        completeness("docs/tasks/", blind), completeness.message, "FLOOR")

    # --- M1. the CONTINUATION column is a real extraction, not a constant (rung R1) ---
    # The rollover link (`0062` §(d)) lives in the identity tuple, so it needs the same
    # treatment as every other cell: an IDENTITY an author cannot satisfy by choosing a
    # convenient value. Exactly one member may name a successor for each member that names a
    # predecessor, and the two must name EACH OTHER — three independently-read files agreeing.
    links = {r["tree"]: r["continuation"] for r in gen.collect()}
    fwd = {t: c.split("`")[1] for t, c in links.items() if "successor `" in c}
    back = {t: c.split("`")[1] for t, c in links.items() if "continues `" in c}
    assert_eq("M1", (True, True, len(links) - len(fwd) - len(back)),
              (all(back.get(s) == t for t, s in fwd.items()),
               all(fwd.get(p) == t for t, p in back.items()),
               sum(1 for c in links.values() if c == gen.NO_CONTINUATION)),
              f"every rollover link resolves in BOTH directions ({len(fwd)} chain(s)), and "
              "every other member reports none")

    # --- L. the ENUMERATION-PARITY pairs, on the real file (rung R2) ----------------
    with open(index_path, "rb") as fh:
        original = fh.read()
    before = hashlib.sha256(original).hexdigest()

    def strip_continuation(blob: bytes) -> bytes:
        """Blank the first member row's forward rollover link — one direction only.

        This is the defect the column exists to catch: a seal that names its successor in the
        sealed file and nowhere else. If no row carries one the substitution is a no-op and the
        loop's own guard reports the row as proving nothing, rather than passing.
        """
        out, done = [], False
        for ln in blob.split(b"\n"):
            if not done and ln.startswith(b"| `") and b"| successor `" in ln:
                ln = ln[:ln.rindex(b"| successor `")] + b"| \xe2\x80\x94 |"
                done = True
            out.append(ln)
        return b"\n".join(out)

    try:
        for rid, needle, mutated in (
            ("L1", "member rows", original.replace(b"| `active` |", b"| `done` |", 1)),
            ("L2", "node id domain",
             b"\n".join(ln for ln in original.split(b"\n")
                        if not ln.startswith(b"- ID: `CI-GATE-HEALTH.6`"))),
            ("L6", "member rows", strip_continuation(original)),
        ):
            if mutated == original:
                assert_eq(rid, "mutation applied", "mutation NO-OP",
                          "the sabotage never landed — the row proves nothing")
                continue
            with open(index_path, "wb") as fh:
                fh.write(mutated)
            rc, out = sh("bash", "scripts/check_enumeration_parity.sh")
            row(rid, "fires", f"a mutated index fails the {needle} pair", rc, out, needle)
        # The same mutation must also be visible to the author-facing whole-file
        # predicate — two legs over one defect, deliberately.
        rc, _, err = run_gen(["--check"])
        row("L3", "fires", "--check sees the same mutation the gate does", rc, err, "STALE")
    finally:
        with open(index_path, "wb") as fh:
            fh.write(original)
    after = hashlib.sha256(open(index_path, "rb").read()).hexdigest()
    assert_eq("L4", before, after, "the tracked index is restored byte-for-byte")
    rc, out = sh("bash", "scripts/check_enumeration_parity.sh")
    row("L5", "silent", "…and the restored tree passes both pairs again", rc)

    print()
    print(f"{len(ROWS)} row(s); {len(FAILED)} failed"
          + (f": {', '.join(FAILED)}" if FAILED else ""))
    return 1 if FAILED else 0


if __name__ == "__main__":
    sys.exit(main())
