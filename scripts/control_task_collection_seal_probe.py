#!/usr/bin/env python3
"""Negative control for `scripts/task_collection_seal_probe.py`.

Two questions, and the second matters more: can each of the probe's floors FIRE, and does
the probe stay SILENT on every near miss? A measurement nobody has tried to break is a
number, not evidence (`DOCTRINE_ENFORCEMENT.md` §6.1).

EVERY ROW IS RUNG R1 (decision [`0047`](../docs/decisions/0047-negative-control-carrier-is-the-mutation.md)).
Nothing here edits a file: the carriers are a **parameter** (`--seal-set`, whose whole
purpose is to be swept) and an **in-process** rebinding of the probe's own extractors. So
`negative_control.sh`'s `exit 9` — *the substitution never matched, and a check that never
ran reads exactly like a check that correctly did not fire* — cannot occur here, and neither
can `NEGATIVE-CONTROL-MODE-FIDELITY.1`'s mode-only diff, because no executable is restored.

IT DISCRIMINATES THE EXIT CODE, which is why this is a script and not four `negative_control.sh
probe` calls. That helper decides with `[ "$rc" -ne 0 ] && observed="fires"`, so a CRASH reads
as a verdict — the conflation that cost `control_markdown_tables.sh` four unearned PASSes
(`TOOLBOX.md` §6). Here: `1` = a floor fired, `0` = silent, `2` = a usage error, anything
else = **the probe is broken**.

IT ASSERTS THE UNMUTATED TREE SILENT FIRST (`TOOLBOX.md` §7's saturated-instrument trap): a
probe already exiting nonzero would make every row below "fire" for a reason unrelated to
its mutation, so row A runs before any carrier is applied and the run aborts if it is red.

THE PARTITION ROWS ARE NOT DECORATION. `terminal` and `open` partition the collection, so on
each of the four legs their costs must sum to exactly the `all` cost, and `none` must be
zero while its UNIVERSE stays positive. That identity is the strongest available proof that
a leg tracks its selection rather than reporting a constant — and it is the one an author
cannot fake by choosing a convenient number, because three independent runs have to agree.

Deterministic: no clock, no randomness, no network. Log under `.cache/scratch/`
(decision [`0031`](../docs/decisions/0031-ssd-volume-exclusivity.md) §1).
"""

from __future__ import annotations

import contextlib
import io
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import task_collection_seal_probe as probe  # noqa: E402
import task_tree_digest  # noqa: E402

ROWS: list[tuple[str, str, str]] = []  # (id, expectation, description)
FAILED: list[str] = []


def run(argv: list[str]) -> tuple[int, str, str]:
    """Run the probe in-process, capturing both streams and its real exit code."""
    out, err = io.StringIO(), io.StringIO()
    saved = sys.argv
    sys.argv = ["task_collection_seal_probe.py", *argv]
    try:
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            try:
                rc = probe.main()
            except SystemExit as exc:  # a floor raised rather than returned
                rc = exc.code if isinstance(exc.code, int) else 1
                if isinstance(exc.code, str):
                    err.write(exc.code + "\n")
    finally:
        sys.argv = saved
    return rc, out.getvalue(), err.getvalue()


def verdict(rc: int) -> str:
    return {0: "silent", 1: "fires", 2: "usage"}.get(rc, f"BROKEN(rc={rc})")


def row(rid: str, want: str, desc: str, rc: int, err: str = "", needle: str = "") -> None:
    got = verdict(rc)
    ok = got == want
    if ok and needle and needle not in err:
        ok, got = False, f"{got} (message lacks {needle!r})"
    ROWS.append((rid, f"{want} / {got}", desc))
    if not ok:
        FAILED.append(rid)
    print(f"  [{'PASS' if ok else 'FAIL'}] {rid}  expect {want:<6} observe {got:<24} {desc}")


def assert_eq(rid: str, want, got, desc: str) -> None:
    ok = want == got
    ROWS.append((rid, f"{want} / {got}", desc))
    if not ok:
        FAILED.append(rid)
    print(f"  [{'PASS' if ok else 'FAIL'}] {rid}  expect {want!r:<28} observe {got!r:<28} {desc}")


