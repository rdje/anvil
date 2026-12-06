#!/usr/bin/env python3
"""Negative control for `scripts/task_part_pressure_probe.py`.

Two questions, and the second matters more: can each of the probe's floors FIRE, and does
the probe stay SILENT on every near miss? A measurement nobody has tried to break is a
number, not evidence (`DOCTRINE_ENFORCEMENT.md` §6.1).

EVERY ROW IS RUNG R1 (decision [`0047`](../docs/decisions/0047-negative-control-carrier-is-the-mutation.md)).
Nothing here edits a file: the carriers are **parameters** (`--target`, `--ceiling`, whose
whole purpose is to be swept) and **in-process** rebindings of the probe's own extractors.
So `negative_control.sh`'s `exit 9` — *the substitution never matched, and an experiment
that never ran reads exactly like a check that correctly did not fire* — cannot occur here,
and neither can `NEGATIVE-CONTROL-MODE-FIDELITY.1`'s mode-only diff, because no executable
is restored.

IT DISCRIMINATES THE EXIT CODE, which is why this is a script and not seven
`negative_control.sh probe` calls. That helper decides with `[ "$rc" -ne 0 ] &&
observed="fires"`, so a CRASH reads as a verdict — the conflation that cost
`control_markdown_tables.sh` four unearned PASSes (`TOOLBOX.md` §6). Here: `1` = a floor
fired, `0` = silent, `2` = a usage error, anything else = **the probe is broken**.

IT ASSERTS THE UNMUTATED TREE SILENT FIRST (`TOOLBOX.md` §7's saturated-instrument trap): a
probe already exiting nonzero would make every row below "fire" for a reason unrelated to
its mutation, so row A runs before any carrier is applied and the run aborts if it is red.

THE IDENTITY ROWS ARE THE STRONGEST LEG, AND THEY ARE WHAT AN AUTHOR CANNOT FAKE. The
anatomy partitions every measured byte into required sections, the title line and accretion,
so those three products must sum to EXACTLY the aggregate — a figure computed by a different
code path. Likewise the evidence floor is a subset of a part's bytes on every part, and the
widest content line must reproduce against an independent scan of the raw files. A leg that
had gone dead and returned a constant fails all three; choosing a convenient number cannot
satisfy them, because three independent products have to agree.

THE SWEEPS PROVE THE LEGS ARE LIVE WITHOUT A FILE TO MUTATE. Moving `--target` must move
`parts_over_target` monotonically and reach both endpoints (0 parts over, every part over);
moving `--ceiling` must move headroom by exactly the same delta on every part; moving
`--read-limit` must move the read-path verdict the same way. A leg reporting a constant
passes none of the three.

THE READ-PATH ROWS (`V1`-`V10`, decision `0102`) CARRY ONE THING THE OTHERS DO NOT: an
INVERTED floor. `V6` writes a byte figure into the registry block and the probe must FAIL,
because the reference point is an observed environment fact owned by
`live_doc_inventory.READ_LIMIT_BYTES` and a copy in a declaration is `0033`'s shadow. The
rows that separate that leg from *"big files are bad"* are `V8` (the SEALED parts above the
reference must every one report `—`, because the subject is `docs/TASK_TREE.md`'s live window
and not size), `V9` (blind the eligible-leaf leg and every breach must fall back to
`warning`) and `V10`/`V11` (one byte either side of the bound, on a carrier chosen per TIER:
silent AT it, fires BELOW it).

`V9`-`V11` ARE THE SECOND VERSION AND THE FIRST ONE'S FAILURE IS THE LESSON. Both originally
asserted facts about the collection — *"some part is currently rollover-required"* and
*"the largest live-window part fires as ROLLOVER"* — and the very next commit falsified both
by performing the rollover those rows existed to describe. That is `U8`'s comment repeated
three rows below `U8`. Each now builds its subject by SWEEP (`--read-limit 1`) or names its
carrier by the PROPERTY under test, and floors rather than passing when the tree has none.

Deterministic: no clock, no randomness, no network. Log under `.cache/scratch/`
(decision [`0031`](../docs/decisions/0031-ssd-volume-exclusivity.md) §1).
"""

from __future__ import annotations

import contextlib
import io
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import task_part_pressure_probe as probe  # noqa: E402

ROWS: list[tuple[str, str, str]] = []
FAILED: list[str] = []


