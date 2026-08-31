#!/usr/bin/env python3
"""Negative control for `scripts/gen_dev_notes_index.py` and the pair that gates its output.

`LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.2` (ex `-3.4c3`). Two things landed at `-3.4c2` and
neither is proved by having run: the generator's floors, and `ENUMERATION-PARITY` pair 10. A
floor whose only evidence is that it has never fired is the self-tick `DOCTRINE_ENFORCEMENT.md`
§6.1 disqualifies, so every row below shows the mechanism FIRING on a real defect and — the
half that matters more — staying SILENT on the near miss beside it.

MOST ROWS ARE RUNG R1 (decision [`0047`](../docs/decisions/0047-negative-control-carrier-is-the-mutation.md)):
the carrier is an in-process rebinding or a fabricated argument, so `negative_control.sh`'s
`exit 9` — *the substitution never matched, and a check that never ran reads exactly like a
check that correctly did not fire* — cannot occur.

THE PARITY AND STALE ROWS ARE RUNG R2 AND SAY SO, because that gate is a shell script reading
fixed tracked paths: there is no parameter to sweep and nothing to rebind. So they edit the
real files, and they carry the three obligations that class needs — **assert the mutation
landed**, **restore in a `finally`**, and **prove the restore** by SHA-256 against the bytes
read before the first edit.

IT DISCRIMINATES THE EXIT CODE: `1` = fired, `0` = silent, anything else = the instrument is
broken. A crash read as a verdict is what cost `control_markdown_tables.sh` four unearned
PASSes (`TOOLBOX.md` §6).

IT ASSERTS THE UNMUTATED TREE SILENT FIRST (`TOOLBOX.md` §7's saturated-instrument trap): an
instrument already red would make every row below "fire" for a reason unrelated to its carrier.

Deterministic: no clock, no randomness, no network. Scratch under `.cache/scratch/`
(decision [`0031`](../docs/decisions/0031-ssd-volume-exclusivity.md) §1).
"""

from __future__ import annotations

import contextlib
import hashlib
import io
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import gen_dev_notes_index as gen  # noqa: E402
import live_doc_inventory as inv  # noqa: E402
import shard_planner  # noqa: E402

SCRATCH = os.path.join(ROOT, ".cache/scratch/dev-notes-index-control")
ROWS: list[str] = []
FAILED: list[str] = []


def verdict(rc: int) -> str:
    return {0: "silent", 1: "fires"}.get(rc, f"broken (exit {rc})")


def run_gen(argv: list[str]) -> tuple[int, str, str]:
    """Run the generator in-process, capturing both streams and its real exit code."""
    out, err = io.StringIO(), io.StringIO()
    saved = sys.argv
    sys.argv = ["gen_dev_notes_index.py", *argv]
    try:
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            try:
                rc = gen.main()
            except SystemExit as exc:                    # a FLOOR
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
    print(f"  [{'PASS' if ok else 'FAIL'}] {rid:<3} expect {want:<6} observe {got:<30} {desc}")


def assert_eq(rid: str, want, got, desc: str) -> None:
    ok = want == got
    ROWS.append(rid)
    if not ok:
        FAILED.append(rid)
    print(f"  [{'PASS' if ok else 'FAIL'}] {rid:<3} expect {want!r:<26} observe {got!r:<26} {desc}")


def sh(*args: str) -> tuple[int, str]:
    p = subprocess.run(args, cwd=ROOT, capture_output=True, text=True)
    return p.returncode, p.stdout + p.stderr


def porcelain() -> str:
    return sh("git", "status", "--porcelain")[1]


def with_members(names: list[str], argv=("--check",)) -> tuple[int, str, str]:
    """Run the generator with a fabricated member set (rung R1 — nothing on disk moves)."""
    saved = gen.members
    gen.members = lambda: names
    try:
        return run_gen(list(argv))
    finally:
        gen.members = saved