def leg_costs(seal_set: str) -> dict[str, int]:
    """The four departure-cost figures for one selection, parsed from the report."""
    rc, out, err = run(["--seal-set", seal_set, "--top", "1"])
    if rc != 0:
        raise SystemExit(f"control: probe exited {rc} on --seal-set {seal_set}: {err}")
    pat = {
        "authority": r"AUTHORITY\s+(\d+) of (\d+)",
        "owner": r"OWNER\s+(\d+) of (\d+)",
        "path": r"PATH\s+(\d+) of (\d+)",
        "id": r"ID\s+(\d+) of (\d+)",
    }
    got = {}
    for leg, rx in pat.items():
        m = re.search(rx, out)
        if not m:
            raise SystemExit(f"control: could not parse the {leg} leg for --seal-set {seal_set}")
        got[leg] = int(m.group(1))
        got[leg + "_universe"] = int(m.group(2))
    return got


def main() -> int:
    print(__doc__.split("\n")[0])
    print()

    # --- A. the saturated-instrument guard, BEFORE any carrier ----------------------
    rc, out, err = run(["--top", "1"])
    if rc != 0:
        print(f"  [ABORT] the probe is already nonzero (exit {rc}) on an unmutated tree — "
              "every row below would 'fire' for a reason unrelated to its carrier "
              "(TOOLBOX.md §7).", file=sys.stderr)
        print(err, file=sys.stderr)
        return 2
    row("A", "silent", "the unmutated tree, default seal set", rc)

    # --- B–E. the floors, neutered in-process (rung R1: no file is touched) ---------
    saved_tasks = probe.TASKS
    probe.TASKS = "docs/tasks/no-such-subdirectory"
    rc, _, err = run(["--top", "1"])
    probe.TASKS = saved_tasks
    row("B", "fires", "member selector matches nothing → the collection floor",
        rc, err, "0 members parsed")

    saved_status = task_tree_digest.META_STATUS_RE
    task_tree_digest.META_STATUS_RE = re.compile(r"^\0never-matches")
    rc, _, err = run(["--top", "1"])
    task_tree_digest.META_STATUS_RE = saved_status
    row("C", "fires", "status extractor matches nothing → the status floor",
        rc, err, "`- Status:`")

    saved_sh = probe.sh
    probe.sh = lambda *a: "" if a[:2] == ("git", "log") else saved_sh(*a)
    rc, _, err = run(["--top", "1"])
    probe.sh = saved_sh
    row("D", "fires", "the git log walk returns nothing → the authority floor",
        rc, err, "0 governed-era commit-touch events")

    saved_path_re = probe.TASK_PATH_RE
    probe.TASK_PATH_RE = re.compile(r"\0never-matches")
    rc, _, err = run(["--top", "1"])
    probe.TASK_PATH_RE = saved_path_re
    row("E", "fires", "the path-citation extractor matches nothing → the citation floor",
        rc, err, "citation extractor is broken")

    saved_tok_re = probe.TREE_TOKEN_RE
    probe.TREE_TOKEN_RE = re.compile(r"\0never-matches")
    rc, _, err = run(["--top", "1"])
    probe.TREE_TOKEN_RE = saved_tok_re
    row("F", "fires", "the id-citation extractor matches nothing → the citation floor",
        rc, err, "citation extractor is broken")

    # --- G. a usage error is DISCRIMINATED from a floor -----------------------------
    rc, _, err = run(["--seal-set", "NO-SUCH-TREE"])
    row("G", "usage", "an unknown tree name exits 2, never 1 (a typo is not a broken probe)",
        rc, err, "no such tree")

    # --- H–L. the parameter sweep: every leg tracks its selection -------------------
    none_, term, open_, all_ = (leg_costs(s) for s in ("none", "terminal", "open", "all"))
    legs = ("authority", "owner", "path", "id")

    assert_eq("H", [0, 0, 0, 0], [none_[l] for l in legs],
              "--seal-set none costs zero on all four legs")
    assert_eq("I", True, all(none_[l + "_universe"] > 0 for l in legs),
              "…while every UNIVERSE stays positive — a zero cost is not a dead extractor")
    assert_eq("J", [all_[l] for l in legs], [term[l] + open_[l] for l in legs],
              "terminal + open == all on every leg (the partition identity)")
    # K SPLIT AT `.16b1`, AND THE SPLIT IS THE REPAIR RATHER THAN A RELAXATION. Until
    # that leaf the AUTHORITY leg cost its whole universe at `--seal-set all`, because the
    # id domain lived only in the departing files. It now costs ZERO at every selection:
    # `docs/TASK_TREE_INDEX.md` carries the domain, is not a member, and cannot depart.
    # The other three legs are unchanged and still cost their universe.
    assert_eq("K", [all_[l + "_universe"] for l in ("owner", "path", "id")],
              [all_[l] for l in ("owner", "path", "id")],
              "--seal-set all costs exactly its own universe on the three legs the index "
              "does not carry")
    assert_eq("L", [0, 0, 0], [none_["authority"], term["authority"], all_["authority"]],
              "AUTHORITY is 0 at every selection — the `.16b1` front-door index holds the "
              "id domain, so no departure can break resolution")
    assert_eq("L2", True, all(term[l] > 0 for l in ("path", "id")),
              "the operation under consideration still costs nonzero on the two legs the "
              "index does not repair")

    # --- L3. THE ZERO IS CAUSED BY THE INDEX, NOT BY A DEAD LEG --------------------
    # The strongest row here, and the one row M exists to model: a leg that reads zero
    # for the wrong reason is indistinguishable from one that reads zero for the right
    # one. Rebind the index to a file that declares no node ids and the same run FLOORS
    # by name; rebind `declared_ids` so the index contributes nothing and the pre-`.16b1`
    # cost comes straight back. Rung R1 throughout — no file is touched.
    # THE CARRIER MOVED AT `-2.6b2` AND THIS ROW FOLLOWS IT RATHER THAN EXPIRING. The probe
    # used to read the domain out of `probe.TASK_INDEX`; decision `0080` made the front door a
    # SET, so it now reads `task_index_paths()` — the imported list — and rebinding the old
    # constant would leave this row asserting nothing about the code that runs. Rebinding the
    # PATH LIST keeps the row's exact subject: an index that declares no node id must FLOOR.
    saved_index = probe.TASK_INDEX
    saved_paths_fn = probe.task_index_paths
    probe.task_index_paths = lambda: ["docs/TASK_TREE.md"]  # tracked, declares no `- ID:`
    rc, _, err = run(["--seal-set", "terminal", "--top", "1"])
    probe.task_index_paths = saved_paths_fn
    row("L3", "fires", "an index carrying no node id → the domain floor", rc, err,
        "carries the id domain")

    saved_declared = probe.declared_ids
    # A stand-in index carrying ONLY the open trees' ids — the world before `.16b1`,
    # reproduced without emptying the domain (which the floor above correctly refuses).
    open_paths = [r["path"] for r in probe.members()
                  if r["status"] not in probe.TERMINAL_STATUSES]
    stand_in = saved_declared(open_paths)
    # THE MATCH IS ON THE PATH LIST THE PROBE ACTUALLY PASSES, and at `-2.6b2` that stopped
    # being `[saved_index]`: decision `0080` made the front door a SET, so the probe now hands
    # `task_index_paths()` — the root plus 54 shards — to this function. Matching the old
    # one-element list left the stand-in unreachable and took the cost to 0, which failed row
    # `L4`'s `neutered > 0` leg LOUDLY rather than passing as a comfortable zero. That is the
    # discrimination `L4` was rebuilt for, catching its own carrier moving.
    index_paths_now = probe.task_index_paths()
    probe.declared_ids = lambda paths: (
        stand_in if paths == index_paths_now else saved_declared(paths))
    without_index = leg_costs("terminal")
    probe.declared_ids = saved_declared
    restored = leg_costs("terminal")
    # THE MAGNITUDE IS REPORTED, NEVER PINNED, AND THE PIN IS WHAT FAILED HERE RATHER THAN
    # WHAT PROTECTED ANYTHING (leaf `.25`). This row landed asserting 222, was re-pinned to
    # 455 at `.16b2`, and was RED again ONE COMMIT LATER at `.16b3a` (576) with two commits
    # landing over it unseen. The cause is not a wrong number: the leg counts governed-era
    # COMMIT-TOUCH EVENTS, so it is a property of *history*, and the commit that writes the
    # literal is one of the commits it counts — stale on arrival, decision `0051`, and the
    # exact shape `.20` deleted from `docs/live-doc-registry.json` instead of re-measuring.
    # A figure that needs a rule about when it may be edited is a figure the instrument
    # should derive. Row `M` below had already refused the same pin for the same reason.
    #
    # WHAT THE ROW IS FOR IS A DISCRIMINATION, AND IT IS NOW ASSERTED DIRECTLY, IN THREE
    # LEGS THAT NO HISTORY CAN INVALIDATE AND THAT CAN ALL STILL FAIL:
    #   (1) neuter the index  → the cost must go STRICTLY POSITIVE. A dead or constant leg
    #       reads zero here, which is precisely the confusion this row exists to remove;
    #   (2) with the real index → the cost must be ZERO. That is `.16b1`'s landed claim;
    #   (3) restore the index  → the zero must COME BACK. This leg is new: it proves the
    #       move in (1) is attributable to the carrier alone and that the rung-R1 in-process
    #       rebinding left nothing behind (`0047`). A leaked stand-in fails it.
    # Weakening (1) to `>= 0` would be the tautology `.25` forbids; it is `> 0` and the
    # measured value is printed so a reader still sees the size without the file storing it.
    def l4_holds(neutered: int, real: int, restored_: int) -> bool:
        """L4's whole claim as ONE predicate, so the row that proves it can fail tests the
        same thing the row above asserts rather than a copy of it
        (`feedback_full_factorization`)."""
        return neutered > 0 and real == 0 and restored_ == 0

    live = (without_index["authority"], term["authority"], restored["authority"])
    assert_eq("L4", True, l4_holds(*live),
              f"neutering the index takes AUTHORITY 0 → {live[0]} and restoring it returns "
              f"{live[2]} — the zero tracks the `.16b1` artefact, not a dead leg. Magnitude "
              "REPORTED, never pinned: it counts commit-touch events, so a literal here is "
              "stale on arrival (`0051`, `.25`)")

    # --- L4b. THE REPAIRED ROW IS PROVED TO STILL FAIL ------------------------------
    # Replacing a stale pin with a looser predicate is only a repair if the predicate can
    # still be wrong, so `.25`'s "may not weaken the row to a tautology" is MEASURED here
    # rather than promised in a comment. Feed L4's own predicate the three readings that
    # must break it; a row rewritten to `>= 0` turns the first of these True and this row
    # goes red, which is the guard the next author actually needs.
    assert_eq("L4b", [False, False, False],
              [l4_holds(0, 0, 0),           # a dead/constant leg: neutering changes nothing
               l4_holds(live[0], 1, 0),     # the index does NOT hold the id domain
               l4_holds(live[0], 0, 1)],    # the in-process rebinding leaked
              "L4's predicate rejects all three ways it can be wrong — a dead leg, an index "
              "that does not hold the domain, and a leaked rebinding — so the row it "
              "replaced a pinned tally with can still fail")

    # --- L4c. THE CARRIER IS PROVED LIVE, NOT ONLY THE PREDICATE --------------------
    # L4b tests `l4_holds` as a pure function. That is necessary and NOT sufficient: it
    # would keep passing if a refactor disconnected the stand-in entirely and L4 began
    # reading a number nothing produced. So mutate the PIPELINE — make the stand-in answer
    # every query with the FULL domain, which turns L4's neutering into a no-op — and
    # require the cost to collapse to 0 and `l4_holds` to go False.
    #
    # THIS ROW EXISTS BECAUSE ITS ABSENCE WAS THE GAP (`.28`). `.25` ran exactly this
    # mutation and reported L4 red as the only failing row of 20 — but it ran it in a
    # scratch harness that was then deleted, so the strongest evidence for the repair was
    # the one part of it nobody could re-run. That is the standard this very file applies
    # to everything else (`DOCTRINE_ENFORCEMENT.md` §6.1), applied one level up to itself:
    # a break-attempt that is not repeatable is a recollection, not a control.
    # Rung R1 (`0047`): an in-process rebinding, no file touched, nothing to restore.
    # Always the FULL front-door domain, ignoring the argument — which is what disables the
    # stand-in. Reads the path LIST since `-2.6b2`, for row `L3`'s reason: the domain is a set.
    probe.declared_ids = lambda paths: saved_declared(probe.task_index_paths())
    no_op = leg_costs("terminal")
    probe.declared_ids = saved_declared
    assert_eq("L4c", (0, False),
              (no_op["authority"],
               l4_holds(no_op["authority"], term["authority"], restored["authority"])),
              "disabling the stand-in collapses the AUTHORITY cost to 0 and turns L4's "
              "predicate False — the carrier is what produces L4's reading, so the row "
              "cannot survive a refactor that disconnects it")

    # --- M. the owner leg PARTITIONS, which is what "not a dead leg" actually means ---
    # THE OPEN-SET FIGURE IS NOT PINNED, and that is a repair rather than a weakening.
    # It was `18` until `.16b1` registered one more registry owner and read 19 — a
    # hardcoded count here is a shadow of the registry's owner set on all three of
    # decision `0033`'s tests, and it would fail on the next leaf that registers an owner
    # while proving nothing this row is about.
    #
    # THE TERMINAL FIGURE WAS PINNED TOO, AT `0`, AND IT WENT RED (`CLAIM-VERIFICATION-
    # ADOPTION.1c`). Half the repair above was applied to the open set and not to its
    # complement, and the zero survived only because every registry owner then lived in an
    # OPEN tree. `LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION` has since been sealed with 17
    # registry owners naming its leaves, so the terminal cost is 17 — a correct measurement
    # of a changed repository, not a regression in the probe. The row was asserting a fact
    # about the trees while claiming to assert a property of the leg.
    #
    # What the leg must actually satisfy is a PARTITION: terminal and open are complementary
    # selections over one collection, so their two costs sum to the shared universe. That is
    # strictly stronger than the old `0 / nonzero` pair as an anti-dead-leg test — a leg
    # returning `0` for both fails it unless the universe is empty (which the floor rejects),
    # and a leg returning the universe for both fails it too — and it cannot go stale,
    # because every term moves together. Measured here at 17 + 5 = 22.
    assert_eq("M", (True, True, True),
              (term["owner"] + open_["owner"] == term["owner_universe"],
               term["owner_universe"] == open_["owner_universe"],
               term["owner_universe"] > 0),
              f"OWNER partitions: {term['owner']} terminal + {open_['owner']} open = "
              f"{term['owner_universe']} — one universe, no leg constant, floor positive")

    # --- N. determinism -------------------------------------------------------------
    rc1, out1, _ = run(["--json"])
    rc2, out2, _ = run(["--json"])
    assert_eq("N", (0, True), (rc1, out1 == out2 and rc2 == 0),
              "two --json runs are byte-identical")

    # --- O. a near miss that must stay SILENT ---------------------------------------
    # `PHASE-4` is a prefix of the real tree `PHASE-4-HIERARCHY`. A token regex without
    # both boundaries would mint a phantom tree from every mention of the real one.
    trees = {r["tree"] for r in probe.members()}
    phantom = {m.group(1) for m in probe.TREE_TOKEN_RE.finditer(
        "PHASE-4-HIERARCHY PHASE-4 pre-PHASE-4-HIERARCHY-x")} - trees
    assert_eq("O", {"PHASE-4"}, phantom,
              "the token regex is boundary-anchored: only the standalone prefix is a "
              "non-tree, and neither hyphenated neighbour splits")

    # --- P. the citation scan's ONE exclusion is scoped to ONE file ------------------
    # `.16b1` excluded the generated index from the citation legs, on the argument that
    # its pointers are re-derived by the departure rather than orphaned. An exclusion is
    # a claim about the measurement, so it is measured: the scan must cover every tracked
    # file except the collection's own members and that single named file.
    all_tracked = probe.sh("git", "ls-files").splitlines()
    # THE EXCLUSION IS A SET SINCE `-2.6b2`: the root AND every emitted shard, for the same
    # stated reason — their pointers are re-derived by the departure being costed, so counting
    # them would measure the generator. Read from the probe's own list, never re-derived here.
    index_set = set(probe.task_index_paths())
    expected = len([p for p in all_tracked
                    if p and not p.startswith("docs/tasks/") and p not in index_set])
    scanned = probe.citation_legs(set(), {r["tree"] for r in probe.members()})["scanned"]
    assert_eq("P", expected, scanned,
              "the citation scan covers every tracked file outside the collection except "
              "the generated index — one exclusion, named, not a pattern")

    print()
    print(f"{len(ROWS)} row(s); {len(FAILED)} failed"
          + (f": {', '.join(FAILED)}" if FAILED else ""))
    return 1 if FAILED else 0


if __name__ == "__main__":
    sys.exit(main())
