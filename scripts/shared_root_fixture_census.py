#!/usr/bin/env python3
"""Every path derived from the SHARED scratch root, classified by whether two concurrent processes would share it.

`CI-GATE-HEALTH.11`. `.10` closed a live defect — a fixture joining a fixed name onto
`anvil::paths::sandbox_root()` is unique among *tests* and byte-identical across *processes*,
so two `cargo test` runs on one clone race it and one deletes the tree the other is mid-write
in. This instrument exists to answer the question `.10` could not: **what stops the next
fixture re-opening that class**, and specifically whether a static predicate over the source
could be a gate leg without crying wolf.

**IT MEASURES; IT DOES NOT DECIDE.** The ruling is `.11`'s and is argued in that leaf. What
this file contributes is the population and the **cry-wolf denominator**, because a predicate
proposed as a gate has to be judged on what it says about the sites that are *correctly* not
per-process, not on what it says about the breach it was written for.

WHY A STATIC PREDICATE IS THE ONLY CANDIDATE, and why the obvious repair is unavailable.
[`0047`](../docs/decisions/0047-negative-control-carrier-is-the-mutation.md) ranks *removing
the need* above watching harder, and here that would mean making `sandbox_root()` itself
per-process. It cannot be: product code needs a root that is stable across runs — a hunt
bundle and a validate sandbox are addressed by content, and a caller may set the root
explicitly — so the shared root is a requirement rather than an oversight. Keying off "am I a
test" does not work either: an integration test links the library compiled *without*
`cfg(test)`, so the flag is false in exactly half the population.

THE FOUR CLASSES, and the third is the whole reason a naive predicate is not a gate:

  * `PER_PROCESS`   — the site resolves through `paths::process_scratch`, or names
                      `process::id()` itself. Compliant, and the repair pattern; an empty
                      class is a **floor**, not news.
  * `ROOT_ONLY`     — `sandbox_root()` with no `.join` / `.push` after it. This is the
                      product default (`ValidateOptions`), and it MUST stay shared.
  * `NOT_CREATED`   — a fixed name joined onto the root to build a **string** that is never
                      written to disk. This repository has one, and it is deliberate: a hunt
                      test needs a plausible *already-deleted* sandbox path to prove
                      `repro.sh` substitutes it away.
  * `FIXED`         — a fixed name joined onto the root by a site that does touch the disk.
                      The breach class.

`NOT_CREATED` is why no regex reaches zero cry-wolf on its own: separating it from `FIXED`
is a dataflow question — *is this path ever passed to something that writes?* — and the
predicate here answers it by a **declared, cited allowance** rather than by pretending to
derive it. That allowance is reported as cry-wolf, loudly, instead of being subtracted
quietly, because a predicate that exempts its own false positives measures nothing
(`DOCTRINE_ENFORCEMENT.md` §9).

TEST SCOPE IS APPROXIMATED, AND THE BIAS IS THE SAFE ONE. A site counts as test scope if it
is under `tests/` or sits at or after the file's **first** `#[cfg(test)]` line. Three files
carry two such attributes, so a helper gated early would pull ordinary code into test scope —
which makes the predicate fire MORE, never less. Over-reporting is the direction that cannot
hide a breach. The assumption is also **asserted**: a file whose last non-blank line is not a
closing brace trips a floor, since the convention this approximation rests on is that the
test module runs to end of file.

FLOORS at exit 2: no tracked `*.rs`; no call site found at all; an empty `PER_PROCESS` class
(the repair pattern must be visible, or the extractor is broken); or a file whose test-module
convention does not hold.

NOT A GATE. The exit code is instrument health — a repository with ten `FIXED` sites prints
at exit 0, because the disposition is `.11`'s and not a commit's.

Deterministic: no clock, no randomness, no network. Reads the repository and git; mutates
nothing. Paths are repository-root relative.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# The shared resolver, under any of the three prefixes in use (`crate::`, `anvil::`, bare).
ROOT_CALL = re.compile(r"(?:(?:crate|anvil)::)?paths::sandbox_root\s*\(\s*\)")
# The per-process resolver `.10` introduced.
PROC_CALL = re.compile(r"(?:(?:crate|anvil)::)?paths::process_scratch\s*\(")
# A per-process token written by hand rather than through the resolver.
PID_TOKEN = re.compile(r"process::id\s*\(\s*\)")
# What follows a root call: the chain that turns the root into a concrete path.
CHAIN = re.compile(r"^\s*\.(join|push)\s*\(")

# The ONE site whose fixed name never reaches the disk, declared with its reason rather than
# silently subtracted. A cited allowance is reportable as cry-wolf; a quiet one is not.
NOT_CREATED_ALLOWANCE = {
    "src/hunt/mod.rs": "builds a plausible ALREADY-DELETED sandbox path as a string, so that "
                       "the bundle test can prove repro.sh substitutes it away; nothing is "
                       "written there and the test asserts the path does not survive",
}


class Floor(Exception):
    """A floor tripped: the instrument is broken, so its numbers mean nothing (exit 2)."""


def sh(*args: str) -> str:
    return subprocess.run(args, cwd=ROOT, check=True, capture_output=True, text=True).stdout


def rust_files() -> list[str]:
    return [p for p in sh("git", "ls-files", "*.rs").splitlines() if p]


def read_text(path: str) -> str:
    with open(os.path.join(ROOT, path), encoding="utf-8", errors="replace") as fh:
        return fh.read()


def test_scope_start(path: str, lines: list[str]) -> int:
    """First line (1-indexed) at which test scope begins, or a sentinel past the file."""
    if path.startswith("tests/"):
        return 1
    for n, line in enumerate(lines, 1):
        if "#[cfg(test)]" in line:
            return n
    return len(lines) + 1


def convention_holds(path: str, lines: list[str]) -> bool:
    """The approximation's premise: a file's test module runs to end of file."""
    if path.startswith("tests/") or not any("#[cfg(test)]" in ln for ln in lines):
        return True
    body = [ln for ln in lines if ln.strip()]
    return bool(body) and body[-1].strip() == "}"


def chain_after(lines: list[str], idx: int, text_from: str) -> str:
    """The `.join(...)/.push(...)` chain following a root call, across wrapped lines."""
    chunk = [text_from]
    for follow in lines[idx + 1: idx + 6]:
        if CHAIN.match(follow) or chunk[-1].rstrip().endswith(("(", ",")):
            chunk.append(follow)
        else:
            break
    return "\n".join(chunk)


def classify(path: str, lines: list[str], idx: int) -> dict:
    line = lines[idx]
    after = line[ROOT_CALL.search(line).end():]
    window = chain_after(lines, idx, after)
    joined = bool(CHAIN.match(after) or CHAIN.match(window.split("\n")[-1])
                  or ".join(" in after or ".push(" in after
                  or any(CHAIN.match(w) for w in window.split("\n")[1:]))
    if PID_TOKEN.search(window):
        cls = "PER_PROCESS"
    elif not joined:
        cls = "ROOT_ONLY"
    elif path in NOT_CREATED_ALLOWANCE:
        cls = "NOT_CREATED"
    else:
        cls = "FIXED"
    return {"path": path, "line": idx + 1, "class": cls,
            "test_scope": idx + 1 >= test_scope_start(path, lines),
            "source": line.strip()}


def census(paths: list[str], reader) -> dict:
    if not paths:
        raise Floor("no tracked *.rs files")
    sites: list[dict] = []
    per_process_via_resolver = 0
    for path in paths:
        text = reader(path)
        lines = text.split("\n")
        if not convention_holds(path, lines):
            raise Floor(f"{path}: a #[cfg(test)] file whose last non-blank line is not `}}` — "
                        "the test-scope approximation's premise does not hold here")
        for idx, line in enumerate(lines):
            if PROC_CALL.search(line):
                per_process_via_resolver += 1
                sites.append({"path": path, "line": idx + 1, "class": "PER_PROCESS",
                              "test_scope": idx + 1 >= test_scope_start(path, lines),
                              "source": line.strip()})
            elif ROOT_CALL.search(line):
                sites.append(classify(path, lines, idx))
    if not sites:
        raise Floor("no scratch-root call site found anywhere — the extractor is broken")
    if not any(s["class"] == "PER_PROCESS" for s in sites):
        raise Floor("empty PER_PROCESS class — the repair pattern is invisible to this "
                    "extractor, so its other counts mean nothing")

    def of(cls): return [s for s in sites if s["class"] == cls]

    # TWO predicates, each reported against the set it actually sums over. The first cut
    # printed one rate under a sentence describing the OTHER predicate, which is
    # `0071`'s *a number taken from a surface other than the one being reported* — caught
    # here by writing the summand beside the summary rather than after it.
    predicates = {
        "P1_no_per_process_token": {
            "reads": "any paths::sandbox_root() call carrying no per-process token",
            "fires_on": ["ROOT_ONLY", "NOT_CREATED", "FIXED"],
        },
        "P2_joined_to_a_fixed_name": {
            "reads": "the same, narrowed to calls that JOIN a fixed name onto the root",
            "fires_on": ["NOT_CREATED", "FIXED"],
        },
        "P3_joined_fixed_name_in_test_scope": {
            "reads": "the same as P2, narrowed again to test scope",
            "fires_on": ["NOT_CREATED", "FIXED"], "test_scope_only": True,
        },
    }
    for spec in predicates.values():
        hits = [s for c in spec["fires_on"] for s in of(c)]
        if spec.get("test_scope_only"):
            hits = [s for s in hits if s["test_scope"]]
        spec["fires"] = len(hits)
        spec["cry_wolf"] = len([s for s in hits if s["class"] != "FIXED"])

    return {"sites": sites, "per_process_via_resolver": per_process_via_resolver,
            "counts": {c: len(of(c)) for c in
                       ("PER_PROCESS", "ROOT_ONLY", "NOT_CREATED", "FIXED")},
            "predicates": predicates, "allowance": NOT_CREATED_ALLOWANCE}


def report(res: dict) -> None:
    c = res["counts"]
    print("shared-root-fixture census")
    print(f"  sites                {len(res['sites'])}")
    for name in ("PER_PROCESS", "ROOT_ONLY", "NOT_CREATED", "FIXED"):
        print(f"    {name:<14}     {c[name]}")
    print(f"  via process_scratch  {res['per_process_via_resolver']} of {c['PER_PROCESS']}")
    print("\n  CANDIDATE PREDICATES — each rate is printed beside the classes it sums over,")
    print("  because a rate quoted under a description of a different predicate is a number")
    print("  taken from another surface (`0071`).")
    for name, spec in res["predicates"].items():
        fires, wolf = spec["fires"], spec["cry_wolf"]
        rate = "n/a" if not fires else f"{wolf}/{fires} = {100 * wolf / fires:.0f} %"
        print(f"    {name}")
        print(f"      {spec['reads']}")
        print(f"      fires on {'+'.join(spec['fires_on'])}"
              f"{' in test scope' if spec.get('test_scope_only') else ''}"
              f" ⇒ {fires} hit(s), {wolf} compliant. Cry-wolf: {rate}.")
    print()
    for s in res["sites"]:
        if s["class"] in ("FIXED", "NOT_CREATED", "ROOT_ONLY"):
            scope = "test" if s["test_scope"] else "product"
            print(f"    {s['class']:<12} {scope:<8} {s['path']}:{s['line']}")
    if c["FIXED"]:
        print(f"\n  {c['FIXED']} FIXED site(s) — the breach class. Exit stays 0: the "
              "disposition is CI-GATE-HEALTH.11's, not a commit's.")
    else:
        print("\n  0 FIXED sites. Every disk-touching fixture under the shared root is "
              "per-process.")


def self_test() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(rid: str, ok: bool, desc: str) -> None:
        rows.append((rid, ok, desc))

    FIX = {
        "src/a.rs": "#[cfg(test)]\nmod t {\n  let d = crate::paths::process_scratch(\"x\");\n}",
        "src/b.rs": "#[cfg(test)]\nmod t {\n  let d = crate::paths::sandbox_root().join(\"lit\");\n}",
        "src/c.rs": "let r = crate::paths::sandbox_root();\n",
        "src/d.rs": "#[cfg(test)]\nmod t {\n  let d = anvil::paths::sandbox_root().join(format!(\"a-{}\", std::process::id()));\n}",
        "tests/e.rs": "let d = anvil::paths::sandbox_root().join(\"lit\");\n",
    }
    r = census(list(FIX), FIX.get)
    c = r["counts"]
    row("S1", c["PER_PROCESS"] == 2 and c["ROOT_ONLY"] == 1 and c["FIXED"] == 2,
        "resolver and hand-rolled pid both read PER_PROCESS; a bare root reads ROOT_ONLY; "
        "two literal joins read FIXED")
    row("S2", r["per_process_via_resolver"] == 1,
        "the resolver leg is counted separately from a hand-rolled pid")
    row("S3", all(s["test_scope"] for s in r["sites"] if s["path"] != "src/c.rs"),
        "everything after #[cfg(test)] and everything under tests/ is test scope")
    row("S4", not [s for s in r["sites"] if s["path"] == "src/c.rs"][0]["test_scope"],
        "a site before any #[cfg(test)] is product scope")

    # A wrapped chain — the shape the live tree actually has, and the one a single-line
    # regex silently misreads as ROOT_ONLY.
    WRAP = dict(FIX)
    WRAP["src/f.rs"] = ("#[cfg(test)]\nmod t {\n  let d = crate::paths::sandbox_root()\n"
                        "      .join(format!(\"a-{tag}\"));\n}")
    rw = census(list(WRAP), WRAP.get)
    row("S5", rw["counts"]["FIXED"] == 3 and rw["counts"]["ROOT_ONLY"] == 1,
        "a chain wrapped onto the next line still reads as a join, not as a bare root")

    # The declared allowance is REPORTED as cry-wolf, never subtracted.
    ALLOW = {"src/hunt/mod.rs": "#[cfg(test)]\nmod t {\n  let s = crate::paths::sandbox_root().join(\"lit\");\n}",
             "src/a.rs": FIX["src/a.rs"]}
    ra = census(list(ALLOW), ALLOW.get)
    row("S6", ra["counts"]["NOT_CREATED"] == 1 and ra["counts"]["FIXED"] == 0
        and ra["predicates"]["P2_joined_to_a_fixed_name"]["cry_wolf"] == 1,
        "the declared NOT_CREATED allowance is counted as cry-wolf, not subtracted from the "
        "denominator")

    for rid, args, why in (
        ("F1", ([], FIX.get), "no tracked *.rs"),
        ("F2", (["src/q.rs"], {"src/q.rs": "fn main() {}"}.get), "no call site anywhere"),
        ("F3", (["src/b.rs"], FIX.get), "empty PER_PROCESS class"),
        ("F4", (["src/z.rs"], {"src/z.rs": "#[cfg(test)]\nmod t { }\nfn after() {}"}.get),
         "a #[cfg(test)] file not ending in a closing brace"),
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
    print(f"shared-root-fixture --self-test: {len(rows)} row(s), {failed} failed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()
    try:
        res = census(rust_files(), read_text)
    except Floor as exc:
        print(f"shared-root-fixture: FLOOR: {exc}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(res, indent=2, sort_keys=True))
    else:
        report(res)
    return 0


if __name__ == "__main__":
    sys.exit(main())
