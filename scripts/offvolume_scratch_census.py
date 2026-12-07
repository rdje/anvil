#!/usr/bin/env python3
"""A tracked script that creates scratch OFF the repository volume — `0031` §1 at runtime.

`CLAIM-VERIFICATION-ADOPTION.1d`, promoting a census that was published from a transcript.
`UNGATED-PRACTICE-AUDIT.11` reported **four** bare-`mktemp` call sites *"censused over every
tracked .sh/.py rather than a curated list"*, and its own `VERIFY WITH` clause asks for
**"the census re-runnable and floored"** — which it was not: the producer was ad-hoc shell,
so the number rested on an instrument no reader could run. This file makes that census
re-runnable. `NO-BOOT-VOLUME-REFS` uses `--check-shell` to check one-line `$(mktemp)` and
`$(mktemp -d)` substitutions in indexed shell scripts. The diagnostic census also reports
ambiguous explicit locations for review and cannot prove locality.

THE UNIVERSE IS DERIVED, NEVER LISTED (`0033`): `git ls-files` over `*.sh` and `*.py`, which
is the published claim's own denominator. **Honest limit, stated rather than discovered:** a
tracked file with a shebang and no suffix is out of scope, and so is every off-volume write a
script could make that is not one of the temp-creation calls below — `TMPDIR` is an
environment fact the repository cannot read.

A MENTION IS NOT A CALL, and this repository has a live instance: `scripts/claim_leg_census.py`
names `mktemp` inside a docstring describing *this very breach*. A naive text match reports it
as a fifth site. So a hit counts only in **command position** — after `$(`, a backtick, a
pipe, a semicolon, an `=`, or at the start of a statement — and never on a comment line. This
is `0071`'s *a mention is not an invocation* on a second axis.

THE CLASSIFIER'S BIAS IS DELIBERATE AND RUNS AGAINST THE COMFORTABLE READING. A site counts
as ON-VOLUME only when its own call text names a repository-derived destination (`ROOT`,
`.cache`, or a repo-derived variable such as `BACKUP_DIR`). Anything ambiguous is reported
OFF-VOLUME, so the census over-reports breaches rather than compliance — the opposite
direction to the one `TOOLBOX.md` §11 records going wrong. **Candidates, not verdicts.**

THE REACH LEG IS THE SEVERITY, and it is derived rather than asserted: a site inside a check
registered in `scripts/check_doctrines.sh` runs in the pre-commit hook (E3) **and** in CI
(E4) — every commit, no exceptions — which is what makes two of these different in kind from
a control that a human runs by hand.

FLOORS at **exit 2**: no tracked `*.sh`/`*.py`, no call site detected at all, no registered
check parsed out of the driver, or an empty ON-VOLUME class — the last because this
repository's two compliant sites are `.11`'s own named repair pattern, so a classifier that
can no longer see them is broken rather than reporting news.

The diagnostic census exits according to instrument health. The separate `--check-shell`
mode exits 1 on an implicit destination and 2 when the index cannot be checked.

Deterministic: no clock, no randomness, no network. Reads the repository and git; mutates
nothing. Paths are repository-root-relative.
"""

from __future__ import annotations

import argparse
import os
import re
import subprocess
import sys

from reverify_field import comment_start, scan

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# A shell temp-creation call, in COMMAND POSITION only. The leading class is what separates
# `$(mktemp)` from the word "mktemp" in a sentence.
#
# THE ARGUMENT CAPTURE STOPS AT A STATEMENT SEPARATOR, and that is a repair rather than a
# nicety. A greedy `[^\n]*` consumes the rest of the line, so `finditer` resumes past it and
# a SECOND call on the same line is never seen — and this repository has exactly that shape
# live, at `check_knowledge_map.sh:29`. The first cut reported it as one call and looked
# right, because the published claim counts SITES and there is one site on that line. Nothing
# was masked; what was wrong is that nothing could have been.
SHELL_CALL = re.compile(r"(?:^|[;&|`(]|\$\(|=)\s*(mktemp)\b([^\n;&|`]*)")
# The Python equivalents. `tempfile.` is optional because both import styles are in use.
PY_CALL = re.compile(
    r"(?:^|[\s=(\[,])(?:tempfile\.)?(NamedTemporaryFile|TemporaryDirectory|mkstemp|mkdtemp)"
    r"\s*\(([^\n;]*)")

