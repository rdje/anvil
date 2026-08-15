#!/usr/bin/env python3
"""Constants that are a FUNCTION OF THE REPOSITORY — derived, gated, or carried (§5B).

`CLAIM-VERIFICATION-ADOPTION.1b`. `CLAIM_VERIFICATION.md` §7 item 2 asks, of each published
constant, whether one command re-derives it — and §5B states the rule: *"any constant that
is a function of the repository is derived or gated, never carried. If deriving is too slow
to run every time, gate it: hash the inputs it depends on and fail when they move."*

THE SCOPE RULING COMES BEFORE THE NUMBER, and without it this sweep is unbounded. This
repository's live documents are dense with figures, and **most of them are not §5B's
subject**:

  EXCLUDED — dated historical measurements in layer-B task records and layer-C decision
  records. *"36 malformed rows dropping 57,283 characters, measured 2026-07-31"* is a claim
  about a PAST tree. It was true when written, [`0038`] and [`0031`] forbid rewriting it,
  and re-deriving it against today's tree would not check it — it would replace it with a
  different fact. A number is §5B's subject only if it is a function of the CURRENT
  repository and governs something now.

  EXCLUDED — POLICY CAPS, and this exclusion is a ruling rather than an omission. `0036`
  §(c) and `0040` §(c) both refuse to fit a cap to current size, and `0070` re-derives one
  from an environment fact with a safety factor. A cap is a policy choice *informed by* a
  measurement and deliberately **not** a function of the tree — making it track the tree is
  precisely what those records forbid. So §5B does not reach them, and this repository had
  ruled that twice before the standard arrived.

  INCLUDED — three populations, measured by the three legs below.

THREE LEGS, NEVER SUMMED (they are different questions about different populations):

  REGISTRY      numeric constants declared in `docs/live-doc-registry.json`, split into
                the two classes the doctrine itself distinguishes: a **pinned baseline**
                under `transition_debt.baseline` — frozen by contract, the ratchet running
                down only — and everything else, which the `live_doc_inventory.py` modes
                RE-DERIVE and FAIL on when it does not reproduce. Neither class is
                *carried* in §5B's sense; both are §5B-compliant on the first disjunct.

                THIS LEG EXISTS BECAUSE ITS OWN FIRST MEASUREMENT WAS WRONG, and the shape
                is worth more than the number. An ad-hoc walk written to size this
                population printed **0 numeric leaves** and the conclusion *"the registry
                stores no numbers at all"* was drafted from it. The walk had **never
                called its own recursion** — it defined `walk()` and printed the
                accumulator. The real answer is **464**. Nothing about the output looked
                wrong: `0` was exactly the number the `.20` repair made plausible, which is
                how a never-run measurement survives being read. The floor below —
                *strings visited* — is what makes that failure loud instead of comfortable,
                and it is the reason this leg reports its denominator beside its result.

  GATING PATH   numeric constants CARRIED in the scripts that decide whether a commit
                lands — the execution-reachable closure of `scripts/check_doctrines.sh`.
                Two literal shapes, because one of them hid three constants from a first
                cut: a bare `NAME=123` and an env-var default `NAME="${NAME:-123}"`.

  REACH         which re-derivers are actually EXECUTED by the driver. This is §5B's
                *"derived **or** gated"* disjunction made mechanical: a constant re-derived
                only by a tool nobody runs satisfies the first disjunct and not the second.

A MENTION IS NOT AN INVOCATION, and the REACH leg exists because that distinction was got
wrong in this repository on `2026-08-15`. Asking *"what does the driver reach?"* by
transitive **substring** answers **11 of 27** for the control surface; a check naming the
control written *for it* is a citation, not an execution. The predicate here requires an
interpreter token immediately before the path and skips comment lines. `TOOLBOX.md` §11
records the incident; this module is where the predicate now lives, instead of in a
transcript — which is the leg-3 breach that measurement itself committed.

FLOORS at **exit 2** (`TOOLBOX.md` §7): an unreadable registry, an empty registry walk, an
empty reachable closure, or a closure that does not contain the driver itself each abort by
name. **A zero from the REGISTRY leg is only meaningful if the walker visited something**,
so that leg floors on *strings visited*, never on its own result.

NOT A GATE. The exit code is instrument health; a carried constant prints at exit 0.

Deterministic: no clock, no randomness, no network. Reads the repository and git; mutates
nothing (`DOCTRINE_ENFORCEMENT.md` §4). Paths are repository-root-relative.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(ROOT, "scripts"))

REGISTRY = "docs/live-doc-registry.json"
DRIVER = "scripts/check_doctrines.sh"

# The driver's own registry line shape: `ID|what-it-proves|path/to/check.sh`.
REGISTERED = re.compile(r'\|([^|"\n]+\.sh)"')

# An invocation, NOT a mention: an interpreter token immediately before the path.
INVOKE = re.compile(
    r'(?:^|[;&|(`]|\$\()\s*(?:bash|sh|python3|exec)\s+"?(?:\$\{?ROOT(?:_DIR)?\}?/)?'
    r'([A-Za-z0-9_./-]+\.(?:sh|py))')

# The two carried-constant shapes. The second one hid three `MEMORY-ARCH` caps from a first
# cut that knew only the first — an under-counting extractor reporting a comfortable number.
CONST_BARE = re.compile(r'^\s*([A-Z][A-Z0-9_]{2,})\s*[=:]\s*"?(\d{2,})"?\s*(?:#.*)?$', re.M)
CONST_ENVDEF = re.compile(r'^\s*([A-Z][A-Z0-9_]{2,})\s*=\s*"\$\{[A-Z0-9_]+:-(\d{2,})\}"', re.M)

# A digest beside a count is §5B's own prescribed gate: *hash the inputs and fail when they
# move*. Detected as a 64-hex literal in the same file.
DIGEST = re.compile(r'\b[0-9a-f]{64}\b')

# A pure numeric string, for the registry leg.
NUMERIC_STR = re.compile(r'^-?\d[\d,]*(\.\d+)?$')


class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2)."""


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True,
                          text=True).stdout


