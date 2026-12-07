#!/usr/bin/env python3
"""EVERY FIXED SEED WINDOW IN THE TEST SUITE, PARTITIONED BY WHETHER IT HAS A MARGIN AT ALL.

`COVERAGE-WINDOW-MARGIN.1a`. A sweep written `for seed in 0..N` is one of two different
things wearing one syntax, and only one of them has a **margin**:

  EXISTENCE   the loop ACCUMULATES and the assertion runs AFTER it — *"every op in this
              category shows up somewhere in `0..N`"*. `N` is a BUDGET. Shrink it and the
              test can fail with the generator unchanged, so the distance between `N` and the
              worst seed at which the property first holds is a margin that can be SPENT.
  INVARIANT   the assertion runs INSIDE the loop and must hold for every seed. `N` is a
              SAMPLE SIZE. Any `N >= 1` is sound; a smaller `N` samples less and cannot
              manufacture a failure. There is no margin to spend.

`POOL-INDEX-STALENESS.3` spent one of the first kind — five seeds on a window of 32 — with a
change that touched none of the code the test is about, and it surfaced as `red_and` missing
from a category, which is indistinguishable in the assertion's own output from the generator
having LOST the op. This mode says which windows can do that.

THE CRITERION IS DECLARED HERE AND WAS WRITTEN BEFORE ANY COUNT WAS TAKEN, because a
criterion fitted after the numbers are known is fitted to them (`0036` §(c), `0040` §(c)).
Applied to each sweep's ENCLOSING `#[test] fn`, in this order:

  1. a recognized existence condition AFTER the loop               -> EXISTENCE
  2. assertions only INSIDE the loop                                -> INVARIANT
  3. a post-loop rate, paired comparison or full-sample threshold   -> THIRD BUCKET
  4. both existence and third-bucket conditions AFTER the loop      -> MIXED

The third bucket covers conditions with no independent first-hit seed, including
comparisons over whole sweeps and scale-dependent counts. Mixed tests have an
existence condition whose margin can be measured and another condition which
still needs the full calculation. Unrecognized post-loop forms are reported.
The classifier reads conditions in assertion macros, omitting messages and
Rust comments and literals.

ONE REFINEMENT, FIXED IN ADVANCE SO IT CANNOT BE TUNED LATER: a sweep that asserts BOTH
inside and after the loop is classified by its POST-LOOP assertion, because that is the one a
small `N` can starve. The in-loop assertion is sound at any `N` and does not make the sweep
an invariant.

NOT A GATE. The exit code is instrument health — a broken extractor, an unresolvable window,
a sweep the criterion could not reach. Whether anything should WATCH a margin is
`COVERAGE-WINDOW-MARGIN.2`'s ruling, and measuring the margins is `.1b`'s.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

# THE UNIVERSE IS DECLARED, NOT ASSUMED, and it is wider than the tree's registration.
# `.0` counted `for seed in 0..<literal>u64` in `tests/pipeline.rs` and said so; its own open
# question recorded that `src/` unit tests were unswept and that the count was therefore a
# LOWER BOUND. This mode sweeps every tracked `*.rs`, so the bound is closed.
RS_GLOB = "*.rs"
SWEEP = re.compile(r"for\s+seed\s+in\s+0\.\.([A-Za-z0-9_]+)\s*\{")
LITERAL = re.compile(r"^(\d+)(?:u\d+)?$")
CONST = re.compile(r"^\s*const\s+([A-Z][A-Z0-9_]*)\s*:\s*u\d+\s*=\s*(\d+)\s*;")
FN = re.compile(r"^(\s*)(?:pub\s+)?fn\s+([a-z0-9_]+)\s*[(<]")
ASSERTION = re.compile(r"\b(assert|assert_eq|assert_ne|panic|unreachable)\s*!")
NON_CODE = re.compile(
    r"//[^\n]*|(?P<block>/\*)|"
    r'(?P<raw>\b(?:br|cr|r)(?P<fence>\#*)")|"(?:\\[\s\S]|[^"\\])*"|'
    r"'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\n])|[^'\\\n])'"
)
BLOCK_DELIMITER = re.compile(r"/\*|\*/")

# The post-loop assertion's SHAPE. Existential vocabulary first; a hit makes the sweep an
# EXISTENCE sweep. These are the forms this suite actually writes for *"something appeared"*.
# THE WORD BOUNDARY IS PER-ALTERNATIVE, AND A LEADING `\b(` ON THE WHOLE GROUP WAS A BUG
# rather than a style choice. `\b(…|>\s*0\b|…)` requires a word character immediately before
# the alternative that matches — and the character before `>` in `total_fires > 0` is a
# SPACE, with `>` itself non-word, so no boundary exists there and the numeric alternatives
# could never fire. It is provable without looking at any count, which is why fixing it is a
# repair and not a criterion tuned to its own data: the pattern could not match the string
# `total_fires > 0,` for a purely structural reason.
EXISTENTIAL = re.compile(
    r"(\bis_empty|\bcontains|\bis_superset|\bis_subset|\bany\s*\(|\bsaw_|\bseen|\bfound|"
    r"\bat_least|>=\s*[1-9][0-9_]*\b(?!\.)|>\s*(?:0|[1-9][0-9_]*)\b(?!\.))")
# …and the shapes that are POST-LOOP but not existential: a rate, a two-arm comparison, an
# aggregate equality. Reported, never forced.
NON_EXISTENTIAL = re.compile(
    r"\bas\s+f64|/\s*[a-z_]+\s+as|\b(?:[a-z_]\w*_)?(?:rate|ratio)\b|"
    r"\b(?:[a-z_]\w*|\d+)\s+(?:[<>]=?|==|!=)\s+[a-z_]\w*\b|"
    r">=\s*[a-z_]\w*\.len\(\)\s*\*"
)
EXPECTED_SET = re.compile(
    r"\bassert_eq\s*!\s*\(\s*(?:seen|found)(?:_\w+)?\s*,\s*expected(?:_\w+)?\b"
)


class Floor(Exception):
    """The partition cannot be trusted, so no count below means anything (exit 2)."""


def sh(*args: str) -> str:
    p = subprocess.run(args, cwd=ROOT, capture_output=True, text=True)
    if p.returncode != 0:
        raise Floor(f"{' '.join(args[:3])}… exited {p.returncode}")
    return p.stdout


def tracked() -> list[str]:
    return [p for p in sh("git", "ls-files", RS_GLOB).splitlines() if p.endswith(".rs")]


def mask_non_code(source: str) -> str:
    """Keep offsets and line numbers while removing Rust comments and literals."""
    parts = []
    start = 0
    while match := NON_CODE.search(source, start):
        parts.append(source[start:match.start()])
        end = match.end()
        if match["raw"]:
            marker = '"' + match["fence"]
            closer = source.find(marker, end)
            if closer < 0:
                raise Floor("unclosed Rust raw string")
            end = closer + len(marker)
        elif match["block"]:
            depth = 1
            for delimiter in BLOCK_DELIMITER.finditer(source, end):
                depth += 1 if delimiter[0] == "/*" else -1
                if depth == 0:
                    end = delimiter.end()
                    break
            if depth:
                raise Floor("unclosed Rust block comment")
        parts.append(re.sub(r"[^\n]", " ", source[match.start():end]))
        start = end
    parts.append(source[start:])
    return "".join(parts)


def span_of(lines: list[str], start: int) -> int:
    """The index of the closing line in source with comments and literals masked.

    Rust lets a loop body sit at any indent and this suite nests them inside helper `fn`s, so
    an indent-based span would mis-attribute the assertion that decides the whole
    classification. A block that never closes is a FLOOR, not a best guess.
    """
    depth = 0
    for i in range(start, len(lines)):
        depth += lines[i].count("{") - lines[i].count("}")
        if i > start or "{" in lines[i]:
            if depth <= 0:
                return i
    raise Floor(f"the loop opened at line {start + 1} never closes — the extractor is wrong")


def _is_test(lines: list[str], fn_line: int) -> bool:
    """Is the `fn` at `fn_line` a `#[test]`? Walk back over its attribute stack only."""
    for i in range(fn_line - 1, -1, -1):
        s = lines[i].strip()
        if not s:
            continue
        if s.startswith("#["):
            if s.startswith("#[test"):
                return True
            continue
        if s.startswith("//") or s.startswith("///"):
            continue
        return False
    return False


def enclosing_fn(lines: list[str], at: int) -> tuple[str, int, int]:
    """`(name, first_line, last_line)` of the enclosing `#[test] fn` — NOT the innermost one.

    THE CRITERION SAYS `#[test] fn` AND THE FIRST IMPLEMENTATION TOOK THE INNERMOST `fn`,
    which is a different question wherever this suite nests a helper. `memory_rolls` and
    `emission_rolls` are inner `fn`s that RETURN their accumulated counts to the test that
    asserts on them, so scoped to the helper they read as *"asserts nothing at all"* — a
    finding that is really an attribution artefact. Scoped to the test, they are what they
    are. Where no enclosing `#[test]` exists the outermost `fn` is used and the caller can
    see which, because guessing silently is what produced the artefact.
    """
    candidates = []
    for i in range(at, -1, -1):
        m = FN.match(lines[i])
        if not m:
            continue
        end = span_of(lines, i)
        if end >= at:
            candidates.append((m.group(2), i, end))
    if not candidates:
        raise Floor(f"line {at + 1} is inside no `fn` — the extractor is wrong")
    for name, start, end in reversed(candidates):          # outermost first
        if _is_test(lines, start):
            return name, start, end
    return candidates[-1]


def resolve(window: str, lines: list[str], at: int) -> tuple[int | None, str]:
    """`(value, how)` for a window token. A named constant is RESOLVED, never guessed."""
    m = LITERAL.match(window)
    if m:
        return int(m.group(1)), "literal"
    for i in range(at, -1, -1):
        c = CONST.match(lines[i])
        if c and c.group(1) == window:
            return int(c.group(2)), f"const {window} at line {i + 1}"
    return None, f"UNRESOLVED `{window}` — reported, never guessed"


def assertion_condition(source: str, at: int) -> str:
    """Read the first argument of a parenthesized assertion without its message."""
    opening = re.match(r"\s*\(", source[at:])
    if opening is None:
        return ""
    start = at + opening.end()
    depth = 0
    for pos, char in enumerate(source[start:], start):
        if depth == 0 and char in ",)":
            return source[start:pos]
        if char in "([{":
            depth += 1
        elif char in ")]}":
            depth -= 1
    return ""


def classify(body_lines: list[str], after_lines: list[str]) -> tuple[str, str]:
    """The criterion in this module's docstring, applied. `(bucket, why)`."""
    after = "\n".join(after_lines)
    inside = "\n".join(body_lines)
    assertions = list(ASSERTION.finditer(after))
    if not assertions:
        if ASSERTION.search(inside):
            return "invariant", "asserts inside the loop only — N is a sample size"
        return "no-assertion", "no assertion inside OR after the loop — a finding, not a bucket"
    conditions = [
        assertion_condition(after, assertion.end())
        for assertion in assertions
        if assertion[1] == "assert"
    ]
    aggregate = False
    existence = bool(EXPECTED_SET.search(after))
    for condition in conditions:
        if NON_EXISTENTIAL.search(condition):
            aggregate = True
        elif EXISTENTIAL.search(condition):
            existence = True
    if existence and aggregate:
        return "mixed", "post-loop existence and full-window conditions"
    if aggregate:
        return "third", "a post-loop rate, comparison or full-sample threshold"
    if existence:
        return "existence", "accumulates, then asserts something APPEARED — N is a budget"
    return "unclassified", "asserts after the loop, but the criterion reaches neither shape"


