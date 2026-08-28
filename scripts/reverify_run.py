#!/usr/bin/env python3
"""**Execute a `reverify:` exactly as a reader pastes it** — the leg `.6c` cannot claim.

WHY THIS EXISTS. `REVERIFY-EXECUTABILITY.6c` has to repair 67 fields, and its acceptance
says a rewrite that does not **run** the repaired field is not a repair. `.5c` and `.6b`
did that by hand for two fields each; at 67 the hand-paste is itself the risk. Extracting
a YAML scalar by eye means re-performing `strip_outer_quotes` 67 times, and `.4`'s whole
finding is that these fields are **not reliably pasteable** — so a hand transcription
cannot distinguish *"the field is broken"* from *"I copied it wrong"*.

THE READER IS THE SPECIFICATION, NOT A YAML PARSER. This runs the field through the ONE
transformation every consumer in this repository performs — `strip_outer_quotes` from
`scripts/reverify_field.py`, the shared primitive, imported rather than re-implemented
(one mechanism, never two). A `\\"` therefore reaches `bash` as a literal backslash-quote,
which is `.1`'s finding reproduced rather than papered over.

IT MEASURES THE DEFECT `.6` NAMES, and row `S3` is where that is proved:
`false   # Then: true` reports **1** and `true   # Then: false` reports **0**, because the
shell reaches neither trailing leg. An instrument that "helpfully" split the field on `#`
and ran both halves would report the repair already done everywhere.

**NOT A GATE, AND NOT A SWEEP.** It is registered in no driver, nothing runs it
automatically, and it **refuses a bare invocation**: every card it executes has to be named,
by path or through `--cards-from`. `scripts/reverify_paste_fidelity_census.py`'s header says
executing the corpus is `REVERIFY-EXECUTABILITY.3`'s open question and must not become a
gate without `.3` ruling first — `.3` decides whether anything **watches** the class; this
decides nothing, it only lets `.6c`'s own acceptance be met on demand.

FOUR OUTCOMES, NEVER TWO — the local idiom of `scripts/hygiene.sh` and
`scripts/book_gate.sh`, and for the same reason: a two-valued exit cannot separate *the
subject failed* from *the instrument could not look*.

  * `0` — every named field ran and exited 0.
  * `1` — the instrument ran; at least one field exited nonzero, timed out, or carries no
    `reverify:` at all.
  * `2` — the instrument could not run: an unreadable card, or no `bash`.
  * `9` — NO-RUN: no card was named, so **no experiment was requested**. This is
    `0047`'s verdict — *neither pass nor fail* — and it is deliberately NOT a `2`.
    A refusal is not an inability, and the difference is load-bearing here rather than
    pedantic: `scripts/sweep_controls.py` classifies every tracked `reverify_*` file as a
    `probe` and runs it **bare**, so a `2` would report this instrument as BROKEN in a
    surface-health sweep for doing exactly what its `.3` boundary requires. Measured at
    `REVERIFY-EXECUTABILITY.6c4`, where it did.

Output is redirected by construction. `.6c`'s acceptance records that both fields `.5c`
re-ran needed their output redirected to stay readable; here every field's combined
stdout+stderr goes to a log under `.cache/scratch/` (`0031`, repo-relative, on the
repository volume) and only a bounded tail is printed.

Usage:
    python3 scripts/reverify_run.py docs/decisions/0113-*.md [more.md ...]
    python3 scripts/reverify_run.py --cards-from .cache/scratch/worklist.txt
    python3 scripts/reverify_run.py --self-test
"""

from __future__ import annotations

import argparse
import contextlib
import io
import os
import re
import shutil
import subprocess
import sys

from reverify_field import FRONT_MATTER_RE, field, strip_outer_quotes

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
LOG_REL = os.path.join(".cache", "scratch", "reverify-run")

EXIT_OK = 0
EXIT_FIELD_FAILED = 1
EXIT_CANNOT_RUN = 2
EXIT_NO_RUN = 9

DEFAULT_TIMEOUT = 600
TAIL_LINES = 8