def read(path: str) -> str:
    with open(os.path.join(ROOT, path), encoding="utf-8", errors="replace") as fh:
        return fh.read()


def tracked_scripts() -> dict[str, str]:
    """Basename → path, over every tracked executable-shaped file."""
    return {os.path.basename(p): p for p in sh("git", "ls-files").splitlines()
            if p.endswith((".py", ".sh"))}


def registry_numbers(doc: dict) -> tuple[int, int, int, int]:
    """(numeric leaves, numeric-looking strings, strings visited, pinned baselines).

    A stored constant is either shape. `strings visited` is the leg's own floor: a zero
    result means nothing unless the walker actually walked something.
    """
    leaves = numeric_strings = visited = pinned = 0

    def walk(node, path=""):
        nonlocal leaves, numeric_strings, visited, pinned
        if isinstance(node, dict):
            for k, v in node.items():
                walk(v, f"{path}.{k}")
        elif isinstance(node, list):
            for i, v in enumerate(node):
                walk(v, f"{path}[{i}]")
        elif isinstance(node, bool):
            pass
        elif isinstance(node, (int, float)):
            leaves += 1
            if ".transition_debt.baseline" in path:
                pinned += 1
        elif isinstance(node, str):
            visited += 1
            if NUMERIC_STR.match(node.strip()):
                numeric_strings += 1

    walk(doc)   # <-- THE CALL AN AD-HOC VERSION OF THIS WALK OMITTED, printing 0 of 464
    return leaves, numeric_strings, visited, pinned


def execution_closure(driver_text: str, scripts: dict[str, str]) -> set[str]:
    """Every script the driver actually EXECUTES, transitively. Never `mentions`."""
    frontier = {DRIVER} | set(REGISTERED.findall(driver_text))
    seen: set[str] = set()
    work = list(frontier)
    while work:
        path = work.pop()
        if path in seen or not os.path.exists(os.path.join(ROOT, path)):
            continue
        seen.add(path)
        for line in read(path).split("\n"):
            if line.lstrip().startswith("#"):
                continue
            for m in INVOKE.finditer(line):
                base = os.path.basename(m.group(1))
                if base in scripts and scripts[base] not in seen:
                    work.append(scripts[base])
    return seen


def carried_constants(closure: set[str]) -> list[dict]:
    """Every numeric constant carried in the gating path, with its file and gate state."""
    out: list[dict] = []
    for path in sorted(closure):
        text = read(path)
        digested = bool(DIGEST.search(text))
        for pat in (CONST_BARE, CONST_ENVDEF):
            for name, value in pat.findall(text):
                if any(r["file"] == path and r["name"] == name for r in out):
                    continue
                out.append({"file": path, "name": name, "value": int(value),
                            "digest_pinned": digested})
    return out