def sweeps() -> list[dict]:
    out: list[dict] = []
    for path in tracked():
        with open(os.path.join(ROOT, path), encoding="utf-8") as fh:
            lines = mask_non_code(fh.read()).split("\n")
        for i, line in enumerate(lines):
            m = SWEEP.search(line)
            if not m:
                continue
            close = span_of(lines, i)
            fn_name, fn_start, fn_end = enclosing_fn(lines, i)
            value, how = resolve(m.group(1), lines, i)
            # THE "AFTER" REGION ENDS AT THE NEXT SWEEP IN THE SAME `fn`, and that is a
            # scoping repair rather than a tuned window. Four `#[test] fn`s here hold TWO
            # sweeps each, so a region running to the end of the test swallows the SECOND
            # loop's body and reads its in-loop assertions as the first loop's post-loop
            # ones — attributing one sweep's verdict to another sweep's code. Provable
            # without any count: a region that contains another loop is the wrong region.
            # The cost is stated rather than hidden: a test that accumulates in BOTH loops
            # and asserts once at the very end has its FIRST sweep truncated away from that
            # assertion, so such a sweep lands in the residue and is ruled by reading.
            nxt = next((j for j in range(close + 1, fn_end + 1) if SWEEP.search(lines[j])),
                       fn_end + 1)
            bucket, why = classify(lines[i + 1: close], lines[close + 1: nxt])
            shared = sum(1 for j in range(fn_start, fn_end + 1) if SWEEP.search(lines[j]))
            out.append({"path": path, "line": i + 1, "fn": fn_name, "window": m.group(1),
                        "value": value, "resolved": how, "bucket": bucket, "why": why,
                        "sweeps_in_fn": shared})
    return out


