#!/usr/bin/env python3
"""Attribute the post-construction static-fold residue to the pass(es) that cause it.

`UNUSED-BITS-OF-SIGNAL.4a1b`, decision `0122` §(D).

`dynamic_decision_operand_prob` removes every constant decision operand **at the
builders** — proved directly by `dynamic_decision_operand_never_builds_a_constant_decision_operand`
in `src/gen/cone.rs`. A residue nonetheless survives into the finished module,
because `finalize_generated_module` runs cleanup passes that can canonicalize a
structurally dep-bearing but *semantically* constant operand back into a
`Node::Constant`. This mode says **which** passes do it.

WHY A VERDICT CANNOT ANSWER THIS, AND WHY THAT MATTERS MORE THAN THE ANSWER
---------------------------------------------------------------------------
The first attribution published from this experiment was WRONG, and it was wrong
in a way no amount of care would have caught — only a different experiment does.

It was inferred from *"disabling any one pass does not silence the defect, and
disabling all four does"*, and read as **four redundant causes**. That inference
does not follow: the same observation holds when only **two** of the four are
causes, which is the truth here. The discriminating experiment is not
`disable one` — it is **`leave one active`**.

The second attempt made the opposite error. It ran the leave-one-active sweep
against the repository's own **pass/fail** test, which asserts a *reduction*
(`treated < control`). Disabling a cleanup pass moves **both** arms, so that test
stays green whether the residue is 5 or 0, and the sweep reported *"no pass is
sufficient"* — a third wrong answer, from a green test.

Hence the rule this mode is built on: **the count is the subject; a verdict is
not.** Every configuration below is reported as the measured pair
`(control, treated)`, never as a pass or a fail.

THE FLOOR
---------
A configuration that prints no measurement is a **hard failure** (exit 2), never
a zero. A missing number and a measured zero are the same character on a
terminal and opposite facts, and this experiment's whole subject is a count that
is sometimes legitimately 0.

NOT A GATE. It builds a binary, mutates a tracked file and shells out to cargo;
the exit code is instrument health, never repository compliance.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SUBJECT = "src/ir/compact.rs"
NEGATIVE_CONTROL = ROOT / "scripts" / "negative_control.sh"
TEST = "dynamic_decision_operand_reduces"

# The candidate passes `finalize_generated_module` runs after every builder.
# Derived from that function rather than remembered: see `--self-test` row S1.
CANDIDATES = [
    "fold_proven_gates",
    "flatten_posthoc_associative_gates",
    "fold_mixed_associative_constants",
    "merge_equivalent_gates",
]

MEASURE_RE = re.compile(r"control\s+(\d+)\s*->\s*treated\s+(\d+)")


class ProbeError(RuntimeError):
    """A floor tripped: the experiment did not run, so no number may be published."""


def _run(cmd: list[str], **kw) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, **kw)


def _disable_expr(passes: list[str]) -> str:
    alt = "|".join(passes)
    return (
        rf"s/pub fn ({alt})\(m: &mut Module\) -> u32 \{{"
        r"/pub fn $1(m: \&mut Module) -> u32 { if true { return 0; }/g"
    )


def measure(disabled: list[str]) -> tuple[int, int]:
    """Return `(control, treated)` with `disabled` passes short-circuited.

    Mutation and restore are delegated to `negative_control.sh`, which owns the
    backup, the no-op refusal (exit 9) and a mode-fidelity-checked restore. This
    script deliberately does not hand-roll either — see
    `scripts/hand_rolled_restore_census.py`.
    """
    applied = False
    try:
        if disabled:
            res = _run(
                [str(NEGATIVE_CONTROL), "apply", SUBJECT, _disable_expr(disabled)]
            )
            if res.returncode != 0:
                raise ProbeError(
                    f"apply failed for {disabled} (exit {res.returncode}): "
                    f"{res.stderr.strip()[:200]}"
                )
            applied = True
        run = _run(
            ["cargo", "test", "--test", "pipeline", TEST, "--", "--nocapture"]
        )
        hit = MEASURE_RE.search(run.stdout + run.stderr)
        if not hit:
            raise ProbeError(
                f"no measurement printed for disabled={disabled or ['<none>']}. "
                "A configuration that prints nothing is a FLOOR, not a zero — the "
                f"test may have failed to build. cargo exit {run.returncode}."
            )
        return int(hit.group(1)), int(hit.group(2))
    finally:
        if applied:
            res = _run([str(NEGATIVE_CONTROL), "restore", SUBJECT])
            if res.returncode != 0:
                # Loud: a failed restore leaves a mutated tracked file behind.
                print(
                    f"static-fold-attribution: RESTORE FAILED for {SUBJECT}: "
                    f"{res.stderr.strip()[:300]}",
                    file=sys.stderr,
                )


def self_test() -> int:
    """Floors that must hold before any figure is published."""
    rows: list[tuple[str, bool, str]] = []

    src = (ROOT / "src" / "gen" / "module.rs").read_text(encoding="utf-8")
    fin = src[src.index("fn finalize_generated_module") :][:4000]
    missing = [p for p in CANDIDATES if p not in fin]
    rows.append(
        (
            "S1 every candidate is really run by finalize_generated_module",
            not missing,
            f"missing: {missing}" if missing else "all four present",
        )
    )

    expr = _disable_expr(["fold_proven_gates"])
    rows.append(
        (
            "S2 the disable expression targets a real definition",
            "pub fn fold_proven_gates(m: &mut Module) -> u32 {"
            in (ROOT / SUBJECT).read_text(encoding="utf-8"),
            "definition present in the subject",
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
    rows.append(
        (
            "S5 the measurement regex reads BOTH arms",
            MEASURE_RE.search("control 258 -> treated 5").groups() == ("258", "5"),
            "control and treated parsed separately",
        )
    )

    for name, ok, detail in rows:
        print(f"{'PASS' if ok else 'FAIL'}  {name}  ({detail})")
    bad = sum(1 for _, ok, _ in rows if not ok)
    print(f"static-fold-attribution self-test: {len(rows) - bad}/{len(rows)} PASS")
    return 0 if bad == 0 else 2


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument(
        "--quick",
        action="store_true",
        help="baseline + leave-one-active only (skips the single-disable arm)",
    )
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    configs: list[tuple[str, list[str]]] = [("baseline (all candidates active)", [])]
    if not args.quick:
        for p in CANDIDATES:
            configs.append((f"disabled: {p}", [p]))
    for keep in CANDIDATES:
        configs.append(
            (f"ONLY {keep} active", [p for p in CANDIDATES if p != keep])
        )
    configs.append(("all candidates disabled", list(CANDIDATES)))

    results = []
    try:
        for label, disabled in configs:
            control, treated = measure(disabled)
            results.append(
                {"config": label, "disabled": disabled, "control": control, "treated": treated}
            )
            if not args.json:
                print(f"  {label:<48} control {control:>4} -> treated {treated:>3}")
    except ProbeError as exc:
        print(f"static-fold-attribution: FLOOR: {exc}", file=sys.stderr)
        return 2

    # A pass is a CAUSE iff the residue survives with it as the only one active.
    baseline = next(r for r in results if not r["disabled"])["treated"]
    causes = [
        r["config"].removeprefix("ONLY ").removesuffix(" active")
        for r in results
        if r["config"].startswith("ONLY ") and r["treated"] > 0
    ]
    verdict = {
        "baseline_treated": baseline,
        "causes": causes,
        "non_causes": [p for p in CANDIDATES if p not in causes],
    }

    if args.json:
        print(json.dumps({"results": results, "verdict": verdict}, indent=2))
    else:
        print()
        print(f"  CAUSES (residue survives with only this pass active): {causes or 'none'}")
        print(f"  NOT causes: {verdict['non_causes']}")
        print(
            "  Read the COUNTS, not a verdict: a pass/fail test on this subject "
            "moves both arms and cannot attribute."
        )
    return 0


if __name__ == "__main__":
    sys.exit(main())
