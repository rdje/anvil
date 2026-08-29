#!/usr/bin/env python3
"""The producer for `docs/knowledge/knob-presets-and-cli-flags.md` — three legs, derived.

WHY THIS IS A FILE AND NOT A `reverify:` LINE. That card's field carried its claims as
**prose inside the command region**, so a reader pasting it got a bash syntax error at the
first parenthesis and nothing ran (`REVERIFY-EXECUTABILITY.4c`). Making the three claims
executable takes three legs and two `--dump-config` invocations, which does not fit legibly
on one YAML line and would breach the 2,048 B per-part `max_line_bytes` ceiling
`knowledge-cards` carries. `REVERIFY-EXECUTABILITY`'s `.4` batch rule names this escape:
*a proof that does not fit legibly on a YAML line becomes `scripts/reverify_<id>`.*

EVERY FIGURE IS DERIVED THROUGH THE BINARY, NEVER COPIED — `scripts/hunt_sweep.py`'s rule,
and the reason it matters here is that this card's published figure had already gone stale.
The preset's membership is read by **diffing** `--dump-config` at the default against
`--dump-config --profile structured-emission-max`, so a surface joining or leaving the
preset moves the number without anyone remembering to.

  * leg 1 — what `structured-emission-max` actually raises, and to what.
  * leg 2 — an unknown `--profile` is REJECTED and the error names the real presets.
  * leg 3 — an explicit flag beats the preset (the resolution order this card documents).

FOUR OUTCOMES, NEVER TWO, so *the subject failed* and *the instrument could not look* stay
apart: `0` every leg held; `1` a leg's claim is false; `2` the instrument could not run —
no release binary, or a dump that is not JSON. `--self-test` exercises the floors.

Usage:
    python3 scripts/reverify_knob_presets.py
    python3 scripts/reverify_knob_presets.py --self-test
"""

from __future__ import annotations

import json
import os
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
BIN = os.path.join(ROOT, "target", "release", "anvil")
PROFILE = "structured-emission-max"
SHARED_EMIT_PROB = 0.25
SHARED_SELECTOR_PROB = 0.35

EXIT_OK, EXIT_FALSE, EXIT_CANNOT_RUN = 0, 1, 2


def dump(args: list[str]) -> dict:
    """`--dump-config` as a dict. Refuses rather than guessing when it cannot run."""
    if not os.access(BIN, os.X_OK):
        raise SystemExit(f"knob-presets: CANNOT RUN: no release binary at {BIN} — "
                         "run `cargo build --release` first. This is exit 2 and NOT a "
                         "failed claim.")
    r = subprocess.run([BIN, *args, "--dump-config"], capture_output=True, text=True)
    if r.returncode != 0:
        raise SystemExit(f"knob-presets: CANNOT RUN: {' '.join(args)} exited "
                         f"{r.returncode}: {r.stderr.strip()[:200]}")
    try:
        return json.loads(r.stdout)
    except json.JSONDecodeError as exc:
        raise SystemExit(f"knob-presets: CANNOT RUN: --dump-config is not JSON: {exc}")


def leaves(node: dict) -> dict:
    """Every scalar knob keyed by its own name, flattened out of the nested `Config`."""
    out: dict = {}
    for key, value in node.items():
        if isinstance(value, dict):
            out.update(leaves(value))
        else:
            out[key] = value
    return out


def raised() -> dict:
    """The knobs `--profile <PROFILE>` moves off the default, and their preset values."""
    base, preset = leaves(dump([])), leaves(dump(["--profile", PROFILE]))
    return {k: v for k, v in preset.items() if base.get(k) != v}


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()

    bad = 0
    moved = raised()
    emit = sorted(k for k, v in moved.items()
                  if k.endswith("_emit_prob") and v == SHARED_EMIT_PROB)
    selector = sorted(k for k, v in moved.items()
                      if k.endswith("_mux_prob") and v == SHARED_SELECTOR_PROB)

    # THE FLOOR. An empty diff means the dump, the flattener or the profile flag broke, and
    # a zero reported as a finding is the failure `0055` §(c) names: a comfortable number
    # from a predicate that matched nothing.
    if not moved:
        raise SystemExit("knob-presets: CANNOT RUN: the profile raised NOTHING — the diff "
                         "matched nothing, which is an instrument fault and not a claim.")

    print(f"leg1 raised={len(moved)} "
          f"emit_prob-at-{SHARED_EMIT_PROB}={len(emit)} "
          f"selector-at-{SHARED_SELECTOR_PROB}={len(selector)}")
    print("leg1 emit: " + " ".join(emit))
    if len(emit) + len(selector) != len(moved):
        print(f"leg1 NOTE: {len(moved) - len(emit) - len(selector)} raised knob(s) are "
              "neither — read them, the preset's shape has changed")

    # leg 2 — an unknown profile is rejected, and the error names the real ones.
    r = subprocess.run([BIN, "--profile", "no-such-profile", "--dump-config"],
                       capture_output=True, text=True)
    listed = [p for p in ("arithmetic-heavy", "deep-hierarchy", PROFILE, "sv2023-upopts")
              if p in r.stderr + r.stdout]
    if r.returncode == 0:
        print("leg2 BREACH: an unknown profile was ACCEPTED")
        bad += 1
    else:
        print(f"leg2 ok: unknown profile rejected (exit {r.returncode}), "
              f"error names {len(listed)} preset(s)")
        if not listed:
            print("leg2 BREACH: the error names no preset, so it cannot guide a reader")
            bad += 1

    # leg 3 — an explicit flag beats the preset.
    override = leaves(dump(["--profile", PROFILE, "--function-emit-prob", "1.0"]))
    got = override.get("function_emit_prob")
    if got == 1.0:
        print("leg3 ok: an explicit --function-emit-prob 1.0 overrides the preset")
    else:
        print(f"leg3 BREACH: function_emit_prob is {got}, not 1.0 — the resolution order "
              "this card documents no longer holds")
        bad += 1

    return EXIT_OK if bad == 0 else EXIT_FALSE


def self_test() -> int:
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:62s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    row("S1 the flattener reaches a nested leaf",
        leaves({"a": {"b": {"c": 1}}, "d": 2}) == {"c": 1, "d": 2})

    # S2 — the flattener is NOT constant: an empty config must flatten to nothing, so a
    # `raised()` that reports a healthy count can never be reading a hard-coded set.
    row("S2 an empty config flattens to nothing (the flattener is not constant)",
        leaves({}) == {})

    moved = raised()
    row("S3 the live preset raises something (the leg-1 floor is reached)",
        bool(moved), f"{len(moved)} knob(s)")

    # S4 — THE ROW THAT MATTERS. The count is DERIVED, so it must follow the binary rather
    # than a literal here: every raised `*_emit_prob` sits at the ONE shared probability.
    emit = {k: v for k, v in moved.items() if k.endswith("_emit_prob")}
    row("S4 every raised emit knob sits at the ONE shared probability",
        bool(emit) and set(emit.values()) == {SHARED_EMIT_PROB},
        f"{len(emit)} knob(s) at {sorted(set(emit.values()))}")

    row("S5 an unknown profile is rejected",
        subprocess.run([BIN, "--profile", "no-such-profile", "--dump-config"],
                       capture_output=True, text=True).returncode != 0)

    print(f"knob-presets --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_CANNOT_RUN


if __name__ == "__main__":
    sys.exit(main())