def report(rows: list[dict], as_json: bool) -> int:
    if as_json:
        json.dump({"sweeps": rows}, sys.stdout, indent=2, sort_keys=True)
        print()
        return 0
    buckets: dict[str, list[dict]] = {}
    for r in rows:
        buckets.setdefault(r["bucket"], []).append(r)
    files = sorted({r["path"] for r in rows})
    named = [r for r in rows if r["resolved"] != "literal"]
    print(f"seed-window partition — {len(rows)} sweep(s) over {len(files)} tracked file(s)\n")
    for path in files:
        n = sum(1 for r in rows if r["path"] == path)
        print(f"  {n:>3}  {path}")
    print(f"\n  {len(rows) - len(named):>3}  literal window(s)")
    print(f"  {len(named):>3}  NAMED window(s) — resolved, never guessed:")
    for r in named:
        print(f"       {r['path']}:{r['line']}  {r['fn']}  {r['window']} = "
              f"{r['value']}  ({r['resolved']})")
    print("\n== THE PARTITION == the criterion is this module's docstring, written first\n")
    for key, label in (("existence", "EXISTENCE   N is a BUDGET — has a margin"),
                       ("invariant", "INVARIANT   N is a SAMPLE SIZE — no margin"),
                       ("third", "THIRD       a rate / comparison / aggregate — reported"),
                       ("mixed", "MIXED       an existence condition and a full-window condition"),
                       ("unclassified", "UNCLASSIFIED  the criterion reached neither shape"),
                       ("no-assertion", "NO-ASSERTION  asserts nothing at all — a finding")):
        got = buckets.get(key, [])
        pct = 100 * len(got) / len(rows) if rows else 0
        print(f"  {len(got):>3}  ({pct:5.1f} %)  {label}")
    for key in ("existence", "third", "mixed", "unclassified", "no-assertion"):
        got = buckets.get(key, [])
        if not got:
            continue
        print(f"\n== {key.upper()} == ({len(got)})")
        for r in sorted(got, key=lambda r: (r["path"], r["line"])):
            w = r["value"] if r["value"] is not None else "?"
            print(f"  {r['path']}:{r['line']:<6} N={str(w):<5} {r['fn']}")
            print(f"        {r['why']}")
    print("\nNOT A GATE: the exit code is instrument health. `.1b` measures the EXISTENCE "
          "windows' worst first-hit seed; `.2` rules the treatment.")
    return 0