def main() -> int:
    print(__doc__.split("\n")[0])
    print()
    os.makedirs(SCRATCH, exist_ok=True)
    before_tree = porcelain()
    index_path = os.path.join(ROOT, gen.INDEX)
    shard_dir = os.path.join(ROOT, gen.shard_dir())

    # --- A. the saturated-instrument guard, BEFORE any carrier ------------------------
    rc, _, err = run_gen(["--check"])
    if rc != 0:
        print(f"  [ABORT] the generator is already nonzero (exit {rc}) on an unmutated tree "
              "— every row below would 'fire' for a reason unrelated to its carrier "
              "(TOOLBOX.md §7).", file=sys.stderr)
        print(err, file=sys.stderr)
        return 2
    row("A", "silent", "--check on the committed set", rc)

    # --- B. determinism, over the WHOLE emitted set ------------------------------------
    # A splitter whose grouping depended on dict order would agree on the root and differ in
    # the shards, so the root alone is not the subject.
    first, first_files, _ = gen.build()
    second, second_files, _ = gen.build()
    assert_eq("B", True, first == second and first_files == second_files,
              "two renders are byte-identical, root AND every shard")

    # --- C. the member floor, and the near miss one member above it --------------------
    # MEMBER_FLOOR is MEASURED (6 = the fence-masked minimum over all 460 revisions that ever
    # touched the ledger), so the interesting pair is n = FLOOR-1 against n = FLOOR.
    below = [f"2026-01-{d:02d} — fixture {d}" for d in range(1, gen.MEMBER_FLOOR)]
    at = [f"2026-01-{d:02d} — fixture {d}" for d in range(1, gen.MEMBER_FLOOR + 1)]
    rc, _, err = with_members(below)
    row("C1", "fires", f"{len(below)} members, one below the measured floor of "
        f"{gen.MEMBER_FLOOR}", rc, err, "FLOOR")
    rc, _, err = with_members(at, argv=["--stdout"])
    row("C2", "silent", f"…and exactly {gen.MEMBER_FLOOR} renders (the floor will not cry "
        "wolf)", rc, err)

    # --- D. the duplicate-heading floor ------------------------------------------------
    # Both sides of the parity pair compare SETS, so two identical headings would collapse
    # into one row and the gate would be silent about a member it can no longer name.
    dup = at[:-1] + [at[0]]
    rc, _, err = with_members(dup)
    row("D1", "fires", "two members with the identical heading → the duplicate floor", rc,
        err, "duplicate heading")
    near = at[:-1] + [at[0] + "."]
    rc, _, err = with_members(near, argv=["--stdout"])
    row("D2", "silent", "…and two members differing by ONE character render", rc, err)

    # --- E. the member set really comes from the REGISTRY'S selector -------------------
    # Not a pattern typed in the generator: narrowing the DECLARED heading level must change
    # what the generator sees. This is the property that makes `0091`'s ruled re-depth a
    # regeneration rather than a rewrite.
    base = len(gen.members())
    saved_sel = gen.part_selector
    gen.part_selector = lambda: {**saved_sel(), "heading_level": 3}
    narrowed = len(gen.members())
    gen.part_selector = saved_sel
    assert_eq("E", True, narrowed != base and narrowed > 0,
              f"a re-depthed selector changes the member set ({base} → {narrowed})")

    # --- F. the hard per-file bound ----------------------------------------------------
    # Rung R1: the bound is a module-level name of the GENERATOR precisely so a control can
    # rebind it (the property `-3.4c1` measured on the sibling and recorded in
    # DEVELOPMENT_NOTES.md). At a bound nothing can satisfy, the generator must REFUSE.
    names = gen.members()
    real_bound = gen.SHARD_BOUND
    try:
        gen.SHARD_BOUND = 512
        try:
            gen.render(names)
            row("F1", "fires", "a bound nothing can satisfy ⇒ the generator FLOORED", 0)
        except shard_planner.Floor:
            row("F1", "fires", "a bound nothing can satisfy ⇒ the generator FLOORS rather "
                               "than emitting over it", 1)
        gen.SHARD_BOUND = real_bound
        try:
            gen.render(names)
            row("F2", "silent", "and the real bound emits cleanly — the floor is live, not "
                                "inert", 0)
        except shard_planner.Floor as exc:
            row("F2", "silent", f"the real bound floored: {exc}", 1)
    finally:
        gen.SHARD_BOUND = real_bound

    # --- G. the trie key is TOTAL, including under case -------------------------------
    # Every key but the last is case-folded, so two headings differing ONLY in case share the
    # whole folded sequence; the EXACT terminal key is what separates them, and without it
    # they reach the undividable floor with a message claiming they are equal.
    a, b = "Design notes", "Design Notes"
    assert_eq("G1", True, gen.keys_of(a)[:-1] == gen.keys_of(b)[:-1],
              "two case-variant headings share every key BUT the last")
    assert_eq("G2", True, gen.keys_of(a) != gen.keys_of(b),
              "…and the exact terminal key separates them (the key is TOTAL)")

    # --- H. the fence mask, on a fabricated file (rung R1) -----------------------------
    # `_parts` masks fenced blocks, so a `##` inside a fence is an EXAMPLE and not a member.
    # An extractor that counted one would disagree with the authority it mirrors.
    fixture = os.path.join(SCRATCH, "fenced.md")
    with open(fixture, "w", encoding="utf-8") as fh:
        fh.write("# T\n\n## Real one\n\nbody\n\n```text\n## Fenced example\n```\n\n"
                 "## Real two\n\nbody\n")
    got = [p["name"] for p in inv._parts({"kind": "sections",
                                          "file": os.path.relpath(fixture, ROOT),
                                          "heading_level": 2})]
    assert_eq("H", ["Real one", "Real two"], got,
              "a `##` inside a code fence is not a member")

    # --- I. every emitted link resolves FROM THE FILE THAT CARRIES IT ------------------
    # The live defect `-3.4c2` found by emitting: an intermediate node's child links were
    # written with the shard directory prefixed, which is correct only from the ROOT.
    def broken(files: dict[str, str]) -> list[tuple[str, str]]:
        bad = []
        for path, body in files.items():
            for m in re.finditer(r"\]\(([^)#]+)\)", body):
                tgt = os.path.normpath(os.path.join(os.path.dirname(path), m.group(1)))
                if not os.path.exists(os.path.join(ROOT, tgt)):
                    bad.append((path, m.group(1)))
        return bad

    root_text, files = gen.render(names)
    emitted = {gen.INDEX: root_text, **files}
    nested = [p for p, body in files.items() if "→ [" in body]
    assert_eq("I1", True, bool(nested),
              f"the live trie HAS an intermediate node ({len(nested)}), so I2/I3 are reachable")
    assert_eq("I2", [], broken(emitted), "every emitted link resolves from its own carrier")
    # The near miss: re-render with the pre-repair spelling (always prefix the directory) and
    # show it does NOT resolve — an assertion that cannot fail is not an assertion.
    saved_entry = gen.entry_line
    gen.entry_line = lambda kp, n: (
        f"- **{kp[-1]}** → [{' '.join(kp)}]"
        f"({os.path.basename(gen.shard_dir())}/{shard_planner.shard_name(kp)}) · {n} section(s)")
    try:
        bad_root, bad_files = gen.render(names)
    finally:
        gen.entry_line = saved_entry
    assert_eq("I3", True, bool(broken({gen.INDEX: bad_root, **bad_files})),
              "the pre-repair spelling leaves a link that resolves nowhere")

    # --- J. the gate: a mutated shard, a deleted row, and a STALE shard (rung R2) -------
    shard = sorted(p for p in files if p.endswith(".md")
                   and "- Section: " in files[p])[0]
    shard_path = os.path.join(ROOT, shard)
    original = open(shard_path, "rb").read()
    before = hashlib.sha256(original).hexdigest()
    stray_rel = f"{gen.shard_dir()}/zzz-control-stale.md"
    stray = os.path.join(ROOT, stray_rel)
    try:
        extra = original.replace(b"<!--/enum:dev-notes-sections-->",
                                 b"- Section: A ghost section\n<!--/enum:dev-notes-sections-->")
        assert extra != original, "the sabotage never landed"
        open(shard_path, "wb").write(extra)
        rc, out = sh("bash", "scripts/check_enumeration_parity.sh")
        row("J1", "fires", "a row the ledger does not declare fails pair 10", rc, out,
            "A ghost section")

        lines = original.split(b"\n")
        victim = next(i for i, ln in enumerate(lines) if ln.startswith(b"- Section: "))
        gone = b"\n".join(lines[:victim] + lines[victim + 1:])
        assert gone != original, "the sabotage never landed"
        open(shard_path, "wb").write(gone)
        rc, out = sh("bash", "scripts/check_enumeration_parity.sh")
        row("J2", "fires", "a member the index stops naming fails pair 10 (the reverse "
            "direction)", rc, out, "MISSING from")

        open(shard_path, "wb").write(original)
        # A STALE shard: tracked, so `git ls-files` sees it, and the generator no longer
        # emits it. An untracked stray is NOT part of the committed set (`0074`).
        with open(stray, "w", encoding="utf-8") as fh:
            fh.write("# stale\n\n<!--enum:dev-notes-sections-->\n"
                     "- Section: A ghost section\n<!--/enum:dev-notes-sections-->\n")
        sh("git", "add", "--intent-to-add", "--", stray_rel)
        sh("git", "add", "--", stray_rel)
        rc, _, err = run_gen(["--check"])
        row("J3", "fires", "a tracked shard the generator no longer emits reads STALE", rc,
            err, "STALE (committed, no longer emitted)")
    finally:
        open(shard_path, "wb").write(original)
        if os.path.exists(stray):
            sh("git", "rm", "-q", "--cached", "--force", "--", stray_rel)
            os.remove(stray)
    after = hashlib.sha256(open(shard_path, "rb").read()).hexdigest()
    assert_eq("J4", before, after, "the mutated shard is restored byte-for-byte")
    rc, out = sh("bash", "scripts/check_enumeration_parity.sh")
    row("J5", "silent", "…and the restored tree passes pair 10 again", rc)
    rc, _, err = run_gen(["--check"])
    row("J6", "silent", "…and --check agrees the set reproduces", rc, err)

    # --- K. THE DATE KEY READS BOTH EDGES, AND THE SEAM IS A FLOOR --------------------
    # `DEV-NOTES-INDEX-DATE-SEAM.2`. The key used to read a leading ISO date only, and the
    # front door told its reader the `undated` bucket held sections that PREDATE the dating
    # convention. Measured at `.0`: 78 of that bucket's 89 members carried a date, 68 of them
    # from `2026-08`. These rows are the two halves of the repair — the routing, and the floor
    # that stops a THIRD convention arriving in silence the same way.
    #
    # THE CARRIERS ARE FABRICATED MEMBER SETS (rung R1), so nothing on disk moves and there is
    # no `sed` whose match can fail — `0047`'s preferred carrier.

    def route_of(target: str, others: list[str]) -> str:
        """Which shard a member lands in, under the LIVE key. `''` if it is not emitted."""
        saved = gen.members
        gen.members = lambda: sorted([target, *others])
        try:
            _root, files, _names = gen.build()
        finally:
            gen.members = saved
        for path, text in files.items():
            if f"\n- Section: {target}\n" in text + "\n":
                return os.path.basename(path)
        return ""

    # A spread wide enough to force sharding, in months the carriers do not use, so a carrier
    # is never merged into a filler's node. THE ASSERTION IS THE KEY PATH, NOT THE FILENAME:
    # the planner is path-compressed, so how DEEP a node sits is its own decision and pinning
    # a full basename would be asserting the planner's arithmetic instead of the key's.
    spread = [f"2026-{m:02d}-{d:02d} — filler {m}/{d}: " + "x" * 160
              for m in (1, 2, 3, 7, 9, 10, 11, 12) for d in range(1, 29)]

    # THE PROPERTY IS THE EQUIVALENCE, NOT THE FILENAME. The planner is path-compressed, so
    # a month with one member is emitted as `05.md` and not `2026__05.md` — pinning a
    # basename would assert the planner's arithmetic rather than the key's, and the first
    # draft of these rows did exactly that and failed for a reason unrelated to their claim.
    # What the either-edge key CLAIMS is that the two written forms of one date are the same
    # key, so that is what is asserted: both land in the SAME shard, and it is not `undated`.

    def same_shard(a: str, b: str) -> tuple[str, str]:
        return route_of(a, spread + [b]), route_of(b, spread + [a])

    got, want = same_shard("A trailing-dated entry (2026-05-04)",
                           "2026-05-04 — a leading-dated entry")
    assert_eq("K1", True, bool(got) and got == want and got != "undated.md",
              f"a TRAILING-dated heading keys with its LEADING twin ({got or 'nowhere'}), "
              "not to `undated`")
    assert_eq("K2", "undated.md", route_of("A heading with no date at all", spread),
              "…and a genuinely undated heading still routes to `undated`")
    # THE LIVE CASE THAT WIDENED THE KEY. One real heading ends `(2026-04-15 → 2026-04-16)`.
    # A trailing pattern demanding a LONE date would leave it in `undated` while the seam
    # floor below flagged it — the repair would have shipped with a live false positive.
    got, want = same_shard("Construction-time CSE (2026-04-15 → 2026-04-16)",
                           "2026-04-15 — a leading-dated entry")
    assert_eq("K3", True, bool(got) and got == want and got != "undated.md",
              f"a trailing date RANGE keys on the range's START ({got or 'nowhere'})")
    got, want = same_shard("2026-06-09 — a leading-dated entry",
                           "A heading with no date at all")
    assert_eq("K4", True, bool(got) and bool(want) and got != want and want == "undated.md",
              f"…and the key still DISCRIMINATES: dated {got or 'nowhere'} against "
              f"undated {want or 'nowhere'}")

    # THE SEAM FLOOR. A third convention — a date at an edge the key cannot read — must FIRE
    # rather than arrive in `undated` unannounced, which is exactly how 78 sections lost their
    # route for twelve days.
    rc, _, err = with_members(sorted(["[2026-09-01] a bracketed date the key cannot read",
                                      *spread]))
    row("K5", "fires", "a THIRD dating convention trips the seam floor", rc, err,
        "cannot read")
    # …AND THE CRY-WOLF CASE THE FLOOR IS ANCHORED TO AVOID. A date QUOTED mid-heading is not
    # the heading's date; flagging one is how a floor earns its deletion.
    rc, _, err = with_members(sorted(["Notes on the 2026-04-21 run and what it showed",
                                      *spread]), argv=["--stdout"])
    row("K6", "silent", "…and a date quoted MID-heading is not a seam", rc, err)
    # AND THE FLOOR DOES NOT MANDATE A DATE — `COMMIT.md` step 4 does not, and minting that
    # rule was refused at `.1` as the owner's call. An undated heading renders.
    rc, _, err = with_members(sorted(["A heading with no date at all", *spread]),
                              argv=["--stdout"])
    row("K7", "silent", "…and an UNDATED heading is legal, not a floor", rc, err)

    # THE CHANGE IS A RE-ROUTE AND NOTHING ELSE: the emitted MEMBER set must be identical
    # under the old leading-only key and the live one. Parity pair 10 holds this against the
    # ledger; this row holds it against the key's own predecessor, which is the direction that
    # says no member moved — only where a reader finds it.
    def sections_under(keyfn) -> set:
        saved_keys, saved_members = gen.keys_of, gen.members
        gen.keys_of, gen.members = keyfn, lambda: sorted(saved_members())
        try:
            _root, files, _names = gen.build()
        finally:
            gen.keys_of, gen.members = saved_keys, saved_members
        out = set()
        for text in files.values():
            out |= {l[len("- Section: "):] for l in text.split("\n")
                    if l.startswith("- Section: ")}
        return out

    def legacy_keys(name: str) -> list:
        m = gen.LEADING_DATED.match(name)
        head = [m.group(1), m.group(2), m.group(3)] if m else [gen.UNDATED_KEY]
        body = [tok for tok in re.split(r"[^0-9A-Za-z]+", name.lower()) if tok]
        return head + body + [name.lower(), name]

    assert_eq("K8", True, sections_under(legacy_keys) == sections_under(gen.keys_of),
              "the either-edge key re-routes members and adds or drops none")

    # --- T. every carrier above is restored ---------------------------------------------
    assert_eq("T1", before_tree, porcelain(),
              "the working tree is byte-identical either side of this control")

    print()
    print(f"{len(ROWS)} row(s); {len(FAILED)} failed"
          + (f": {', '.join(FAILED)}" if FAILED else ""))
    return 1 if FAILED else 0


if __name__ == "__main__":
    sys.exit(main())