def census() -> dict:
    try:
        doc = json.loads(read(REGISTRY))
    except (OSError, json.JSONDecodeError) as exc:
        raise Floor(f"{REGISTRY} is unreadable ({exc}) — the registry leg cannot report")

    leaves, numeric_strings, visited, pinned = registry_numbers(doc)
    if not visited:
        raise Floor(f"the {REGISTRY} walk visited 0 strings — a `0 carried constants` "
                    "result from this leg would be vacuous, not clean")

    scripts = tracked_scripts()
    if not scripts:
        raise Floor("`git ls-files` returned no executable-shaped file — the closure "
                    "below would be empty for a reason that is not about the driver")

    closure = execution_closure(read(DRIVER), scripts)
    if DRIVER not in closure:
        raise Floor(f"the execution closure does not contain {DRIVER} itself — the "
                    "closure builder is broken")
    if len(closure) < 2:
        raise Floor(f"the execution closure is {len(closure)} file(s) — the invocation "
                    "predicate matched nothing, so every reach verdict would read `no`")

    return {
        "registry_numeric_leaves": leaves,
        "registry_pinned_baseline": pinned,
        "registry_derived": leaves - pinned,
        "registry_numeric_strings": numeric_strings,
        "registry_strings_visited": visited,
        "closure": sorted(closure),
        "carried": carried_constants(closure),
        "rederivers": {
            name: name in {os.path.basename(p) for p in closure}
            for name in ("live_doc_inventory.py", "pinned_git_tally_census.py",
                         "claim_leg_census.py", "task_part_pressure_probe.py")
        },
    }


def report(res: dict) -> None:
    print("published-constants: three legs, never summed — they are different questions "
          "about different populations")
    print()
    print("== REGISTRY == (docs/live-doc-registry.json — declared constants, by class)")
    print(f"  numeric leaves          {res['registry_numeric_leaves']:>4}   "
          "total declared")
    print(f"    pinned baselines      {res['registry_pinned_baseline']:>4}   "
          "under transition_debt.baseline — frozen by contract, ratchet runs down only")
    print(f"    re-derived            {res['registry_derived']:>4}   "
          "the modes recompute these and FAIL when one does not reproduce")
    print(f"  numeric-looking strings {res['registry_numeric_strings']:>4}   "
          "a constant hidden in a string would count here")
    print(f"  strings visited         {res['registry_strings_visited']:>4}   "
          "(THIS LEG'S FLOOR — a 0 above means nothing without a positive here)")
    print()
    carried = res["carried"]
    print(f"== GATING PATH == ({len(res['closure'])} script(s) the driver EXECUTES; "
          f"{len(carried)} carried numeric constant(s))")
    for row in carried:
        tag = "digest-pinned" if row["digest_pinned"] else "policy cap / unpinned"
        print(f"  {row['file']:<44} {row['name']:<32} {row['value']:>8}   {tag}")
    print()
    print("== REACH == (§5B's *derived OR gated*, made mechanical: is the re-deriver "
          "EXECUTED by the driver?)")
    for name, reached in sorted(res["rederivers"].items()):
        print(f"  {name:<34} {'EXECUTED by the driver' if reached else 'on demand only — derived, NOT gated'}")
    print()
    print("NOT A GATE: the exit code is instrument health, never the repository's "
          "compliance.")


# --------------------------------------------------------------------------- the control


