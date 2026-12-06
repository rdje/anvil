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
and each individual substitution must match exactly once. A missing or
ambiguous target makes the whole product zero and trips the control's
exit-9 refusal. A measurement is accepted after the producing test succeeds.

NOT A GATE. It builds a binary, mutates two tracked files and shells out to
cargo; the exit code is instrument health, never repository compliance.
"""

from __future__ import annotations

import argparse
import json
import os
import pathlib
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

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
    ("fold_equal_literal_muxes", COMPACT, "return 0;"),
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
    "count_gates": "read-only trace audit — takes `&Module` and counts gates",
    "count_orphan_gates": "read-only audit — takes `&Module` and returns a count",
    "check_module_ir": "test-only validator — reads the module through `&Module`",
    FINALIZE: "the function under inspection itself",
}

# `--attribute-intern`. `.1` published a MECHANISM sentence — that the aggregate is a
# value the arena does not hold, appended at its end. `intern_constant` has TWO
# branches and `max_ast_instances` defaults to **1**, so the reuse branch (return
# `vec.last()`, the most recently created instance of that width/value) fires whenever
# the value already exists, and it too can outrank the gate. `197 of 197 operands are
# Constant` is satisfied by both, which is `0122` §(D)'s does-not-discriminate failure.
# This mode measures the split at the call site instead of reasoning it.
INTERN_SITE = "let (cid, _is_new) = m.intern_constant(width, const_acc);"
INTERN_PROBE_EXPR = (
    r"s/let \(cid, _is_new\) = m\.intern_constant\(width, const_acc\);"
    r"/let (cid, _is_new) = m.intern_constant(width, const_acc); "
    r"{ let same: Vec<NodeId> = m.nodes.iter().enumerate()"
    r".filter(|(_, n)| matches!(n, Node::Constant { width: w, value: v } "
    r"if *w == width \&\& *v == const_acc)).map(|(i, _)| i as NodeId).collect(); "
    r'eprintln!("ir_node_order_intern is_new={} cid={} gate={} outranks={} '
    r'same={} max_same={}", _is_new, cid, node_id, cid > node_id, same.len(), '
    r"same.iter().copied().max().unwrap_or(cid)); }/gs"
)
INTERN_LINE_RE = re.compile(
    r"ir_node_order_intern is_new=(true|false) cid=(\d+) gate=(\d+) "
    r"outranks=(true|false) same=(\d+) max_same=(\d+)"
)

MEASURE_RE = re.compile(
    r"ir_node_order census:\s+modules\s+(\d+)/(\d+)\s+"
    r"gates\s+(\d+)/(\d+)\s+operands\s+(\d+)/(\d+)"
)
WITNESS_RE = re.compile(r"ir_node_order witness:\s+(.+)")


class ProbeError(RuntimeError):
    """A floor tripped: the experiment did not run, so no number may be published."""


# Set by `--seed-start`; forwarded to the census test, whose window is a SAMPLE.
SEED_START: int | None = None

# Every child gets a deadline, per `0126`: on this workstation a freshly built
# binary can stall **before `main`** in `_dyld_start` at zero CPU while
# `syspolicyd` validates it, and a loop without a deadline waits forever. A
# timeout here is a FLOOR — it raises `ProbeError`, so the configuration is
# recorded UNMEASURABLE and never prints a digit. This loop runs `cargo test`
# once per configuration, which is exactly the shape `0126` names as unprotected.
CHILD_TIMEOUT_S = 900


def _run(cmd: list[str], **kw) -> subprocess.CompletedProcess:
    env = None
    if SEED_START is not None:
        env = dict(os.environ, IR_NODE_ORDER_SEED_START=str(SEED_START))
    try:
        return subprocess.run(
            cmd,
            cwd=ROOT,
            capture_output=True,
            text=True,
            env=env,
            timeout=CHILD_TIMEOUT_S,
            **kw,
        )
    except subprocess.TimeoutExpired as exc:
        raise ProbeError(
            f"`{' '.join(cmd[:4])}` did not finish within {CHILD_TIMEOUT_S}s. "
            "A stalled run and a clean sweep publish the same number, so this is a "
            "FLOOR and not a measurement — see decision 0126 (a freshly built "
            "binary can stall before `main` at zero CPU)."
        ) from exc


def _disable_exprs(names: list[str]) -> dict[str, str]:
    """One perl expression per file, disabling every named pass in it.

    Substitutions are combined with `*` rather than `;` on purpose. `eval`
    returns its last statement, so a `;`-joined expression would report only the
    last substitution's count and a part that matched nothing would pass the
    no-op refusal unnoticed. A product of per-pass match checks is zero if
    any pass is absent or has duplicate definitions.
    """
    by_file: dict[str, list[str]] = {}
    for name in names:
        file, ret = next((f, r) for (n, f, r) in CANDIDATES if n == name)
        expr = rf"(s/\bfn ({re.escape(name)})\b([^\{{]*)\{{/fn $1$2\{{ if true {{ {ret} }}/gs == 1)"
        by_file.setdefault(file, []).append(expr)
    return {file: " * ".join(parts) for file, parts in by_file.items()}


def _read_measurement(run: subprocess.CompletedProcess, disabled: list[str]) -> dict:
    output = run.stdout + run.stderr
    hit = MEASURE_RE.search(output)
    if run.returncode != 0 or not hit:
        raise ProbeError(
            f"no successful measurement for disabled={disabled or ['<none>']}. "
            f"cargo exit {run.returncode}. Tail: {output.strip()[-400:]}"
        )
    witness = WITNESS_RE.search(output)
    counts = [int(value) for value in hit.groups()]
    return {
        "violating_modules": counts[0],
        "modules": counts[1],
        "violating_gates": counts[2],
        "gates": counts[3],
        "violating_operands": counts[4],
        "operands": counts[5],
        "witness": witness.group(1).strip() if witness else None,
    }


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
        return _read_measurement(run, disabled)
    finally:
        for file in applied:
            res = _run([str(NEGATIVE_CONTROL), "restore", file])
            if res.returncode != 0:
                print(
                    f"ir-node-order-attribution: RESTORE FAILED for {file}: "
                    f"{res.stderr.strip()[:300]}",
                    file=sys.stderr,
                )


def attribute_intern() -> int:
    """Measure which `intern_constant` branch installs the outranking operand.

    The probe prints one line per aggregate `fold_mixed_associative_constants`
    installs, carrying `is_new` and whether the returned id outranks the gate. It
    is deliberately reported ALONGSIDE the census figure rather than instead of
    it: the probe sees installs at pass time, the census sees violations in the
    FINISHED module, and the passes between them remove some. A split that did
    not reconcile with 197 would be a number from another population.
    """
    applied = False
    try:
        res = _run([str(NEGATIVE_CONTROL), "apply", COMPACT, INTERN_PROBE_EXPR])
        if res.returncode != 0:
            raise ProbeError(
                f"apply failed for the intern probe (exit {res.returncode}): "
                f"{res.stderr.strip()[:300]}"
            )
        applied = True
        run = _run(["cargo", "test", "--test", "pipeline", TEST, "--", "--nocapture"])
        measurement = _read_measurement(run, [])
        out = run.stdout + run.stderr
        rows = INTERN_LINE_RE.findall(out)
        if not rows:
            raise ProbeError(
                f"the intern probe printed no install line. Tail: {out.strip()[-400:]}"
            )
    finally:
        if applied:
            r = _run([str(NEGATIVE_CONTROL), "restore", COMPACT])
            if r.returncode != 0:
                print(
                    f"ir-node-order-attribution: RESTORE FAILED for {COMPACT}: "
                    f"{r.stderr.strip()[:300]}",
                    file=sys.stderr,
                )

    installs = len(rows)
    outranking = [r for r in rows if r[3] == "true"]
    fresh = [r for r in outranking if r[0] == "true"]
    reused = [r for r in outranking if r[0] == "false"]
    # Does the dedup table hand back the NEWEST duplicate? `vec.last()` is the
    # table's last entry, and `rebuild_instance_tables` repopulates it from the
    # arena in ascending id order WITHOUT applying the cap — so the reading is
    # that `last` means highest id. This measures it instead.
    newest = [r for r in reused if r[1] == r[5]]
    multi = [r for r in reused if int(r[4]) > 1]
    surviving = measurement["violating_gates"]

    print(f"  aggregate installs                        {installs}")
    print(f"  ... whose returned id OUTRANKS its gate   {len(outranking)}")
    print(f"      via a FRESH append    (is_new=true)   {len(fresh)}")
    print(f"      via dedup-table REUSE (is_new=false)  {len(reused)}")
    print(f"          ... where the key has >1 instance {len(multi)}")
    print(f"          ... where the reused id is the HIGHEST of its key"
          f"        {len(newest)}")
    print(f"  violating gates in the FINISHED module    {surviving}")
    print()
    print(
        "  The last row is a DIFFERENT POPULATION from the ones above it and the "
        "gap is not an error: those count installs (the pass runs three times per "
        "module), this counts violating gates in the finished module, and later "
        "passes remove some. Read the split, never the difference."
    )
    return 0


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


def _called_in_finalize(body: str) -> set[str]:
    """Every function `finalize_generated_module` calls, comments removed.

    Comment text is stripped first, or the extraction reads English: an earlier
    revision classified `audit`, `correspondence` and `warning` as callees
    because the body's prose contains the words `audit (Rule 18)` and
    `correspondence (e.g. ...)`.
    """
    body = re.sub(r"//[^\n]*", "", body)
    body = re.sub(r"#\[cfg\([^\]]*\)\]", "", body)
    return {
        name
        for name in re.findall(r"\b([a-z_][a-z0-9_]*)\s*\(", body)
        if name not in _NOT_A_CALL
    }


def self_test() -> int:
    """Floors that must hold before any figure is published."""
    rows: list[tuple[str, bool, str]] = []
    called = _called_in_finalize(_finalize_body())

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

    sample = "ir_node_order census: modules 35/40 gates 197/37809 operands 197/113077"
    for label, code, output in (
        ("S4 a successful command without a census line is unusable", 0, ""),
        ("S4b a failed test's census line is unusable", 101, sample),
    ):
        try:
            _read_measurement(subprocess.CompletedProcess([], code, "", output), [])
        except ProbeError as error:
            rows.append((label, f"cargo exit {code}" in str(error), "measurement refused"))
        else:
            rows.append((label, False, "returned a measurement"))

    measured = _read_measurement(subprocess.CompletedProcess([], 0, "", sample), [])
    rows.append(
        (
            "S5 the measurement regex reads all THREE numerator/denominator pairs",
            measured == {
                "violating_modules": 35, "modules": 40,
                "violating_gates": 197, "gates": 37809,
                "violating_operands": 197, "operands": 113077,
                "witness": None,
            },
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

    rows.append(
        (
            "S6b cfg attributes disappear and unclassified calls remain visible",
            _called_in_finalize("#[cfg(test)]\ncheck_module_ir(m);\nnew_pass(m);")
            == {"check_module_ir", "new_pass"},
            "the attribute is metadata and both calls remain in the inventory",
        )
    )

    # Both functions return u32. A single shared substitution used to match
    # either one and accept a partial change.
    scratch = ROOT / ".cache" / "scratch"
    scratch.mkdir(parents=True, exist_ok=True)
    with TemporaryDirectory(dir=scratch, prefix="ir-node-order-selftest.") as tmp:
        fixture = pathlib.Path(tmp) / "subject.rs"
        fixture_arg = str(fixture.relative_to(ROOT))
        env = dict(os.environ, NEGATIVE_CONTROL_BACKUP_DIR=str(fixture.parent / "backups"))
        first = "pub fn fold_proven_gates(m: &mut Module) -> u32 { 7 }\n"
        second = "pub fn fold_equal_literal_muxes(m: &mut Module) -> u32 { 9 }\n"
        expr = _disable_exprs(["fold_proven_gates", "fold_equal_literal_muxes"])[COMPACT]
        for label, original, want in (
            ("S7 both requested passes are disabled and restored", first + second, 0),
            ("S7b one missing pass refuses the partial change", first, 9),
            ("S7c a duplicate definition refuses the ambiguous change", first + second * 2, 9),
        ):
            fixture.write_text(original, encoding="utf-8")
            command = [str(NEGATIVE_CONTROL), "apply", fixture_arg, expr]
            applied = subprocess.run(command, cwd=ROOT, env=env, capture_output=True)
            changed = fixture.read_text(encoding="utf-8")
            expected_changes = changed.count("if true { return 0; }") == 2 if want == 0 else changed == original
            restored = True
            if applied.returncode == 0:
                status = subprocess.run([str(NEGATIVE_CONTROL), "restore", fixture_arg],
                                        cwd=ROOT, env=env, capture_output=True).returncode
                restored = status == 0 and fixture.read_text(encoding="utf-8") == original
            rows.append((label, applied.returncode == want and expected_changes and restored,
                         f"apply exit {applied.returncode}, expected {want}"))

    rows.append(
        (
            "S8 the intern probe targets the real call site, verbatim",
            INTERN_SITE in (ROOT / COMPACT).read_text(encoding="utf-8"),
            f"`{INTERN_SITE}` present in {COMPACT}",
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
        "--attribute-intern",
        action="store_true",
        help="measure which intern_constant branch installs the outranking operand",
    )
    ap.add_argument(
        "--quick",
        action="store_true",
        help="baseline + leave-one-active + all-disabled (skips the disable-one arm)",
    )
    ap.add_argument(
        "--seed-start",
        type=int,
        default=None,
        help="move the census window (default 0); the window is a sample, not the population",
    )
    ap.add_argument(
        "--only",
        default=None,
        help="restrict the per-pass arms to candidates whose name contains this",
    )
    args = ap.parse_args()

    global SEED_START
    SEED_START = args.seed_start

    if args.self_test:
        return self_test()

    if args.attribute_intern:
        try:
            return attribute_intern()
        except ProbeError as exc:
            print(f"ir-node-order-attribution: FLOOR: {exc}", file=sys.stderr)
            return 2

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
