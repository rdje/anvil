#!/usr/bin/env python3
"""Measure the post-construction static-fold residue on the DEFAULT population.

`UNUSED-BITS-OF-SIGNAL.4a1a`.

`dynamic_decision_operand_prob` (`.4a1`) stops every *builder* from giving a
`CaseMux` / `CasezMux` / `ForFold` a `Node::Constant` decision operand. A residue
survives anyway, because `finalize_generated_module`'s cleanup passes
canonicalize a structurally dep-bearing but *semantically* constant operand back
into a `Node::Constant` after every builder has finished. `.4a1` measured that
residue as **5**, and `.4a1b` re-derived it — but both measured it on the
`dynamic_decision_operand_reduces_static_folds_end_to_end` **fixture**, which
forces one block motif at a time at probability `1.0`. That is not the population
ANVIL emits at default knobs, and `.4a1a`'s acceptance says so in terms:

    STATE THE SHARE ON THE REAL CORPUS rather than reusing the fixture number.

This mode is that measurement.

WHAT IT READS, AND WHY BOTH HALVES COME FROM ONE RUN
----------------------------------------------------
Numerator: `module_metrics.num_statically_folded_{case_mux,casez_mux,for_fold}_blocks`
-- landed at `.4a2`, derived through `emit::sv::resolve_static_structured_gate`,
which is the function the emitter itself renders from.

Denominator: `coverage_readout.gate_kind_histogram` -- `Metrics::gates_by_kind`,
the count of `Node::Gate` per `GateOp` in the **resulting IR**.

Both are produced by walks over the same finished `Module` inside a **single**
`anvil --introspect` invocation, so there is no "did the two runs agree?"
assumption to be wrong about -- the property `.3` engineered its own join for.

THE DENOMINATOR IS NOT `num_case_mux_blocks`, AND THE OUTPUT SAYS SO
--------------------------------------------------------------------
`num_case_mux_blocks` / `num_casez_mux_blocks` / `num_for_fold_blocks` count
blocks **BUILT** -- incremented once per builder call, including calls whose
interned node was a duplicate and calls whose node was later merged or compacted
away. The folded counter's population is the gates **PRESENT** in the finished
IR. The two differ by a wide margin (measured 6,971 built against 3,720 present
on this corpus), so dividing one by the other is a ratio of two different sets --
`0071` §(d)'s *"a number taken from a surface other than the one being
reported"*. This census therefore prints **built, present and folded** side by
side and divides only by `present`.

FLOORS (exit 2 -- a floor is a refusal to publish, never a zero)
----------------------------------------------------------------
* a document missing any of the three fold fields, or the histogram;
* an empty corpus, or an arm whose `present` is 0;
* a control arm whose `folded` is 0 -- there would be nothing to reduce, so the
  comparison could not discriminate;
* `folded > present` for any op in any module -- the two surfaces would disagree
  about the population, which means the denominator is the wrong set.

NOT A GATE. It shells out to a built binary; the exit code is instrument health,
never repository compliance.
"""

from __future__ import annotations

import argparse
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BINARY = ROOT / "target" / "release" / "anvil"
EMIT_SV = ROOT / "src" / "emit" / "sv.rs"
METRICS_RS = ROOT / "src" / "metrics.rs"
COMPACT_RS = "src/ir/compact.rs"
NEGATIVE_CONTROL = ROOT / "scripts" / "negative_control.sh"

KNOB = "dynamic-decision-operand-prob"

# The three ops `resolve_static_structured_gate` can fold, keyed by the metric
# suffix `.4a2` minted. The histogram key(s) each maps to are DERIVED from
# `gate_kind_name` below rather than copied, because `ForFold` renders as four
# sub-kinds (`for_fold_xor`, ...) while the fold counter groups them as one.
FOLD_OPS = ("case_mux", "casez_mux", "for_fold")
FOLD_FIELD = "num_statically_folded_{op}_blocks"
BUILT_FIELD = "num_{op}_blocks"

# The two passes `.4a1b` attributed the residue to (`0122` §(D)). Each is
# individually sufficient; the other two candidates are not causes.
CAUSAL_PASSES = ("fold_proven_gates", "merge_equivalent_gates")


class ProbeError(RuntimeError):
    """A floor tripped: the experiment did not run, so no number may be published."""


def _run(cmd: list[str], **kw) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, **kw)


