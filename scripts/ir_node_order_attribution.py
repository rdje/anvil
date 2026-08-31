#!/usr/bin/env python3
"""Measure the IR node-order violation population, and attribute it to a pass.

`IR-NODE-ORDER-CLAIM.1`.

`ir::compact::compact_node_ids` justifies its order-preserving remap with a
parenthesised *"(IR invariant)"* — that a `Gate`'s operands always carry a
strictly smaller `NodeId` than the gate itself. `IR-NODE-ORDER-CLAIM.0` measured
that false on the **default** artifact at two seeds and said, in the leaf, that
two instances are not a population. This instrument is the population, and the
attribution of what produces it.

THE COUNT IS THE SUBJECT; A VERDICT IS NOT
------------------------------------------
Every configuration below is reported as the measured triple
`(violating modules/modules, violating gates/gates, violating operands/operands)`
— never as a pass or a fail. The rule is `0122` §(D)'s, learned at a cost of
three wrong answers on a neighbouring class: a pass/fail oracle collapses the
two arms it is meant to separate, and a cleanup pass moves *both* of them.

WHY ALL THREE ARMS, NOT JUST `leave one active`
-----------------------------------------------
`disable one` alone cannot attribute: it establishes only that no candidate is
*necessary*, which is compatible with one cause and with four. `leave one
active` establishes which candidates are *sufficient in isolation*. Both are
reported, because in a pipeline they answer different questions and neither
subsumes the other:

  * a pass can be **sufficient alone** — it produces the violation with nothing
    else running;
  * a pass can be **necessary in context** and produce nothing alone, because an
    earlier pass creates the precondition it acts on. `leave one active` scores
    such a pass `0` and is not wrong to; it is answering the isolation question.

Reporting one arm and calling it *the* attribution is exactly the inference
`0122` §(D) records as wrong.

THE FLOOR
---------
A configuration that prints no measurement is a **hard failure** (exit 2), never
a zero: a missing number and a measured `0` are the same character on a terminal
and opposite facts, and this instrument's subject is a count that can legitimately
be `0`. The producing test carries its own floor — it asserts the gate and operand
**denominators** are non-zero — so a scan that matched nothing cannot report the
same comfortable `0` as a clean tree.

A multi-pass disable expression is built as a **product** of its substitutions,
so a part that matches nothing makes the whole count `0` and trips
`negative_control.sh`'s exit-9 no-op refusal. Every requested disable must land,
or the configuration does not run.

NOT A GATE. It builds a binary, mutates two tracked files and shells out to
cargo; the exit code is instrument health, never repository compliance.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
NEGATIVE_CONTROL = ROOT / "scripts" / "negative_control.sh"
TEST = "ir_node_order_violation_census"

COMPACT = "src/ir/compact.rs"
GEN = "src/gen/module.rs"
FINALIZE = "finalize_generated_module"

# Every pass `finalize_generated_module` runs that can change a `Node::Gate`'s
# operand list, or the length or order of `m.nodes`. Membership is DERIVED from
# that function rather than remembered (`--self-test` rows S1 and S6): S1 asserts
# each name below is really called there, and S6 asserts the function calls
# nothing outside this set except the declared read-only exclusions — so a pass
# added to the pipeline tomorrow trips the floor instead of being silently
# excluded from the experiment.
#
# (name, file, early-return statement matching the function's return type)
CANDIDATES: list[tuple[str, str, str]] = [
    ("summarize_flop_mux_metadata", GEN, "return;"),
    ("fold_proven_gates", COMPACT, "return 0;"),
    ("flatten_posthoc_associative_gates", COMPACT, "return 0;"),
    ("fold_mixed_associative_constants", COMPACT, "return 0;"),
    ("merge_equivalent_gates", COMPACT, "return 0;"),
    ("merge_equivalent_flops", COMPACT, "return 0;"),
    ("merge_bisimilar_flops", COMPACT, "return 0;"),
    ("merge_equivalent_fsms", COMPACT, "return 0;"),
    ("repair_constant_output_roots", GEN, "return 0;"),
    ("repair_static_fold_decision_operands", GEN, "return (0, 0);"),
    ("repair_profiled_input_coverage", GEN, "return 0;"),
    ("compact_node_ids", COMPACT, "return 0;"),
    ("shrink_primary_inputs_to_live_width", GEN, "return;"),
    ("prune_unused_input_ports", GEN, "return;"),
    ("enforce_planned_interface_profile", GEN, "return 0;"),
]

CANDIDATE_NAMES = [c[0] for c in CANDIDATES]

# Called by `finalize_generated_module` and deliberately NOT a candidate, with
# the reason. S6 holds this list against the function, so an exclusion is a
# recorded decision rather than an omission nobody can see.
NON_CANDIDATES = {
    "count_orphan_gates": "read-only audit — takes `&Module` and returns a count",
    FINALIZE: "the function under inspection itself",
}

MEASURE_RE = re.compile(
    r"ir_node_order census:\s+modules\s+(\d+)/(\d+)\s+"
    r"gates\s+(\d+)/(\d+)\s+operands\s+(\d+)/(\d+)"
)
WITNESS_RE = re.compile(r"ir_node_order witness:\s+(.+)")


class ProbeError(RuntimeError):
    """A floor tripped: the experiment did not run, so no number may be published."""


def _run(cmd: list[str], **kw) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, **kw)


def _disable_exprs(names: list[str]) -> dict[str, str]:
    """One perl expression per file, disabling every named pass in it.

    Substitutions are combined with `*` rather than `;` on purpose. `eval`
    returns its last statement, so a `;`-joined expression would report only the
    last substitution's count and a part that matched nothing would pass the
    no-op refusal unnoticed. A product is zero if any factor is zero, so
    `negative_control.sh` exits 9 unless EVERY requested disable landed.
    """
    by_file: dict[str, list[str]] = {}
    for name in names:
        file, ret = next((f, r) for (n, f, r) in CANDIDATES if n == name)
        by_file.setdefault(file, []).append(f"{name}\x00{ret}")

    exprs: dict[str, str] = {}
    for file, tagged in by_file.items():
        by_ret: dict[str, list[str]] = {}
        for entry in tagged:
            name, ret = entry.split("\x00")
            by_ret.setdefault(ret, []).append(name)
        parts = []
        for ret, group in sorted(by_ret.items()):
            alt = "|".join(sorted(group))
            parts.append(
                rf"(s/\bfn ({alt})\b([^\{{]*)\{{/fn $1$2\{{ if true {{ {ret} }}/gs)"
            )
        exprs[file] = " * ".join(parts)
    return exprs


def measure(disabled: list[str]) -> dict:
    """Return the census counts with `disabled` passes short-circuited.

    Mutation and restore are delegated to `negative_control.sh`, which owns the
    backup, the no-op refusal (exit 9) and a mode-fidelity-checked restore. This
    script deliberately hand-rolls neither — see
    `scripts/hand_rolled_restore_census.py`.
    """
    applied: list[str] = []
    try:
        for file, expr in _disable_exprs(disabled).items():
            res = _run([str(NEGATIVE_CONTROL), "apply", file, expr])
            if res.returncode != 0:
                raise ProbeError(
                    f"apply failed for {file} (exit {res.returncode}) with "
                    f"disabled={disabled}: {res.stderr.strip()[:300]}"
                )
            applied.append(file)
        run = _run(["cargo", "test", "--test", "pipeline", TEST, "--", "--nocapture"])
        hit = MEASURE_RE.search(run.stdout + run.stderr)
        if not hit:
            raise ProbeError(
                f"no measurement printed for disabled={disabled or ['<none>']}. "
                "A configuration that prints nothing is a FLOOR, not a zero — the "
                f"test may have failed to build or panicked. cargo exit {run.returncode}. "
                f"tail: {(run.stdout + run.stderr).strip()[-400:]}"
            )
        w = WITNESS_RE.search(run.stdout + run.stderr)
        g = [int(x) for x in hit.groups()]
        return {
            "violating_modules": g[0],
            "modules": g[1],
            "violating_gates": g[2],
            "gates": g[3],
            "violating_operands": g[4],
            "operands": g[5],
            "witness": w.group(1).strip() if w else None,
        }
    finally:
        for file in applied:
            res = _run([str(NEGATIVE_CONTROL), "restore", file])
            if res.returncode != 0:
                print(
                    f"ir-node-order-attribution: RESTORE FAILED for {file}: "
                    f"{res.stderr.strip()[:300]}",
                    file=sys.stderr,
                )


def _finalize_body() -> str:
    src = (ROOT / GEN).read_text(encoding="utf-8")
    start = src.index(f"fn {FINALIZE}")
    # The function body ends at the first column-0 `}` after its opening line.
    end = src.index("\n}\n", start)
    return src[start:end]


# Rust keywords and expression forms that are followed by `(` without being a
# call. A LANGUAGE list, not a hand-tuned pass list: nothing here can quietly
# absorb a newly added pass.
_NOT_A_CALL = {
    "let", "if", "else", "for", "while", "loop", "match", "return", "fn", "pub",
    "in", "as", "and", "or", "not", "use", "mod", "impl", "struct", "enum",
    "const", "static", "move", "ref", "mut", "where", "unsafe", "crate", "self",
}


def _called_in_finalize() -> set[str]:
    """Every function `finalize_generated_module` calls, comments removed.

    Comment text is stripped first, or the extraction reads English: an earlier
    revision classified `audit`, `correspondence` and `warning` as callees
    because the body's prose contains the words `audit (Rule 18)` and
    `correspondence (e.g. ...)`.
    """
    body = re.sub(r"//[^\n]*", "", _finalize_body())
    return {
        name
        for name in re.findall(r"\b([a-z_][a-z0-9_]*)\s*\(", body)
        if name not in _NOT_A_CALL
    }


def self_test() -> int:
    """Floors that must hold before any figure is published."""
    rows: list[tuple[str, bool, str]] = []
    called = _called_in_finalize()

    missing = [n for n in CANDIDATE_NAMES if n not in called]
    rows.append(
        (
            f"S1 every candidate is really run by {FINALIZE}",
            not missing,
            f"missing: {missing}" if missing else f"all {len(CANDIDATE_NAMES)} present",
        )
    )

    bad_defs = [
        f"{n} in {f}"
        for (n, f, _) in CANDIDATES
        if not re.search(rf"\bfn {n}\b", (ROOT / f).read_text(encoding="utf-8"))
    ]
    rows.append(
        (
            "S2 every disable expression targets a real definition",
            not bad_defs,
            f"not found: {bad_defs}" if bad_defs else "all definitions present",
        )
    )

    rows.append(
        (
            "S3 mutation and restore are delegated, not hand-rolled",
            NEGATIVE_CONTROL.exists(),
            str(NEGATIVE_CONTROL.relative_to(ROOT)),
        )
    )

    rows.append(
        (
            "S4 an empty cargo output trips the floor rather than reading as 0",
            MEASURE_RE.search("") is None,
            "no measurement in empty output",
        )
    )

    sample = "ir_node_order census: modules 35/40 gates 197/37809 operands 197/113077"
    rows.append(
        (
            "S5 the measurement regex reads all THREE numerator/denominator pairs",
            MEASURE_RE.search(sample).groups()
            == ("35", "40", "197", "37809", "197", "113077"),
            "modules, gates and operands parsed separately",
        )
    )

    # The candidate set is COMPLETE with respect to the pipeline, not merely
    # non-empty: anything `finalize_generated_module` calls is either a candidate
    # or a declared exclusion. A pass added tomorrow lands here, not in silence.
    known = set(CANDIDATE_NAMES) | set(NON_CANDIDATES)
    # Language and logging constructs are not passes.
    ignore = {"len", "is_none", "is_empty", "unwrap", "clone", "iter", "pub", "ot"}
    strays = sorted(called - known - ignore)
    rows.append(
        (
            f"S6 {FINALIZE} calls nothing outside the candidate set and the declared exclusions",
            not strays,
            f"unclassified: {strays}" if strays else f"{len(known)} classified",
        )
    )

    # A multi-pass disable must fail closed. Built on a scratch fixture so no
    # tracked file is touched by the self-test.
    fixture_dir = ROOT / ".cache" / "scratch" / "ir-node-order-selftest"
    fixture_dir.mkdir(parents=True, exist_ok=True)
    fixture = fixture_dir / "subject.rs"
    fixture.write_text("pub fn fold_proven_gates(m: &mut Module) -> u32 { 0 }\n")
    good = _disable_exprs(["fold_proven_gates"])[COMPACT]
    bogus = f"{good} * (s/\\bfn no_such_pass_at_all\\b([^\\{{]*)\\{{/x/gs)"
    rel = str(fixture.relative_to(ROOT))
    ok_exit = _run([str(NEGATIVE_CONTROL), "apply", rel, good]).returncode
    _run([str(NEGATIVE_CONTROL), "restore", rel])
    bad_exit = _run([str(NEGATIVE_CONTROL), "apply", rel, bogus]).returncode
    if bad_exit == 0:
        _run([str(NEGATIVE_CONTROL), "restore", rel])
    rows.append(
        (
            "S7 a disable expression with one non-matching part trips the exit-9 no-op refusal",
            ok_exit == 0 and bad_exit == 9,
            f"landing expr exit {ok_exit}, one-bogus-part expr exit {bad_exit}",
        )
    )

    for name, ok, detail in rows:
        print(f"{'PASS' if ok else 'FAIL'}  {name}  ({detail})")
    bad = sum(1 for _, ok, _ in rows if not ok)
    print(f"ir-node-order-attribution self-test: {len(rows) - bad}/{len(rows)} PASS")
    return 0 if bad == 0 else 2


def _fmt(r: dict) -> str:
    return (
        f"modules {r['violating_modules']:>3}/{r['modules']:<3} "
        f"gates {r['violating_gates']:>5}/{r['gates']:<6} "
        f"operands {r['violating_operands']:>5}/{r['operands']}"
    )


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument(
        "--quick",
        action="store_true",
        help="baseline + leave-one-active + all-disabled (skips the disable-one arm)",
    )
    ap.add_argument(
        "--only",
        default=None,
        help="restrict the per-pass arms to candidates whose name contains this",
    )
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    picked = [
        n for n in CANDIDATE_NAMES if args.only is None or args.only in n
    ]
    if not picked:
        print(f"no candidate matches --only {args.only!r}", file=sys.stderr)
        return 2

    configs: list[tuple[str, list[str]]] = [("baseline (all candidates active)", [])]
    if not args.quick:
        for p in picked:
            configs.append((f"disabled: {p}", [p]))
    for keep in picked:
        configs.append(
            (f"ONLY {keep} active", [p for p in CANDIDATE_NAMES if p != keep])
        )
    configs.append(("all candidates disabled", list(CANDIDATE_NAMES)))

    # A configuration that cannot be measured is recorded as UNMEASURABLE and the
    # sweep continues, rather than aborting the whole table on the first one. The
    # floor is unchanged in the way that matters: no unmeasurable configuration
    # ever prints a digit, and any of them makes the run exit 2.
    results = []
    unmeasurable = []
    for label, disabled in configs:
        try:
            r = measure(disabled)
        except ProbeError as exc:
            unmeasurable.append((label, str(exc)))
            results.append({"config": label, "disabled": disabled, "unmeasurable": str(exc)})
            if not args.json:
                print(f"  {label:<52} UNMEASURABLE")
            continue
        results.append({"config": label, "disabled": disabled, **r})
        if not args.json:
            print(f"  {label:<52} {_fmt(r)}")

    if "unmeasurable" in results[0]:
        print(
            "ir-node-order-attribution: FLOOR: the BASELINE did not measure, so "
            f"nothing below has a reference: {results[0]['unmeasurable']}",
            file=sys.stderr,
        )
        return 2

    baseline = results[0]
    sufficient_alone = [
        r["config"].removeprefix("ONLY ").removesuffix(" active")
        for r in results
        if r["config"].startswith("ONLY ") and r.get("violating_gates", 0) > 0
    ]
    necessary = [
        r["config"].removeprefix("disabled: ")
        for r in results
        if r["config"].startswith("disabled: ")
        and "violating_gates" in r
        and r["violating_gates"] < baseline["violating_gates"]
    ]
    verdict = {
        "baseline_violating_gates": baseline["violating_gates"],
        "baseline_gates": baseline["gates"],
        "sufficient_alone": sufficient_alone,
        "reduces_when_disabled": necessary if not args.quick else None,
    }

    if args.json:
        print(json.dumps({"results": results, "verdict": verdict}, indent=2))
    else:
        print()
        print(f"  SUFFICIENT ALONE (violation survives with only this pass active): "
              f"{sufficient_alone or 'none'}")
        if not args.quick:
            print(f"  REDUCES THE COUNT WHEN DISABLED: {necessary or 'none'}")
        print(
            "  Read the COUNTS, not a verdict. A pass that is 0 alone and reduces "
            "the count when disabled is a producer IN CONTEXT — it needs an "
            "earlier pass to create what it acts on."
        )
        for label, why in unmeasurable:
            print(f"  UNMEASURABLE: {label} — {why}", file=sys.stderr)
    return 2 if unmeasurable else 0


if __name__ == "__main__":
    sys.exit(main())