# Tokens that make a destination repository-derived. Deliberately short and deliberately
# checked against the call's OWN argument text, never against the whole file.
ON_VOLUME_TOKENS = ("ROOT", ".cache", "BACKUP_DIR")

# One registry line is `ID|what-it-proves|path/to/check.sh`; the path is the third field.
REGISTRY_LINE = re.compile(r'^\s*"[A-Z][A-Z0-9-]*\|.*\|([^"|]+)"\s*$')
IMPLICIT_SHELL_DESTINATION = re.compile(r"\$\([ \t]*mktemp(?:[ \t]+-d)?[ \t]*\)")


class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2)."""


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True,
                          text=True).stdout


def scripts() -> list[str]:
    return [p for p in sh("git", "ls-files", "*.sh", "*.py").splitlines() if p]


def read_text(path: str) -> str:
    with open(os.path.join(ROOT, path), encoding="utf-8", errors="replace") as fh:
        return fh.read()


def implicit_shell_lines(source: str) -> list[int]:
    """Find the single-line substitutions with no template, respecting quotes and comments."""
    findings = []
    for lineno, line in enumerate(source.splitlines(), 1):
        starts = {match.start() for match in IMPLICIT_SHELL_DESTINATION.finditer(line)}
        if not starts:
            continue
        comment = comment_start(line)
        if any(index in starts and (comment is None or index < comment)
               and state in {"bare", "double"} and not escaped
               for index, _, state, escaped in scan(line)):
            findings.append(lineno)
    return findings


def check_shell_index() -> int:
    if not sh("git", "ls-files", "-z", "--", "*.sh"):
        raise Floor("no shell scripts in the index")
    candidates = subprocess.run(
        ["git", "grep", "--cached", "-l", "-z", "-F", "-e", "mktemp", "--", "*.sh"],
        cwd=ROOT, capture_output=True, text=True,
    )
    if candidates.returncode != 1:
        candidates.check_returncode()
    paths = candidates.stdout.strip("\0").split("\0") if candidates.stdout else []
    failed = False
    for path in paths:
        source = sh("git", "show", f":{path}")
        for lineno in implicit_shell_lines(source):
            print(f"offvolume-scratch: {path}:{lineno}: mktemp needs an explicit "
                  "checkout-local template", file=sys.stderr)
            failed = True
    if not failed:
        print("offvolume-scratch: no implicit mktemp destinations in indexed shell scripts")
    return int(failed)


def registered_checks(driver_text: str) -> set[str]:
    """The driver's registry, parsed from the driver — never a list written here."""
    return {m.group(1).strip() for m in
            (REGISTRY_LINE.match(ln) for ln in driver_text.split("\n")) if m}


def is_comment(line: str) -> bool:
    return line.lstrip().startswith("#")


def sites_in(path: str, text: str) -> list[dict]:
    """Every temp-creation CALL in one file, classified. Comment lines are excluded."""
    found: list[dict] = []
    for lineno, line in enumerate(text.split("\n"), 1):
        if is_comment(line):
            continue
        pat = SHELL_CALL if path.endswith(".sh") else PY_CALL
        for m in pat.finditer(line):
            call, args = m.group(1), m.group(2)
            on_volume = any(tok in args for tok in ON_VOLUME_TOKENS)
            found.append({
                "path": path, "line": lineno, "call": call,
                "class": "on_volume" if on_volume else "off_volume",
                "text": line.strip()[:160],
            })
    return found