def gate_kind_names() -> dict[str, list[str]]:
    """Derive each fold op's histogram key(s) from `gate_kind_name` in the emitter.

    Never copied: `ForFold`'s four sub-kinds are minted by the emitter and a
    hard-coded list would go stale the day a fifth is added -- silently, by
    under-counting the denominator, which is the direction that flatters the
    result.
    """
    src = EMIT_SV.read_text(encoding="utf-8")
    body = re.search(
        r"fn gate_kind_name\(op: GateOp\) -> &'static str \{(.*?)\n\}",
        src,
        re.S,
    )
    if not body:
        raise ProbeError(
            f"could not locate `gate_kind_name` in {EMIT_SV.relative_to(ROOT)}; "
            "the histogram keys are derived from it and must not be guessed"
        )
    names = re.findall(r'"([a-z_0-9]+)"', body.group(1))
    mapping: dict[str, list[str]] = {}
    for op in FOLD_OPS:
        if op == "for_fold":
            keys = sorted(n for n in names if n.startswith("for_fold"))
        else:
            keys = [n for n in names if n == op]
        if not keys:
            raise ProbeError(
                f"`gate_kind_name` names no histogram key for `{op}` -- the "
                "denominator cannot be derived, so nothing is published"
            )
        mapping[op] = keys
    return mapping


def introspect(seed: int, prob: float | None) -> dict:
    if not BINARY.exists():
        raise ProbeError(
            f"{BINARY.relative_to(ROOT)} is absent -- run `cargo build --release` first"
        )
    cmd = [str(BINARY), "--seed", str(seed), "--introspect"]
    if prob is not None:
        cmd += [f"--{KNOB}", str(prob)]
    res = _run(cmd)
    if res.returncode != 0:
        raise ProbeError(
            f"anvil exited {res.returncode} at seed {seed}: {res.stderr.strip()[-300:]}"
        )
    try:
        return json.loads(res.stdout)["introspection"]
    except (json.JSONDecodeError, KeyError) as exc:
        raise ProbeError(f"unparseable introspection at seed {seed}: {exc}") from exc


def read_module(doc: dict, keys: dict[str, list[str]], seed: int) -> dict:
    """Extract (built, present, folded) per op from ONE introspection document."""
    metrics = doc.get("module_metrics")
    if not isinstance(metrics, dict):
        raise ProbeError(f"seed {seed}: no `module_metrics` in the document")
    readout = doc.get("coverage_readout")
    if not isinstance(readout, dict) or "gate_kind_histogram" not in readout:
        raise ProbeError(
            f"seed {seed}: no `gate_kind_histogram` -- the denominator's source is "
            "absent, and an absent denominator is not a denominator of 0"
        )
    histogram = readout["gate_kind_histogram"]
    out = {"built": {}, "present": {}, "folded": {}}
    for op in FOLD_OPS:
        fold_key = FOLD_FIELD.format(op=op)
        built_key = BUILT_FIELD.format(op=op)
        for key in (fold_key, built_key):
            if key not in metrics:
                raise ProbeError(
                    f"seed {seed}: `{key}` is absent from `module_metrics`. A missing "
                    "number and a measured 0 are the same character and opposite "
                    "facts, so this is a floor rather than a zero."
                )
        folded = int(metrics[fold_key])
        present = sum(int(histogram.get(k, 0)) for k in keys[op])
        if folded > present:
            raise ProbeError(
                f"seed {seed}: {op} folded={folded} exceeds present={present}. The "
                "numerator and denominator disagree about the population, which "
                "means the denominator is the wrong set -- no share is published."
            )
        out["built"][op] = int(metrics[built_key])
        out["present"][op] = present
        out["folded"][op] = folded
    return out


def sweep(seeds: range, prob: float | None, keys: dict[str, list[str]]) -> dict:
    totals = {k: dict.fromkeys(FOLD_OPS, 0) for k in ("built", "present", "folded")}
    modules = 0
    modules_with_folds = 0
    for seed in seeds:
        row = read_module(introspect(seed, prob), keys, seed)
        modules += 1
        if sum(row["folded"].values()):
            modules_with_folds += 1
        for kind in totals:
            for op in FOLD_OPS:
                totals[kind][op] += row[kind][op]
    if modules == 0:
        raise ProbeError("empty corpus -- no module was measured")
    present = sum(totals["present"].values())
    if present == 0:
        raise ProbeError(
            "no structured gate is present in the finished IR of any module; the "
            "corpus cannot measure a fold share"
        )
    return {
        "modules": modules,
        "modules_with_folds": modules_with_folds,
        "built": totals["built"],
        "present": totals["present"],
        "folded": totals["folded"],
        "built_total": sum(totals["built"].values()),
        "present_total": present,
        "folded_total": sum(totals["folded"].values()),
        "folded_share_pct": 100.0 * sum(totals["folded"].values()) / present,
    }


def _disable_expr(passes: tuple[str, ...]) -> str:
    alt = "|".join(passes)
    return (
        rf"s/pub fn ({alt})\(m: &mut Module\) -> u32 \{{"
        r"/pub fn $1(m: \&mut Module) -> u32 { if true { return 0; }/g"
    )


