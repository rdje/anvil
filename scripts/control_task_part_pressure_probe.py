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
moving `--ceiling` must move headroom by exactly the same delta on every part. A leg
reporting a constant passes neither.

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
    # the registry block documentation nothing reads. U8-U9 are the ones to read: U8 deletes
    # the subject (DOCTRINE_ENFORCEMENT.md §9) and U9 fabricates the post-seal write the seal
    # leg reports 0 of, which is 0 BY CONSTRUCTION in the commit that performs a seal.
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

    # U9 — the post-seal-write leg, on a FABRICATED touch. It reads 0 by construction in the
    # sealing commit itself, so a control that only observed the real tree would prove nothing.
    real_seal_state = probe.seal_state
    _, out_clean, _ = run([])

    def written_since(path: str) -> dict:
        state = real_seal_state(path)
        if not state["sealed"]:
            return state
        return {**state, "post_seal_touches": 3,
                "touching": ["deadbee01", "deadbee02", "deadbee03"]}

    try:
        probe.seal_state = written_since
        _, out_breach, _ = run([])
    finally:
        probe.seal_state = real_seal_state
    assert_eq("U9", (True, False),
              ("BREACH:" in out_breach, "BREACH:" in out_clean),
              "a fabricated post-seal write is REPORTED; the real tree is silent")

    print()
    print(f"{len(ROWS)} row(s), {len(FAILED)} failed"
          + (f": {', '.join(FAILED)}" if FAILED else ""))
    return 1 if FAILED else 0


if __name__ == "__main__":
    sys.exit(main())