def census(paths: list[str], text_of, driver_text: str) -> dict:
    if not paths:
        raise Floor("no tracked *.sh / *.py — `git ls-files` returned nothing, so a clean "
                    "result here would be a fact about the extractor, not the repository")

    checks = registered_checks(driver_text)
    if not checks:
        raise Floor("no registered check parsed out of the driver — the reach leg below "
                    "would report every site as un-gated, which is the flattering error")

    sites: list[dict] = []
    for path in sorted(paths):
        sites.extend(sites_in(path, text_of(path)))
    if not sites:
        raise Floor(f"{len(paths)} tracked script(s) and NOT ONE temp-creation call — the "
                    "extractor is broken, not the repository")

    for s in sites:
        s["gated"] = s["path"] in checks

    on = [s for s in sites if s["class"] == "on_volume"]
    off = [s for s in sites if s["class"] == "off_volume"]
    if not on:
        raise Floor("the ON-VOLUME class is empty — this repository's two compliant sites "
                    "are UNGATED-PRACTICE-AUDIT.11's own named repair pattern, so a "
                    "classifier that cannot see them is broken rather than reporting news")

    # TWO UNITS, REPORTED SEPARATELY AND NEVER CONFLATED. `UNGATED-PRACTICE-AUDIT.11`
    # published **four** *sites* and enumerated them as (file, line); one of those lines
    # carries two calls. Reporting only calls would appear to contradict a landed number
    # that is correct under its own unit, and reporting only sites would hide the finer
    # count. `CLAIM_VERIFICATION.md` §4's auditor's asymmetry: account for a disagreement,
    # never assert over it.
    def site_keys(rows: list[dict]) -> set[tuple[str, int]]:
        return {(r["path"], r["line"]) for r in rows}

    return {
        "scripts": len(paths),
        "sites": sites,
        "on_volume": on,
        "off_volume": off,
        "gated_off_volume": [s for s in off if s["gated"]],
        "registered_checks": len(checks),
        "off_volume_sites": len(site_keys(off)),
        "on_volume_sites": len(site_keys(on)),
    }


def report(res: dict) -> None:
    print(f"offvolume-scratch: {len(res['sites'])} temp-creation call(s) over "
          f"{res['scripts']} tracked *.sh / *.py; OFF-VOLUME {len(res['off_volume'])} "
          f"call(s) at {res['off_volume_sites']} site(s), on-volume "
          f"{len(res['on_volume'])} at {res['on_volume_sites']}, against "
          f"{res['registered_checks']} registered check(s) parsed from the driver")
    print("  A site is one (file, line) and can contain multiple calls.")
    print()
    print(f"== OFF-VOLUME == ({len(res['off_volume'])} call(s) at "
          f"{res['off_volume_sites']} site(s) — `0031` §1's class at RUNTIME. "
          "CANDIDATES, NOT VERDICTS: an ambiguous destination is reported here by design)")
    for s in res["off_volume"]:
        gate = "  ⚠ RUNS AT E3+E4 (registered check)" if s["gated"] else ""
        print(f"  {s['path']}:{s['line']}  {s['call']}{gate}")
        print(f"      {s['text']}")
    if not res["off_volume"]:
        print("  (none)")
    print()
    print(f"== ON-VOLUME == ({len(res['on_volume'])} — the repair pattern `.11` names)")
    for s in res["on_volume"]:
        print(f"  {s['path']}:{s['line']}  {s['call']}")
    print()
    gated_sites = len({(s["path"], s["line"]) for s in res["gated_off_volume"]})
    print(f"THE SEVERITY IS THE REACH: {len(res['gated_off_volume'])} of "
          f"{len(res['off_volume'])} off-volume call(s), at {gated_sites} of "
          f"{res['off_volume_sites']} site(s), sit inside a check the driver runs — so they "
          "execute in the pre-commit hook AND in CI on every commit.")
    print("Diagnostic exit status reports instrument health. Run --check-shell to check "
          "the indexed shell substitutions.")


# --------------------------------------------------------------------------- the control