def attribution_arm(seeds: range, keys: dict[str, list[str]]) -> dict:
    """Treated arm with the two causal passes short-circuited.

    The claim under test is that the residue is **entirely** post-construction:
    with the builders constrained AND the two passes disabled, no structured gate
    should be foldable at all. Reported as the measured count, never as a verdict
    -- `0122` §(D)'s rule, because a pass/fail oracle collapses the two arms it
    is meant to separate.

    Mutation and restore are delegated to `negative_control.sh`, which owns the
    backup, the exit-9 no-op refusal and a mode-fidelity-checked restore.
    """
    res = _run([str(NEGATIVE_CONTROL), "apply", COMPACT_RS, _disable_expr(CAUSAL_PASSES)])
    if res.returncode != 0:
        raise ProbeError(
            f"apply failed (exit {res.returncode}): {res.stderr.strip()[:300]}"
        )
    try:
        build = _run(["cargo", "build", "--release"])
        if build.returncode != 0:
            raise ProbeError(
                f"the mutated tree does not build (exit {build.returncode}): "
                f"{build.stderr.strip()[-400:]}"
            )
        return sweep(seeds, 1.0, keys)
    finally:
        restore = _run([str(NEGATIVE_CONTROL), "restore", COMPACT_RS])
        if restore.returncode != 0:
            print(
                f"static-fold-residue: RESTORE FAILED for {COMPACT_RS}: "
                f"{restore.stderr.strip()[:300]}",
                file=sys.stderr,
            )
        else:
            rebuild = _run(["cargo", "build", "--release"])
            if rebuild.returncode != 0:
                print(
                    "static-fold-residue: rebuild after restore FAILED -- "
                    f"{BINARY.relative_to(ROOT)} is now the MUTATED binary",
                    file=sys.stderr,
                )


def render(arms: dict) -> None:
    for label, r in arms.items():
        print(
            f"{label}: modules={r['modules']} built={r['built_total']} "
            f"present={r['present_total']} folded={r['folded_total']} "
            f"({r['folded_share_pct']:.1f} % of present) "
            f"modules_with_folds={r['modules_with_folds']}/{r['modules']}"
        )
        for op in FOLD_OPS:
            print(
                f"    {op:<10} folded {r['folded'][op]:>5} / present "
                f"{r['present'][op]:>5}   (built {r['built'][op]})"
            )
    if "control" in arms and "treated" in arms:
        c, t = arms["control"], arms["treated"]
        print(
            f"\nfold share {c['folded_share_pct']:.1f} % -> "
            f"{t['folded_share_pct']:.1f} % of the structured gates present."
        )
        print(
            "The two arms are DIFFERENT CORPORA: raising the knob draws from the "
            f"RNG, so the populations differ ({c['present_total']} vs "
            f"{t['present_total']} structured gates present). Compare the SHARES, "
            "not the raw counts."
        )