def self_test() -> int:
    """Can the criterion FIRE on each shape, and does it stay SILENT on the others?"""
    rows, failed = [], 0

    def row(rid: str, ok: bool, desc: str) -> None:
        nonlocal failed
        rows.append(rid)
        if not ok:
            failed += 1
        print(f"  [{'PASS' if ok else 'FAIL'}] {rid:<3} {desc}")

    def bucket(body: list[str], after: list[str]) -> str:
        return classify(body, after)[0]

    row("S1", bucket(["    let x = f(seed);", "    saw.insert(x);"],
                     ["    assert!(!saw.is_empty());"]) == "existence",
        "accumulate-then-assert-appeared → EXISTENCE")
    row("S2", bucket(["    assert_eq!(f(seed), g(seed));"], ["    }"]) == "invariant",
        "assert INSIDE the loop only → INVARIANT")
    row("S3", bucket(["    assert!(f(seed));", "    saw.insert(seed);"],
                     ["    assert!(saw.contains(&3));"]) == "existence",
        "…and asserting BOTH is classified by the POST-LOOP one (the refinement)")
    row("S4", bucket(["    fires += r;"],
                     ["    let rate = fires as f64 / n as f64;",
                      "    assert!(rate > 0.5);"]) == "third",
        "a post-loop RATE is the third bucket, not existence")
    row("S5", bucket(["    let _ = f(seed);"], ["    let x = 1;"]) == "no-assertion",
        "a sweep asserting nothing at all is a FINDING, not a bucket")

    # THE RESOLVER: a named window is resolved from its own `const`, never guessed.
    lines = ["    const W: u64 = 24;", "    for seed in 0..W {"]
    row("S6", resolve("W", lines, 1) == (24, "const W at line 1"),
        "a named window resolves from its own const")
    row("S7", resolve("MISSING", lines, 1)[0] is None,
        "…and an unresolvable one returns None rather than a guess")
    row("S8", resolve("32u64", lines, 1) == (32, "literal"), "a literal resolves as itself")

    # THE SPAN IS BRACE-MATCHED, so a nested block cannot end the loop early.
    src = ["for seed in 0..4 {", "    if x {", "    }", "}", "after"]
    row("S9", span_of(src, 0) == 3, "the loop span is brace-matched across a nested block")

    # THE LIVE FLOOR: an empty universe reads exactly like a suite with no fixed windows.
    live = sweeps()
    row("S10", len(live) > 0, f"the live tree yields {len(live)} sweep(s) — a zero here would "
        "be a broken extractor, not a clean suite")
    row("S11", all(r["value"] is not None for r in live),
        "every live window RESOLVES (an unresolved one is reported, and there are none)")

    rust = r'''
    for seed in 0..6u64 {
        let name = format!("}} {value}");
        let marker = '}';
        let sample = br##"for seed in 0..6u64 { assert!(saw); "##;
        /* ignore } /* nested { */ still } */
        assert!(sample.contains(&marker));
    }
    assert!(total >= strategies.len() * 6);
'''
    masked = mask_non_code(rust)
    lines = masked.split("\n")
    close = span_of(lines, 1)
    row("S12", len(masked) == len(rust) and close == 7
        and len(SWEEP.findall(masked)) == 1,
        "format strings, chars, raw strings and nested comments do not move the loop")
    row("S13", bucket(lines[2:close], lines[close + 1:]) == "third",
        "a count scaling with the number of cases is a full-sample threshold")
    row("S14", bucket([], ["assert!(control > 0);", "assert!(treated < control);"]) == "mixed",
        "a positive control does not hide a separate paired comparison")
    row("S15", bucket([], ["assert!(gate_count >= 2);", "assert!(bits_checked > 50_000);"])
        == "existence", "fixed integer floors are independent of the window bound")
    row("S16", bucket([], ["assert!(projected * 2 >= total);"]) == "third",
        "a fraction written as multiplication still needs the full sample")
    message = mask_non_code('assert!(treated < control, "saw_artifacts, attempts > 0");')
    row("S17", bucket([], [message]) == "third",
        "a diagnostic message cannot add an existence condition")
    packed = "packed_aggregate_is_default_off_and_projects_when_forced_on"
    row("S18", [r["bucket"] for r in live if r["fn"] == packed] == ["invariant", "third"],
        "the live packed-aggregate sweeps have their own scope and assertion shape")
    comparisons = {
        "dynamic_decision_operand_reduces_static_folds_end_to_end",
        "static_fold_counter_falls_when_the_dynamic_decision_operand_knob_is_raised",
    }
    row("S19", {r["fn"]: r["bucket"] for r in live if r["fn"] in comparisons}
        == dict.fromkeys(comparisons, "mixed"),
        "both live paired fold comparisons retain the independent positive control")
    row("S20", bucket([], ["assert_eq!(seen_ops, expected_ops);"]) == "existence"
        and bucket([], ["assert_eq!(sample_count, expected_count);"]) == "unclassified",
        "the accumulated set comparison is recognized without treating all equality as existence")

    print(f"\n{len(rows) - failed}/{len(rows)} row(s) passed")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    if args.self_test:
        return self_test()
    rows = sweeps()
    if not rows:
        raise Floor("ZERO fixed seed windows over the tracked Rust sources — the extractor "
                    "matched nothing, which reads exactly like a suite that samples none")
    unresolved = [r for r in rows if r["value"] is None]
    if unresolved and len(unresolved) == len(rows):
        raise Floor("NO window resolved at all — the constant resolver is broken")
    return report(rows, args.json)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Floor as exc:
        print(f"seed-window-partition: FLOOR: {exc}", file=sys.stderr)
        sys.exit(2)