def pasted_text(card: str) -> str | None:
    """What a reader who opens `card` and copies its `reverify:` actually holds.

    `None` when the card carries no such field — which is a fact about the card and is
    reported, never silently skipped.
    """
    with open(os.path.join(ROOT, card), encoding="utf-8") as fh:
        m = FRONT_MATTER_RE.match(fh.read())
    if not m:
        return None
    rv = field(m.group(1), "reverify")
    return strip_outer_quotes(rv) if rv else None


def slug(card: str) -> str:
    return re.sub(r"[^A-Za-z0-9]+", "-", card).strip("-")


def run_text(text: str, timeout: int, log_path: str | None) -> tuple[int | None, str]:
    """Run `text` under `bash -c` from the repository root. Returns (status, output).

    A `None` status means the run exceeded `timeout` — reported as its own outcome, because
    a field that hangs is not a field that passed.
    """
    try:
        p = subprocess.run(["bash", "-c", text], cwd=ROOT, capture_output=True,
                           text=True, timeout=timeout)
        out, status = p.stdout + p.stderr, p.returncode
    except subprocess.TimeoutExpired as e:
        out = (e.stdout or "") + (e.stderr or "") if isinstance(e.stdout, str) else ""
        status = None
    if log_path:
        os.makedirs(os.path.dirname(log_path), exist_ok=True)
        with open(log_path, "w", encoding="utf-8") as fh:
            fh.write(out)
    return status, out


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(add_help=True)
    ap.add_argument("cards", nargs="*")
    ap.add_argument("--cards-from", metavar="FILE",
                    help="a file of card paths, one per line; blanks and #-comments ignored")
    ap.add_argument("--timeout", type=int, default=DEFAULT_TIMEOUT)
    ap.add_argument("--print-only", action="store_true",
                    help="print the pasted text of each field and run nothing")
    args = ap.parse_args(argv)

    if not shutil.which("bash"):
        print("reverify-run: CANNOT RUN: no bash on PATH", file=sys.stderr)
        return EXIT_CANNOT_RUN

    cards = list(args.cards)
    if args.cards_from:
        try:
            with open(args.cards_from, encoding="utf-8") as fh:
                cards += [ln.strip() for ln in fh
                          if ln.strip() and not ln.lstrip().startswith("#")]
        except OSError as e:
            print(f"reverify-run: CANNOT RUN: {e}", file=sys.stderr)
            return EXIT_CANNOT_RUN

    # THE REFUSAL IS THE `.3` BOUNDARY, not an ergonomic choice. With no card named there is
    # exactly one thing this could mean — sweep the corpus — and that is the question `.3`
    # is reserved for.
    if not cards:
        print("reverify-run: NO-RUN: no card named, so no experiment was requested. This "
              "instrument never selects its own subjects: a corpus-wide execution is "
              "REVERIFY-EXECUTABILITY.3's open question, not this file's. Name a card, or "
              "pass --cards-from FILE.", file=sys.stderr)
        return EXIT_NO_RUN

    seen, ordered = set(), []
    for c in cards:
        c = os.path.relpath(os.path.abspath(c), ROOT) if os.path.isabs(c) else c
        if c not in seen:
            seen.add(c)
            ordered.append(c)

    failed = 0
    for card in ordered:
        try:
            text = pasted_text(card)
        except OSError as e:
            print(f"reverify-run: CANNOT RUN: {card}: {e}", file=sys.stderr)
            return EXIT_CANNOT_RUN
        if text is None:
            print(f"  NO-FIELD  {card}   (no reverify: to run)")
            failed += 1
            continue
        if args.print_only:
            print(f"===== {card}\n{text}")
            continue
        log_path = os.path.join(ROOT, LOG_REL, slug(card) + ".log")
        status, out = run_text(text, args.timeout, log_path)
        verdict = "TIMEOUT" if status is None else ("ok" if status == 0 else "FAILED")
        if status != 0:
            failed += 1
        shown = os.path.join(LOG_REL, slug(card) + ".log")
        print(f"  {verdict:8s} exit={status}  {card}   -> {shown}")
        if status != 0:
            for line in out.rstrip().splitlines()[-TAIL_LINES:]:
                print(f"           | {line[:160]}")

    if args.print_only:
        return EXIT_OK
    print(f"reverify-run: {len(ordered)} field(s); {len(ordered) - failed} exited 0, "
          f"{failed} did not")
    return EXIT_OK if failed == 0 else EXIT_FIELD_FAILED