def self_test() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(name: str, ok: bool, note: str = "") -> None:
        rows.append((name, ok, note))

    # S1 — the histogram keys are DERIVED from the emitter, not copied.
    try:
        keys = gate_kind_names()
        row(
            "S1 histogram keys derived from gate_kind_name",
            keys["case_mux"] == ["case_mux"] and len(keys["for_fold"]) >= 2,
            f"for_fold -> {keys['for_fold']}",
        )
    except ProbeError as exc:
        keys = {}
        row("S1 histogram keys derived from gate_kind_name", False, str(exc))

    # S2 — a renamed `gate_kind_name` is a FLOOR, not an empty mapping.
    saved = EMIT_SV
    try:
        globals()["EMIT_SV"] = ROOT / "Cargo.toml"
        try:
            gate_kind_names()
            row("S2 absent gate_kind_name floors", False, "no ProbeError raised")
        except ProbeError:
            row("S2 absent gate_kind_name floors", True)
    finally:
        globals()["EMIT_SV"] = saved

    # S3 — every field this census reads exists in `src/metrics.rs`, so a
    # renamed metric fails here rather than by publishing a zero.
    metrics_src = METRICS_RS.read_text(encoding="utf-8")
    wanted = [FOLD_FIELD.format(op=op) for op in FOLD_OPS]
    wanted += [BUILT_FIELD.format(op=op) for op in FOLD_OPS]
    missing = [f for f in wanted if f not in metrics_src]
    row("S3 every read metric field exists in metrics.rs", not missing, str(missing))

    # S4 — a document missing a fold field is a floor, not a 0.
    doc = {
        "module_metrics": {BUILT_FIELD.format(op=op): 1 for op in FOLD_OPS},
        "coverage_readout": {"gate_kind_histogram": {"case_mux": 1}},
    }
    try:
        read_module(doc, keys or {op: [op] for op in FOLD_OPS}, 0)
        row("S4 missing fold field floors", False, "no ProbeError raised")
    except ProbeError:
        row("S4 missing fold field floors", True)

    # S5 — a document with no histogram is a floor, not a denominator of 0.
    doc = {
        "module_metrics": {
            **{FOLD_FIELD.format(op=op): 0 for op in FOLD_OPS},
            **{BUILT_FIELD.format(op=op): 0 for op in FOLD_OPS},
        },
        "coverage_readout": {},
    }
    try:
        read_module(doc, keys or {op: [op] for op in FOLD_OPS}, 0)
        row("S5 missing histogram floors", False, "no ProbeError raised")
    except ProbeError:
        row("S5 missing histogram floors", True)

    # S6 — folded > present is a floor: it means the denominator is the wrong
    # set, which is exactly the mistake `num_case_mux_blocks` invites.
    doc = {
        "module_metrics": {
            **{FOLD_FIELD.format(op=op): 0 for op in FOLD_OPS},
            **{BUILT_FIELD.format(op=op): 0 for op in FOLD_OPS},
            FOLD_FIELD.format(op="case_mux"): 9,
        },
        "coverage_readout": {"gate_kind_histogram": {"case_mux": 2}},
    }
    try:
        read_module(doc, keys or {op: [op] for op in FOLD_OPS}, 0)
        row("S6 folded>present floors", False, "no ProbeError raised")
    except ProbeError:
        row("S6 folded>present floors", True)

    # S7 — a well-formed document is read without firing any floor, so S4-S6
    # are discriminating rather than always-red.
    doc = {
        "module_metrics": {
            **{FOLD_FIELD.format(op=op): 1 for op in FOLD_OPS},
            **{BUILT_FIELD.format(op=op): 5 for op in FOLD_OPS},
        },
        "coverage_readout": {
            "gate_kind_histogram": {"case_mux": 3, "casez_mux": 3, "for_fold_xor": 3}
        },
    }
    try:
        got = read_module(doc, keys or {op: [op] for op in FOLD_OPS}, 0)
        row(
            "S7 a clean document reads without a floor",
            got["folded"]["case_mux"] == 1 and got["present"]["for_fold"] == 3,
            str(got["present"]),
        )
    except ProbeError as exc:
        row("S7 a clean document reads without a floor", False, str(exc))

    # S8 — the disable expression names both causal passes and nothing else,
    # DERIVED from `finalize_generated_module` rather than remembered.
    finalize = (ROOT / "src" / "gen" / "module.rs").read_text(encoding="utf-8")
    body = re.search(
        r"fn finalize_generated_module\(.*?\n\}\n", finalize, re.S
    )
    named = all(f"{p}(m)" in (body.group(0) if body else "") for p in CAUSAL_PASSES)
    row("S8 both causal passes are called by finalize_generated_module", named)

    # S9 — the mutation target really contains both definitions, so `apply`
    # cannot silently match nothing (the exit-9 class).
    compact_src = (ROOT / COMPACT_RS).read_text(encoding="utf-8")
    both = all(
        f"pub fn {p}(m: &mut Module) -> u32 {{" in compact_src for p in CAUSAL_PASSES
    )
    row("S9 disable expression matches both definitions verbatim", both)

    failed = 0
    for name, ok, note in rows:
        print(f"  [{'ok' if ok else 'FAIL'}] {name}{(' — ' + note) if note else ''}")
        if not ok:
            failed += 1
    print(f"static-fold-residue --self-test: {len(rows) - failed}/{len(rows)} rows ok")
    return 0 if failed == 0 else 1


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--seed-start", type=int, default=1)
    ap.add_argument("--seeds", type=int, default=40, help="modules, one per seed")
    ap.add_argument(
        "--attribute",
        action="store_true",
        help="also run the treated arm with the two causal passes short-circuited",
    )
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        keys = gate_kind_names()
        seeds = range(args.seed_start, args.seed_start + args.seeds)
        arms = {
            "control (knob at its 0.0 default)": sweep(seeds, None, keys),
            "treated (knob at 1.0)": sweep(seeds, 1.0, keys),
        }
        control = arms["control (knob at its 0.0 default)"]
        if control["folded_total"] == 0:
            raise ProbeError(
                "the control arm folds nothing, so the comparison cannot "
                "discriminate -- widen the corpus rather than publish a 0"
            )
        renamed = {"control": control, "treated": arms["treated (knob at 1.0)"]}
        if args.attribute:
            renamed["treated, two causal passes disabled"] = attribution_arm(seeds, keys)
    except ProbeError as exc:
        print(f"static-fold-residue: FLOOR — {exc}", file=sys.stderr)
        return 2

    if args.json:
        print(json.dumps(renamed, indent=2, sort_keys=True))
    else:
        render(renamed)
    return 0


if __name__ == "__main__":
    sys.exit(main())
