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

`--spread` IS A FOURTH MODE AND NOT A FOURTH LEG. It answers the question
`REVERIFY-EXECUTABILITY.12`'s acceptance forces before the class may be called closed —
*did this card's figure spread?* — because `.4c1` asked it with **one grep** and concluded
*"neither `book/src` nor `USER_GUIDE` carries it"*, which was false in both files. A count
copied out of this card is a shadow of the card's fact (`0033`), so the mode that finds the
copies belongs with the authority rather than in a catalogue member of its own.

It prints a PARTITION and never a bare total, because the partition is what decides who may
repair a site: `live` is repairable prose, `history` is layer-B/C the `0039` non-license
leaves raw, and `source` is a **code** change that needs its own owning leaf. A sub-tally
under a right headline is invisible, so the producer emits it rather than a reader counting.

FOUR OUTCOMES, NEVER TWO, so *the subject failed* and *the instrument could not look* stay
apart: `0` every leg held; `1` a leg's claim is false; `2` the instrument could not run —
no release binary, or a dump that is not JSON. `--self-test` exercises the floors.
`--spread` reports a population, so it exits `0` on a stale site and `2` only when the
instrument itself could not look.

Usage:
    python3 scripts/reverify_knob_presets.py
    python3 scripts/reverify_knob_presets.py --spread
    python3 scripts/reverify_knob_presets.py --self-test