def self_test() -> int:
    """Rung-R1 rows: constructed text and in-process values, so nothing is mutated on disk
    and `negative_control.sh`'s *the mutation never landed* (exit 9) cannot occur."""
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    DRIVER = ('DOCTRINES=(\n'
              '  "MEMORY-ARCH|what it proves|scripts/check_memory_architecture.sh"\n'
              '  "KNOWLEDGE-MAP|what it proves|knowledge-map/scripts/check_knowledge_map.sh"\n'
              ')\n')

    # S0 — THE REAL REPOSITORY FIRST (`TOOLBOX.md` §7's saturated-instrument trap).
    try:
        live = census(scripts(), read_text, read_text("scripts/check_doctrines.sh"))
        row("S0", bool(live["sites"]) and bool(live["on_volume"]),
            f"the live repository clears every floor "
            f"({len(live['off_volume'])} off / {len(live['on_volume'])} on)")
    except Floor as exc:
        row("S0", False, f"the live repository trips a floor: {exc}")

    def one(path: str, text: str) -> list[dict]:
        return sites_in(path, text)

    # S1 — a bare shell `mktemp` in command position is the breach class.
    row("S1", [s["class"] for s in one("a.sh", 'LOG="$(mktemp)"')] == ["off_volume"],
        "a bare $(mktemp) ⇒ off_volume")

    # S2 — DELETE THE SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9): remove the call and the site
    # must disappear. A predicate keyed on the assignment rather than the call would not.
    row("S2", one("a.sh", 'LOG="$(date)"') == [],
        "subject deleted ⇒ no site")

    # S3 — A MENTION IS NOT A CALL, on the LIVE line that made a naive match report a fifth
    # site. `scripts/claim_leg_census.py` describes this very breach inside a docstring.
    prose = "                     The two breaches `CLAIM-VERIFICATION-ADOPTION.1` seeded (the mktemp"
    row("S3", one("scripts/claim_leg_census.py", prose) == []
        and one("x.sh", prose) == [],
        "`mktemp` in prose is not in command position ⇒ not a site (the live false positive)")

    # S1b — TWO CALLS ON ONE LINE, on the live `check_knowledge_map.sh:29` shape. A greedy
    # argument capture consumes the rest of the line and finds only the first; this row is
    # the one the first cut of this instrument failed, silently and while looking correct.
    two = one("a.sh", 'ids_file="$(mktemp)"; tmpmap="$(mktemp)"')
    row("S1b", len(two) == 2 and {s["class"] for s in two} == {"off_volume"},
        "two calls on one line are two calls (the live shape a greedy capture hides)")

    # S3b — and a commented-out call is not a call either, in either language.
    row("S3b", one("a.sh", '  # LOG="$(mktemp)"') == []
        and one("a.py", "  # tempfile.mkdtemp()") == [],
        "a commented call is not a site")

    # S4 — BOTH DIRECTIONS of the shell classifier, which is the whole discrimination.
    row("S4", [s["class"] for s in one("a.sh", 'd="$(mktemp "$ROOT/.cache/km.XXXXXX")"')]
        == ["on_volume"]
        and [s["class"] for s in one("a.sh", 'd="$(mktemp -d "$BACKUP_DIR.x.XXXXXX")"')]
        == ["on_volume"],
        "a repo-derived template ⇒ on_volume, for both live compliant forms")

    # S5 — the Python arm, both directions, on the live compliant call's own shape.
    row("S5", [s["class"] for s in one(
        "a.py", 'with tempfile.NamedTemporaryFile("w", dir=os.path.join(ROOT, ".cache")) as f:')]
        == ["on_volume"]
        and [s["class"] for s in one("a.py", "d = tempfile.mkdtemp()")] == ["off_volume"],
        "NamedTemporaryFile(dir=ROOT/.cache) ⇒ on_volume, bare mkdtemp() ⇒ off_volume")

    # S6 — THE BIAS IS DELIBERATE AND IS ASSERTED, not merely documented: an ambiguous
    # destination naming no repo-derived token is reported as a breach, which over-reports
    # against the comfortable reading rather than for it.
    row("S6", [s["class"] for s in one("a.py", 'tempfile.mkdtemp(dir="/somewhere/else")')]
        == ["off_volume"],
        "an ambiguous destination ⇒ off_volume (the bias argues against comfort)")

    # S7 — THE REACH LEG IS DERIVED FROM THE DRIVER, in both directions: sweeping the
    # registry must change the verdict, or the leg is a hardcoded opinion.
    checks = registered_checks(DRIVER)
    row("S7", checks == {"scripts/check_memory_architecture.sh",
                         "knowledge-map/scripts/check_knowledge_map.sh"}
        and registered_checks("DOCTRINES=(\n)\n") == set(),
        "the registered set is parsed from the driver text, and an empty registry is empty")

    FIX = {"knowledge-map/scripts/check_knowledge_map.sh": 'ids="$(mktemp)"',
           "scripts/other.sh": 'ids="$(mktemp)"',
           "scripts/ok.py": 'tempfile.mkdtemp(dir=ROOT)'}
    r = census(list(FIX), FIX.get, DRIVER)
    row("S7b", len(r["gated_off_volume"]) == 1
        and r["gated_off_volume"][0]["path"].endswith("check_knowledge_map.sh"),
        "an off-volume call inside a REGISTERED check is flagged as reaching E3+E4")

    for rid, source, expected, desc in (
        ("G1", 'log="$(mktemp)"', [1], "an implicit file destination"),
        ("G2", 'dir=$( mktemp -d )', [1], "an implicit directory destination with blanks"),
        ("G3", 'log="$(mktemp "$ROOT/.cache/scratch/log.XXXXXXXX")"', [],
         "a checkout-local file template"),
        ("G4", 'dir=$(mktemp -d "$BACKUP_DIR.x.XXXXXX")', [], "a named directory template"),
        ("G5", "printf '%s' '$(mktemp)'", [], "a single-quoted literal"),
        ("G6", r'printf "%s" "\$(mktemp)"', [], "an escaped expansion"),
        ("G7", 'echo ok # log="$(mktemp)"', [], "an inline comment"),
        ("G8", '# x=$(mktemp)\n\nx=$(mktemp -d); y=$(mktemp)\n', [3],
         "line numbers and multiple calls"),
    ):
        row(rid, implicit_shell_lines(source) == expected, desc)

    # F1..F4 — every floor by name, at exit 2 rather than a verdict.
    for rid, args, why in (
        ("F1", ([], FIX.get, DRIVER), "no tracked script"),
        ("F2", (list(FIX), FIX.get, "DOCTRINES=(\n)\n"), "empty driver registry"),
        ("F3", (["scripts/q.sh"], {"scripts/q.sh": "echo hi"}.get, DRIVER),
         "no temp-creation call anywhere"),
        ("F4", (["scripts/q.sh"], {"scripts/q.sh": 'x="$(mktemp)"'}.get, DRIVER),
         "empty ON-VOLUME class"),
    ):
        try:
            census(*args)
            row(rid, False, f"{why} ⇒ floor did NOT fire")
        except Floor:
            row(rid, True, f"{why} ⇒ floor fires")

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<4} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"offvolume-scratch --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    mode = ap.add_mutually_exclusive_group()
    mode.add_argument("--json", action="store_true")
    mode.add_argument("--self-test", action="store_true")
    mode.add_argument("--check-shell", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        if args.check_shell:
            return check_shell_index()
        res = census(scripts(), read_text, read_text("scripts/check_doctrines.sh"))
    except (Floor, OSError, subprocess.CalledProcessError) as exc:
        print(f"offvolume-scratch: FLOOR: {exc}", file=sys.stderr)
        return 2

    if args.json:
        import json
        print(json.dumps(res, indent=2, sort_keys=True))
    else:
        report(res)
    return 0


if __name__ == "__main__":
    sys.exit(main())