def run(argv: list[str]) -> tuple[int, str, str]:
    """Run the probe in-process, capturing both streams and its real exit code."""
    out, err = io.StringIO(), io.StringIO()
    saved = sys.argv
    sys.argv = ["task_part_pressure_probe.py", *argv]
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
    print(f"  [{'PASS' if ok else 'FAIL'}] {rid}  expect {want:<6} observe {got:<26} {desc}")


def assert_eq(rid: str, want, got, desc: str) -> None:
    ok = want == got
    ROWS.append((rid, f"{want} / {got}", desc))
    if not ok:
        FAILED.append(rid)
    print(f"  [{'PASS' if ok else 'FAIL'}] {rid}  expect {want!r:<26} observe {got!r:<26} {desc}")


def snapshot(argv: list[str]) -> dict:
    """The probe's own JSON view for one parameterization."""
    rc, out, err = run([*argv, "--json"])
    if rc != 0:
        raise SystemExit(f"control: probe exited {rc} on {argv}: {err}")
    return json.loads(out)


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
    row("A", "silent", "the unmutated tree, declared target and ceiling", rc)

    base = snapshot([])

    # --- B–H. the floors, neutered in-process (rung R1: no file is touched) ---------
    saved = {name: getattr(probe, name) for name in
             ("required_sections", "node_fields", "parts", "dissect", "update_profile",
              "EVIDENCE_FIELD", "EVIDENCE_SECTION", "HEADING_RE")}

    def restore():
        for name, value in saved.items():
            setattr(probe, name, value)

    try:
        probe.required_sections = lambda: []
        rc, _, err = run([])
        row("B", "fires", "the workflow's required-section list reads empty", rc, err,
            "contract extractor is broken")
        restore()

        probe.node_fields = lambda: ["ID", "Status", "Goal", "Acceptance", "Commit"]
        rc, _, err = run([])
        row("C", "fires", "`Node Rules` no longer declares the evidence FIELD", rc, err,
            "evidence floor is measured against a field name")
        restore()

        real_required = saved["required_sections"]()
        probe.required_sections = lambda: [s for s in real_required
                                           if not s.startswith(probe.EVIDENCE_SECTION)]
        rc, _, err = run([])
        row("D", "fires", "the contract no longer requires the evidence SECTION", rc, err,
            "section name that no longer exists")
        restore()

        probe.parts = lambda sel: []
        rc, _, err = run([])
        row("E", "fires", "the registry's part selector matches nothing", rc, err,
            "part selector is broken")
        restore()

        # The section matcher, broken WITHOUT touching the part list: every heading is
        # renamed, so no part can match half the contract's names.
        real_dissect = saved["dissect"]

        def blind(path, field_re):
            d = real_dissect(path, field_re)
            d["sections"] = {"zzz-" + k: v for k, v in d["sections"].items()}
            return d

        probe.dissect = blind
        rc, _, err = run([])
        row("F", "fires", "no part matches half the required section names", rc, err,
            "section matcher is broken")
        restore()

        probe.update_profile = lambda path: {"p90": 0, "median": 0, "growth_commits": 0}
        rc, _, err = run([])
        row("G", "fires", "not one part has a measured update quantum", rc, err,
            "git walk is broken")
        restore()

        def unevidenced(path, field_re):
            d = real_dissect(path, field_re)
            d["evidence_field_bytes"] = 0
            d["evidence_log_bytes"] = 0
            return d

        probe.dissect = unevidenced
        rc, _, err = run([])
        row("H", "fires", "the evidence extractor reports zero bytes everywhere", rc, err,
            "extractor is broken")
        restore()
    finally:
        restore()

    # --- I–K. near misses that must stay SILENT -------------------------------------
    rc, _, _ = run(["--target", "1"])
    row("I", "silent", "every part over target — a finding, never a floor", rc)
    rc, _, _ = run(["--ceiling", "10"])
    row("J", "silent", "every part past its ceiling — still instrument health", rc)
    rc, _, _ = run(["--top", "1"])
    row("K", "silent", "a one-row report", rc)
    rc, _, _ = run(["--seal-set", "terminal"])
    row("L", "usage", "an argument this probe does not take", rc)

    # --- M–P. the identity rows: three products must agree with a fourth -------------
    parts_seen = base["parts"]
    assert_eq("M", base["aggregate_bytes"],
              sum(base["by_section"].values()) + base["accretion_bytes"]
              + base["preamble_bytes"],
              "required + accretion + title == the measured aggregate")
    assert_eq("N", base["aggregate_bytes"], sum(p["bytes"] for p in parts_seen),
              "the per-part bytes sum to the aggregate")
    assert_eq("O", 0, sum(1 for p in parts_seen if p["evidence"] > p["bytes"]),
              "no part's evidence floor exceeds the part itself")
    assert_eq("P", base["evidence_bytes"], sum(p["evidence"] for p in parts_seen),
              "the collection evidence total is the sum of its parts")

    # --- Q. the widest content line, recomputed by an independent scan ---------------
    widest = 0
    for p in parts_seen:
        with open(os.path.join(ROOT, p["path"]), "rb") as fh:
            for raw in fh:
                widest = max(widest, len(raw.rstrip(b"\n").rstrip(b"\r")))
    reported = max(int(p["worst_line"]["bytes"]) for p in parts_seen)
    assert_eq("Q", widest, reported,
              "the widest content line reproduces against a raw re-scan")

    # --- R–T. the sweeps: a leg reporting a constant fails these ---------------------
    low = snapshot(["--target", "1"])["parts_over_target"]
    high = snapshot(["--target", "99999999"])["parts_over_target"]
    assert_eq("R", (len(parts_seen), 0), (low, high),
              "--target reaches both endpoints: every part over, then none")
    mid = [snapshot(["--target", str(t)])["parts_over_target"]
           for t in (10_000, 50_000, 200_000)]
    assert_eq("S", True, mid == sorted(mid, reverse=True) and len(set(mid)) > 1,
              f"--target moves parts_over_target monotonically down {mid}")
    bump = 100_000
    moved = snapshot(["--ceiling", str(base["ceiling_bytes"] + bump)])["parts"]
    deltas = {p["headroom"] - q["headroom"] for p, q in zip(moved, parts_seen)}
    assert_eq("T", {bump}, deltas,
              "--ceiling moves every part's headroom by exactly the swept delta")

    # --- U1-U9. the ROLLOVER leg (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION.16b3a, `0062`) ---
    # U1-U3 sweep the declared trigger, so a leg that returned a constant fails them. U4-U7
    # break the DECLARATION the leg reads, because a threshold typed into the probe would make
    # the registry block documentation nothing reads. U8 deletes the seal and U9
    # supplies both clean and changed sealed histories to the report.
    forward = [p for p in parts_seen if p["txns"] is not None]
    low = snapshot(["--trigger", "0"])["parts_rollover_required"]
    high = snapshot(["--trigger", "1e9"])["parts_rollover_required"]
    assert_eq("U1", 0, low, "--trigger 0 triggers nothing: no part has negative headroom")
    assert_eq("U2", len(forward), high,
              "--trigger 1e9 triggers every part that still has a forward quantum")
    climb = [snapshot(["--trigger", str(t)])["parts_rollover_required"]
             for t in (1, 5, 20, 100)]
    assert_eq("U3", True, climb == sorted(climb) and len(set(climb)) > 1,
              f"--trigger moves parts_rollover_required monotonically up {climb}")

    real_record = probe.registry_record

    def record_with(**overrides):
        """The real registry record with its rollover block edited — rung R1, no file."""
        def reader():
            rec = json.loads(json.dumps(real_record()))
            roll = rec["limits"]["per_part"].get("rollover")
            if overrides.get("_drop"):
                rec["limits"]["per_part"].pop("rollover", None)
            else:
                roll.update({k: v for k, v in overrides.items() if not k.startswith("_")})
            return rec
        return reader

    try:
        probe.registry_record = record_with(_drop=True)
        rc, _, err = run([])
        row("U4", "fires", "the registry declares no per_part.rollover block", rc, err,
            "declares no per_part.rollover block")

        probe.registry_record = record_with(rollover_required_transactions=0)
        rc, _, err = run([])
        row("U5", "fires", "the trigger is declared at 0 transactions", rc, err,
            "disqualifies its own remedy")

        probe.registry_record = record_with(warning_transactions=1,
                                            rollover_required_transactions=1)
        rc, _, err = run([])
        row("U6", "fires", "the warning is not above the rollover threshold", rc, err,
            "must leave room for")

        probe.registry_record = record_with(axis="bytes")
        rc, _, err = run([])
        row("U7", "fires", "the declared axis is one this leg does not compute", rc, err,
            "cannot report a verdict on an axis")
    finally:
        probe.registry_record = real_record

    # U8 — DELETE THE SUBJECT. Make the seal declaration invisible and the parts it protects
    # must come straight back as rollover-required. This is what proves the reported zero
    # tracks the artefact rather than having gone dead; it is `control_task_collection_seal_
    # probe.py`'s row L4 applied to a seal instead of to an index.
    #
    # THE DELTA WAS PINNED AT `+1 / -1` AND WENT RED (`CLAIM-VERIFICATION-ADOPTION.1c`).
    # It encoded *"exactly one part is sealed"*, which was true when it was written and is
    # not now — a second tree has since been sealed, so the real move is 2 → 0 sealed and
    # 0 → 2 triggered, and the row reported `expect (2, 0) observe (1, 1)`. The measurement
    # was right; the assertion was a fact about the collection wearing the shape of a
    # property of the leg. Nor is the exact identity *"triggered rises by exactly the sealed
    # count"* the repair: it holds today only because both sealed parts happen to be over
    # the trigger, so re-pinning it would swap one coincidence for another.
    #
    # What the row exists to prove is the DIRECTION plus the landing, and both are stated
    # separately so a failure says which half broke: the neutering really removed every
    # seal, the freeze was load-bearing (strictly more parts trigger without it), and the
    # base state is non-vacuous (something was sealed at all).
    saved_seal_re = probe.SEAL_RE
    try:
        probe.SEAL_RE = re.compile(r"^- Status: `this-token-appears-in-no-member`", re.M)
        blind_seal = snapshot([])
    finally:
        probe.SEAL_RE = saved_seal_re
    assert_eq("U8", (True, True, True),
              (base["parts_sealed"] > 0,
               blind_seal["parts_sealed"] == 0,
               blind_seal["parts_rollover_required"] > base["parts_rollover_required"]),
              f"neuter the seal and the parts it freezes are triggered again: sealed "
              f"{base['parts_sealed']}→{blind_seal['parts_sealed']}, rollover-required "
              f"{base['parts_rollover_required']}→{blind_seal['parts_rollover_required']}")

    # U9 — drive the report with matched sealed states that differ only in post-seal writes.
    real_seal_state = probe.seal_state
    touching: list[str] = []

    def fixture_seal_state(path: str) -> dict:
        state = real_seal_state(path)
        if not state["sealed"]:
            return state
        return {**state, "post_seal_touches": len(touching), "touching": touching}

    try:
        probe.seal_state = fixture_seal_state
        clean_rc, out_clean, _ = run([])
        touching = ["deadbee01", "deadbee02", "deadbee03"]
        breach_rc, out_breach, _ = run([])
    finally:
        probe.seal_state = real_seal_state
    write_line = f"post-seal writes {len(touching)} — {' '.join(touching)}"
    assert_eq("U9", (True, True),
              (clean_rc == 0 and "BREACH:" not in out_clean,
               breach_rc == 0 and "BREACH:" in out_breach and write_line in out_breach),
              "a clean fixture has no notice and a changed fixture reports its exact commits")

    # --- V1-V10. the READ PATH leg (LIVE-DOCUMENT-SIZE-CONTAINMENT-ADOPTION-4.64, `0102`) ---
    # V1-V3 sweep the reference, so a leg returning a constant fails them. V4-V7 break the
    # DECLARATION the leg reads, and V6 is the INVERTED floor worth reading: a byte figure
    # written into the registry block is a FAILURE, because an environment fact copied into
    # a declaration is 0033's shadow and 0099 (c)'s two-quantities-one-number. V8-V10 are the
    # ones that separate this leg from "big files are bad": V8 proves a SEALED part over the
    # reference is outside the subject, V9 proves the required/warning split turns on the
    # eligible leaf ALONE, and V10 is the near-miss pair -- one byte either side of the bound.
    window = [p for p in parts_seen if p["in_window"]]
    with_leaf = [p for p in window if p["next_leaf"]]
    low = snapshot(["--read-limit", "1"])
    high = snapshot(["--read-limit", "999999999"])
    assert_eq("V1", (len(with_leaf), len(window) - len(with_leaf)),
              (low["parts_read_path_required"], low["parts_read_path_warning"]),
              "--read-limit 1 puts every live-window part over: required = those with an "
              "eligible leaf, warning = the rest")
    assert_eq("V2", (0, 0),
              (high["parts_read_path_required"], high["parts_read_path_warning"]),
              "--read-limit above every part triggers nothing at all")
    climb = [snapshot(["--read-limit", str(t)])["parts_read_path_required"]
             for t in (500_000, 300_000)]
    assert_eq("V3", True,
              climb == sorted(climb) and climb[-1] >= base["parts_read_path_required"],
              f"--read-limit moves parts_read_path_required monotonically up as it falls "
              f"{climb} (base {base['parts_read_path_required']})")

    def record_read_path(**overrides):
        """The real record with its read_path block edited -- rung R1, no file."""
        def reader():
            rec = json.loads(json.dumps(real_record()))
            pp = rec["limits"]["per_part"]
            if overrides.get("_drop"):
                pp.pop("read_path", None)
            else:
                pp["read_path"].update(
                    {k: v for k, v in overrides.items() if not k.startswith("_")})
            return rec
        return reader

    try:
        probe.registry_record = record_read_path(_drop=True)
        rc, _, err = run([])
        row("V4", "fires", "the registry declares no per_part.read_path block", rc, err,
            "declares no per_part.read_path block")

        probe.registry_record = record_read_path(axis="transactions")
        rc, _, err = run([])
        row("V5", "fires", "the declared read-path axis is one this leg does not compute",
            rc, err, "cannot report a verdict on an axis")

        probe.registry_record = record_read_path(reference_bytes=262144)
        rc, _, err = run([])
        row("V6", "fires", "the block copies the environment ceiling in as a NUMBER — the "
            "inverted floor", rc, err, "second quantity wearing one number")

        probe.registry_record = record_read_path(operation="partition_and_index")
        rc, _, err = run([])
        row("V7", "fires", "the read-path trigger names an operation the rollover does not",
            rc, err, "mints no second operation")

        # V12 -- THE `warning` TIER'S REMEDY, and it is a floor rather than a report because
        # that tier is the only one here whose remedy has no PRESENT subject: it authorizes
        # nothing today (`0062` §(a)'s *possible* — decision `0103`), so a reader given the
        # verdict and not the precondition will infer that a warning licenses the seal. The
        # blank string is deliberate rather than a second row: a key present and empty is the
        # near miss for a floor that tested presence alone.
        probe.registry_record = record_read_path(warning_precondition="   ")
        rc, _, err = run([])
        row("V12", "fires", "the read-path block declares no warning_precondition — the "
            "tier's remedy is unnamed", rc, err, "warning_precondition")
    finally:
        probe.registry_record = real_record

    # V8 -- THE SUBJECT IS NARROWER THAN SIZE, and this is the row that says so. Four parts
    # sit ABOVE the reference and are `sealed`; every one must report `—`, because a sealed
    # part left the live window and is read by lookup. A leg that had degenerated into a size
    # comparison would report them all.
    over = [p for p in parts_seen if p["bytes"] > base["read_limit_bytes"]]
    sealed_over = [p for p in over if p["seal"]["sealed"]]
    assert_eq("V8", (True, True, True),
              (len(sealed_over) > 0,
               all(p["read_verdict"] == "—" for p in sealed_over),
               all(not p["in_window"] for p in sealed_over)),
              f"{len(sealed_over)} of {len(over)} part(s) over the reference are sealed and "
              f"every one reports `—`: the subject is the live window, not size")

    # V9 -- DELETE THE SUBJECT'S SECOND LEG. With no part reporting an eligible leaf, every
    # read-path breach must fall back to `warning` and none may stay `ROLLOVER`: the split is
    # the eligible leaf and nothing else. `DOCTRINE_ENFORCEMENT.md` §9's delete-the-subject
    # test, applied to the half a size comparison cannot see.
    #
    # THE SUBJECT IS BUILT BY SWEEP, NOT BORROWED FROM TODAY'S TREE, AND THE FIRST VERSION OF
    # THIS ROW GOT THAT WRONG. It asserted `base["parts_read_path_required"] > 0` -- true when
    # written and false one commit later, because the leaf it was written for DISCHARGED the
    # only required part by performing the rollover. That is U8's lesson verbatim, three rows
    # up: *a fact about the collection wearing the shape of a property of the leg*. So the
    # base here is `--read-limit 1`, where every live-window part is over the reference by
    # construction, and V1 has already proved that split non-empty.
    real_next_leaf = probe.next_leaf
    try:
        probe.next_leaf = lambda _path: None
        blind_leaf = snapshot(["--read-limit", "1"])
    finally:
        probe.next_leaf = real_next_leaf
    assert_eq("V9", (0, len(window)),
              (blind_leaf["parts_read_path_required"],
               blind_leaf["parts_read_path_warning"]),
              f"blind the eligible-leaf leg under --read-limit 1 and all {len(window)} "
              f"live-window part(s) fall to warning: required "
              f"{low['parts_read_path_required']}→{blind_leaf['parts_read_path_required']}, "
              f"warning {low['parts_read_path_warning']}→"
              f"{blind_leaf['parts_read_path_warning']}")

    # V10 -- THE NEAR MISS, which is the half that matters more, on BOTH tiers. Set the
    # reference to exactly a part's bytes and the leg must be SILENT on it (`ok` is not a
    # breach at equality); one byte lower and it must fire. A leg that fired on `>=`, or that
    # had frozen its verdict, fails one of the two.
    #
    # THE CARRIER IS CHOSEN BY THE PROPERTY UNDER TEST, NOT BY SIZE, AND THAT IS THE OTHER
    # HALF OF V9's CORRECTION. The first version took the largest live-window part and
    # asserted it fires as `ROLLOVER`; one commit later the largest such part was one with no
    # eligible leaf, which correctly fires as `warning`, and the row failed for being a fact
    # about which member happened to be biggest. Each tier now names its own carrier and
    # FLOORS when the tree has none, so a vacuous pass is impossible.
    with_leaf_w = [p for p in window if p["next_leaf"]]
    without_leaf = [p for p in window if not p["next_leaf"]]
    for rid, pool, want in (("V10", with_leaf_w, "ROLLOVER"),
                            ("V11", without_leaf, "warning")):
        if not pool:
            assert_eq(rid, "a carrier", "none",
                      f"FLOOR: no live-window part {'with' if want == 'ROLLOVER' else 'without'}"
                      " an eligible leaf — the near miss for this tier cannot be tested")
            continue
        carrier = max(pool, key=lambda p: p["bytes"])
        at = snapshot(["--read-limit", str(carrier["bytes"])])
        below = snapshot(["--read-limit", str(carrier["bytes"] - 1)])
        at_v = next(p["read_verdict"] for p in at["parts"] if p["tree"] == carrier["tree"])
        below_v = next(p["read_verdict"] for p in below["parts"]
                       if p["tree"] == carrier["tree"])
        assert_eq(rid, ("ok", want), (at_v, below_v),
                  f"one byte either side of the bound on {carrier['tree']} "
                  f"({carrier['bytes']:,} B, {'has' if want == 'ROLLOVER' else 'has no'} "
                  f"eligible leaf): silent AT it, fires BELOW it as `{want}`")

    # V13 -- THE PRECONDITION IS PRINTED EXACTLY WHEN THE TIER HAS A MEMBER, and the SILENT
    # half is the one that matters: a declaration printed unconditionally is a banner, and a
    # reader learns nothing from a banner. Swept at rung R1 with no file touched -- above
    # every part (tier empty, must be absent) and at 1 byte (every live-window part over the
    # reference, so the tier is exactly the parts with no eligible leaf, must be present).
    _, out_hi, _ = run(["--read-limit", "999999999"])
    _, out_lo, _ = run(["--read-limit", "1"])
    assert_eq("V13", (False, True),
              ("PRECONDITION" in out_hi, "PRECONDITION" in out_lo),
              f"the warning tier's precondition is printed only when the tier has a member: "
              f"absent at --read-limit 999999999 (warning {high['parts_read_path_warning']}), "
              f"present at --read-limit 1 (warning {low['parts_read_path_warning']})")

    print()
    print(f"{len(ROWS)} row(s), {len(FAILED)} failed"
          + (f": {', '.join(FAILED)}" if FAILED else ""))
    return 1 if FAILED else 0


if __name__ == "__main__":
    sys.exit(main())