def self_test() -> int:
    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:64s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    def status_of(text: str, timeout: int = 20) -> int | None:
        return run_text(text, timeout, None)[0]

    # S0 — ANTI-VACUITY, FIRST. If the live corpus does not yield a field, every row below
    # is testing string literals and this file is measuring nothing.
    live = pasted_text("docs/knowledge/gated-workflow-shell-gotchas.md")
    row("S0 the live corpus yields a real pasted field",
        bool(live) and live.startswith("bash scripts/probe_commit_slice.sh"),
        f"{(live or '')[:46]!r}")

    row("S1a a field that succeeds reports the FIELD's 0", status_of("true") == 0)
    row("S1b a field that fails reports the FIELD's status, not the instrument's",
        status_of("exit 7") == 7, "7, not 1 and not 2")
    row("S2 an ordinary trailing comment changes nothing",
        status_of("true   # a note") == 0)

    # S3 — THE ROW THIS FILE EXISTS FOR. The subject of `.6` is a leg the shell never
    # reaches; an instrument that reached it would report every field already repaired.
    row("S3a a leg after the comment cannot RESCUE a failing field",
        status_of("false   # Then: true") == 1)
    row("S3b a leg after the comment cannot BREAK a passing one — it is invisible",
        status_of("true   # Then: false") == 0)
    row("S3c the same two legs BEFORE the comment do reach the shell",
        status_of("false; true   # note") == 0 and status_of("true; false   # note") == 1,
        "which is exactly the repair .6c applies")

    # S4 — the reader's transformation, not a YAML parser's (`.1`'s finding), reproduced
    # at the exact shape that breaks. The escape stops being a DELIMITER, so word-splitting
    # happens at the wrapped command's spaces: `bash -c \"grep -qE ...` reaches the inner
    # shell as `"grep`, an unterminated quote. Both halves are asserted, because the
    # space-free case SUCCEEDS and an instrument tested only on it would report the class
    # repaired.
    row("S4a strip_outer_quotes is the ONLY transformation applied",
        strip_outer_quotes(r'"bash -c \"echo hi\""') == r"bash -c \"echo hi\"",
        "a backslash-quote stays literal; no YAML unescape")
    row("S4b the escaped wrapper is destroyed once the wrapped command has a SPACE",
        status_of(r"bash -c \"echo hi\"") == 2 and
        status_of(r"bash -c \"true\"") == 0,
        "unterminated quote vs. a space-free command that survives")

    # S5 — a hang is its own outcome. Reported as a pass, it would be the silent-success
    # shape this whole tree exists to remove.
    row("S5 a field that hangs is a TIMEOUT, never a pass",
        status_of("sleep 30", timeout=2) is None)

    # S6 — the `.3` boundary, asserted rather than described. `main`'s own reporting is
    # captured so the rows stay readable; the VERDICT is what is asserted.
    def quiet(argv: list[str]) -> int:
        buf = io.StringIO()
        with contextlib.redirect_stdout(buf), contextlib.redirect_stderr(buf):
            return main(argv)

    row("S6 a bare invocation REFUSES instead of sweeping the corpus",
        quiet([]) == EXIT_NO_RUN,
        "9 = NO-RUN (0047), never 2 — a refusal is not an inability, and a control "
        "sweep that runs this bare must read it as neither pass nor fail")
    row("S7 a named card that carries no reverify: is reported, not skipped",
        quiet(["docs/tasks/TEMPLATE.md"]) == EXIT_FIELD_FAILED)

    print(f"reverify-run --self-test: {passed} passed, {failed} failed")
    return EXIT_OK if failed == 0 else EXIT_CANNOT_RUN


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else main(sys.argv[1:]))