"""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
BIN = os.path.join(ROOT, "target", "release", "anvil")
PROFILE = "structured-emission-max"
SHARED_EMIT_PROB = 0.25
SHARED_SELECTOR_PROB = 0.35
# Not a shared probability: the preset refuses a constant selector outright (`TRUST-HARDENING.41`).
REFUSES_CONSTANT_SELECTOR = "dynamic_decision_operand_prob"

EXIT_OK, EXIT_FALSE, EXIT_CANNOT_RUN = 0, 1, 2

# The phrase every copy of this card's figure is built around. It is the whole corpus
# predicate: narrow enough that the population is hand-checkable, and it is the wording
# `src/config.rs` itself uses, so a site cannot drift out of the census by paraphrase
# without also drifting away from the source it mirrors.
SPREAD_PHRASE = "non-version-gated"

NUMBER_WORDS = {
    "one": 1, "two": 2, "three": 3, "four": 4, "five": 5, "six": 6, "seven": 7,
    "eight": 8, "nine": 9, "ten": 10, "eleven": 11, "twelve": 12,
}

# Which surface a site sits on decides who may repair it, so the census partitions rather
# than totalling. `history` is layer B/C, left raw by `0039` non-license 1; `source` is a
# code change and needs a task-tree leaf of its own before an edit.
HISTORY_PREFIXES = ("docs/tasks/", "docs/decisions/", "docs/evidence/", "docs/archive/")
HISTORY_FILES = ("DEVELOPMENT_NOTES.md",)
SOURCE_PREFIXES = ("src/", "tests/", "examples/", "build.rs")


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


def layer_of(path: str) -> str:
    """`live` · `history` · `source` — which repair rule governs a site."""
    if path.startswith(SOURCE_PREFIXES):
        return "source"
    if path.startswith(HISTORY_PREFIXES) or path in HISTORY_FILES:
        return "history"
    return "live"


def count_before(prefix: str) -> tuple[str, object]:
    """Classify the count a site publishes for the phrase that follows `prefix`.

    Returns `(verdict_token, value)` where the token is `LITERAL` (a number the census
    can compare), `DERIVED` (a symbol — `ALL_EMIT_SURFACES`, a format placeholder — which
    cannot go stale and is therefore the shape to prefer) or `NONE` (the site names no
    count at all, e.g. *"every non-version-gated surface"*).

    Only the two tokens immediately before the phrase are considered. Reaching further
    would let an unrelated number elsewhere on the line be attributed to this claim, which
    is the over-count that makes a census's own figure untrustworthy.
    """
    # Emphasis and code spans are stripped so `**nine**` reads as `nine`. An underscore is
    # NOT stripped: it is the interior of every identifier a DERIVED site names, and
    # removing it turned `ALL_EMIT_SURFACES` into a token that matched nothing.
    words = re.sub(r"[*`]", "", prefix).split()
    for token in reversed(words[-2:]):
        bare = token.strip("{}()[],.:;\"'")
        if bare.lower() in NUMBER_WORDS:
            return "LITERAL", NUMBER_WORDS[bare.lower()]
        if bare.isdigit():
            return "LITERAL", int(bare)
        if bare and (bare.isupper() or token.startswith("{")) and any(c.isalpha() for c in bare):
            return "DERIVED", bare
    return "NONE", None


def tracked_files() -> list[str]:
    r = subprocess.run(["git", "-C", ROOT, "ls-files"], capture_output=True, text=True)
    if r.returncode != 0:
        raise SystemExit("knob-presets: CANNOT RUN: git ls-files failed — not a clone?")
    return r.stdout.splitlines()


def spread() -> int:
    """Every site publishing a count for the phrase, joined against the binary."""
    moved = raised()
    truth = len([k for k, v in moved.items()
                 if k.endswith("_emit_prob") and v == SHARED_EMIT_PROB])
    if truth == 0:
        raise SystemExit("knob-presets: CANNOT RUN: the derived count is 0 — the diff "
                         "matched nothing, so there is nothing to join a site against.")

    sites: list[tuple[str, int, str, str, object, str]] = []
    for path in tracked_files():
        full = os.path.join(ROOT, path)
        try:
            with open(full, "r", encoding="utf-8") as fh:
                lines = fh.read().splitlines()
        except (OSError, UnicodeDecodeError):
            continue
        for n, line in enumerate(lines, 1):
            idx = line.lower().find(SPREAD_PHRASE)
            if idx < 0:
                continue
            kind, value = count_before(line[:idx])
            if kind == "LITERAL":
                verdict = "AGREES" if value == truth else "STALE"
            else:
                verdict = kind  # DERIVED | NONE
            sites.append((path, n, layer_of(path), verdict, value, line.strip()))

    # THE FLOOR. An empty corpus reports a comfortable zero STALE, and a zero with a zero
    # denominator is the failure `0055` (c) names — so the denominator is asserted, not
    # assumed, and a census that matched nothing is an instrument fault rather than a
    # clean bill of health.
    if not sites:
        raise SystemExit(f"knob-presets: CANNOT RUN: no site carries {SPREAD_PHRASE!r} — "
                         "the corpus predicate matched nothing, which is an instrument "
                         "fault and not a clean repository.")

    print(f"spread: derived non-version-gated count = {truth} (through the binary)")
    print(f"spread: {len(sites)} site(s) carry {SPREAD_PHRASE!r}")
    # THE OBSERVER EFFECT, STATED RATHER THAN EXCLUDED. This file names the phrase it
    # searches for, so adding the mode moved the population 47 -> 50 in the same commit
    # that first measured it. Self-exemption is the shape this repository refuses, so the
    # instrument stays inside its own corpus and reports its own weight instead; S10 holds
    # the property that makes that harmless — none of these lines publishes a count.
    own = sum(1 for s in sites if s[0] == "scripts/reverify_knob_presets.py")
    print(f"spread: {own} of them are this instrument's own text — it names the phrase it "
          "searches for, so it counts itself rather than claiming an exemption")
    for layer in ("live", "history", "source"):
        rows = [s for s in sites if s[2] == layer]
        tally = {v: sum(1 for s in rows if s[3] == v)
                 for v in ("STALE", "AGREES", "DERIVED", "NONE")}
        print(f"  {layer:8s} {len(rows):3d}  "
              + " ".join(f"{k} {v}" for k, v in tally.items()))
    print("spread: every STALE site, by layer — `live` is this leaf's to repair, "
          "`history` stays raw (0039 non-license 1), `source` needs a code-owning leaf:")
    stale = [s for s in sites if s[3] == "STALE"]
    for path, n, layer, _, value, text in stale:
        print(f"  STALE  {layer:8s} {path}:{n}  says {value}, derived {truth}")
        print(f"         {text[:150]}")
    if not stale:
        print("  (none)")
    # STALE IS NOT A WORKLIST, AND live STALE CANNOT REACH ZERO BY CONSTRUCTION. The census
    # reads a line, so it cannot tell a live claim from a QUOTATION of a corrected one —
    # and `0056` requires every claim rewrite to quote the wording it replaced, so each
    # repair MINTS a permanent STALE site. A dated attribution (*".2 set all eight"*) is the
    # same shape and is correct as history. Read the rows; do not drive the number down,
    # because the only way to reach zero is to delete the non-silence the doctrine demands.
    print("spread: a STALE row is a READING, never a worklist — a quotation of a corrected "
          "claim and a dated attribution both land here, and `0056` mints one per repair.")
    return EXIT_OK


def main() -> int:
    if "--self-test" in sys.argv:
        return self_test()
    if "--spread" in sys.argv:
        return spread()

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

    refuses = moved.get(REFUSES_CONSTANT_SELECTOR) == 1.0
    print(f"leg1 raised={len(moved)} "
          f"emit_prob-at-{SHARED_EMIT_PROB}={len(emit)} "
          f"selector-at-{SHARED_SELECTOR_PROB}={len(selector)} "
          f"refuses-constant-selector={refuses}")
    print("leg1 emit: " + " ".join(emit))
    unclassified = len(moved) - len(emit) - len(selector) - int(refuses)
    if unclassified:
        print(f"leg1 NOTE: {unclassified} raised knob(s) are none of these "
              "— read them, the preset's shape has changed")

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

    # S6–S9 — the `--spread` extractor, on CONSTRUCTED strings (`0047` rung R1: built
    # from nothing, so there is no `match` step that can silently no-op).
    row("S6 a spelled count and a digit both read as LITERAL",
        count_before("sets all EIGHT ") == ("LITERAL", 8)
        and count_before("the 9 ") == ("LITERAL", 9)
        and count_before("with all **nine** ") == ("LITERAL", 9))

    # S7 — THE ROW THAT SEPARATES A CENSUS FROM A GREP. A site naming a symbol cannot go
    # stale, and one naming no count is not a claim at all; folding either into LITERAL
    # would manufacture findings out of the two shapes this card should be moving toward.
    row("S7 a symbol is DERIVED and a countless phrase is NONE",
        count_before("proved all {ALL_EMIT_SURFACES} ") == ("DERIVED", "ALL_EMIT_SURFACES")
        and count_before("fact: **every** ")[0] == "NONE"
        and count_before("The shared probability every ")[0] == "NONE")

    # S8 — the window is TWO tokens. A number further back on the line belongs to some
    # other claim, and attributing it here is the over-count that would make the census's
    # own figure worth less than the grep it replaces.
    row("S8 a number three tokens back is NOT attributed to this claim",
        count_before("the 4 curated presets raise every ")[0] == "NONE")

    # S9 — the layer partition is what decides who may repair a site, so a wrong split is
    # a wrong worklist rather than a cosmetic one.
    row("S9 the layer partition routes live / history / source apart",
        layer_of("USER_GUIDE.md") == "live"
        and layer_of("book/src/knobs.md") == "live"
        and layer_of("docs/tasks/T.md") == "history"
        and layer_of("DEVELOPMENT_NOTES.md") == "history"
        and layer_of("src/config.rs") == "source"
        and layer_of("tests/pipeline.rs") == "source")

    # S10 — the instrument counts ITSELF, so the property that keeps that harmless has to
    # be asserted rather than assumed: none of its own lines may publish a literal count.
    # The day one does, this file becomes a claim about the product that can go stale, and
    # this row fires before the census starts reporting its own prose as a finding.
    own_lines = [ln for ln in open(os.path.abspath(__file__), encoding="utf-8")
                 .read().splitlines() if SPREAD_PHRASE in ln.lower()]
    row("S10 the instrument's own lines publish no literal count",
        bool(own_lines) and all(
            count_before(ln.lower()[:ln.lower().find(SPREAD_PHRASE)])[0] != "LITERAL"
            for ln in own_lines),
        f"{len(own_lines)} self-line(s)")

    # S11 — every knob the preset moves is one of the three kinds leg 1 reports, so its NOTE
    # stays silent on the real preset and means something when it speaks.
    selectors = [k for k, v in moved.items() if k.endswith("_mux_prob") and v == SHARED_SELECTOR_PROB]
    row("S11 the preset refuses a constant selector and moves nothing unclassified",
        moved.get(REFUSES_CONSTANT_SELECTOR) == 1.0
        and len(emit) + len(selectors) + 1 == len(moved),
        f"{len(emit)} emit, {len(selectors)} selector, {len(moved)} moved")

    print(f"knob-presets --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_CANNOT_RUN


if __name__ == "__main__":
    sys.exit(main())