def self_test() -> int:
    """Rung-R1 rows: constructed inputs and in-process rebinding — no file is mutated, so
    `negative_control.sh`'s *the mutation never landed* (exit 9) cannot occur (`0047`)."""
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    # S0 — THE REAL REPOSITORY FIRST (§7's saturated-instrument trap).
    try:
        live = census()
        row("S0", len(live["closure"]) > 1, "the live repository clears every floor")
    except Floor as exc:
        row("S0", False, f"the live repository trips a floor: {exc}")
        live = None

    # S1 — a stored NUMBER in the registry is found, in both encodings.
    l, s, v, _ = registry_numbers({"a": {"cap": 512}, "b": "72",
                                   "c": "prose with 512 in it"})
    row("S1", (l, s) == (1, 1) and v == 2, "a stored int and a numeric string both count")

    # S1b — THE ROW THE 0-OF-464 INCIDENT EARNED: a walk that returns without recursing
    # would report (0, 0, 0) on a document that plainly holds a number, so the leg must
    # descend. Nested two levels so a one-level walk fails it too.
    l1b, _, v1b, _ = registry_numbers({"x": {"y": {"z": 99}}})
    row("S1b", l1b == 1 and v1b == 0, "the walk RECURSES — a nested constant is found")

    # S1c — and the pinned/derived split is read from the PATH, not from the value.
    doc = {"surfaces": [{"transition_debt": {"baseline": {"parts": 88}},
                         "limits": {"per_part": {"bytes": 88}}}]}
    lc, _, _, pc = registry_numbers(doc)
    row("S1c", (lc, pc) == (2, 1),
        "two identical values, one under a pinned baseline ⇒ split 1/1")

    # S2 — DELETE THE SUBJECT (§9): the same shape with the numbers made prose must read 0.
    l2, s2, v2, _ = registry_numbers({"a": {"cap": "inapplicable"},
                                      "b": "derived from git"})
    row("S2", (l2, s2) == (0, 0) and v2 == 2,
        "subject deleted ⇒ 0 constants, and the floor still sees 2 strings")

    # S3 — the leg's own floor: a walk that visits nothing must not report a clean 0.
    l3, s3, v3, _ = registry_numbers({})
    row("S3", v3 == 0, "an empty walk reports 0 strings visited (the vacuity signal)")

    # S4 — A MENTION IS NOT AN INVOCATION. This is the row the whole REACH leg rests on.
    SCRIPTS = {"a.sh": "scripts/a.sh", "b.sh": "scripts/b.sh"}
    real_read, real_exists = read, os.path.exists
    try:
        texts = {
            DRIVER: 'X="ID|proves|scripts/a.sh"\n',
            "scripts/a.sh": "# see scripts/b.sh for the control\necho hi\n",
            "scripts/b.sh": "echo b\n",
        }
        globals()["read"] = lambda p: texts.get(p, "")
        os.path.exists = lambda p: True  # type: ignore[assignment]
        cl = execution_closure(texts[DRIVER], SCRIPTS)
        row("S4", "scripts/a.sh" in cl and "scripts/b.sh" not in cl,
            "a COMMENT naming a script is not an invocation ⇒ excluded")

        # S5 — and the same name in a real invocation IS included, so S4 is not just
        # `b.sh is always excluded`.
        texts["scripts/a.sh"] = "bash scripts/b.sh\n"
        cl2 = execution_closure(texts[DRIVER], SCRIPTS)
        row("S5", "scripts/b.sh" in cl2,
            "the same script, invoked rather than mentioned ⇒ included")

        # S6 — BOTH carried-constant shapes. The env-var default hid three real caps from a
        # first cut, so a row that only covers the bare shape proves nothing.
        texts["scripts/b.sh"] = 'CAP=250\nOTHER="${OTHER:-32768}"\n'
        got = {c["name"]: c["value"] for c in carried_constants({"scripts/b.sh"})}
        row("S6", got == {"CAP": 250, "OTHER": 32768},
            "bare AND env-var-default constants are both extracted")

        # S7 — the digest classification is read from the file, not assumed.
        texts["scripts/b.sh"] = "CAP=250\n"
        plain = carried_constants({"scripts/b.sh"})
        texts["scripts/b.sh"] = "CAP=250\nSHA=" + "a" * 64 + "\n"
        pinned = carried_constants({"scripts/b.sh"})
        row("S7", not plain[0]["digest_pinned"] and pinned[0]["digest_pinned"],
            "the same constant, with and without a digest ⇒ two verdicts")

        # F1 — a closure that cannot reach the driver itself is a broken builder.
        try:
            texts[DRIVER] = "echo nothing\n"
            cl3 = execution_closure(texts[DRIVER], SCRIPTS)
            row("F1", cl3 == {DRIVER},
                "no registered check ⇒ the closure is the driver alone, and is reported")
        except Floor:
            row("F1", False, "closure builder raised where it should return")
    finally:
        globals()["read"] = real_read
        os.path.exists = real_exists

    # F2/F3 — the census floors, exercised through the real entry point.
    real_registry = globals()["REGISTRY"]
    try:
        globals()["REGISTRY"] = "docs/does-not-exist.json"
        try:
            census()
            row("F2", False, "unreadable registry ⇒ floor did NOT fire")
        except Floor:
            row("F2", True, "unreadable registry ⇒ floor fires")
    finally:
        globals()["REGISTRY"] = real_registry

    row("F3", live is not None and live["registry_strings_visited"] > 0,
        "the live registry leg is non-vacuous (its floor is positive)")

    failed = 0
    for rid, ok, desc in rows:
        print(f"  {rid:<4} {'PASS' if ok else 'FAIL'}  {desc}")
        failed += 0 if ok else 1
    print(f"published-constants --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        res = census()
    except Floor as exc:
        print(f"published-constants: FLOOR: {exc}", file=sys.stderr)
        return 2

    if args.json:
        print(json.dumps(res, indent=2, sort_keys=True))
    else:
        report(res)
    return 0


if __name__ == "__main__":
    sys.exit(main())
