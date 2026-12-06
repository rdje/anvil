#!/usr/bin/env python3
"""Replay the shared OR-bound decision on default seeds 1 through 200."""

from collections import Counter
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile


ROOT = Path(__file__).resolve().parents[1]
REVISION = "d41aa307"
SCRATCH = ROOT / ".cache/scratch/or-bound-census"
COMPARE_OPS = {"eq", "neq", "lt", "le", "gt", "ge"}
REPAIR_COUNTS = {"root_repairs", "decision_repairs", "skipped_repairs"}
TOGGLE = "ANVIL_CORPUS_TIGHT_OR"


def replace(path: Path, before: str, after: str) -> None:
    source = path.read_text(encoding="utf-8")
    if source.count(before) != 1:
        raise ValueError(f"Probe anchor must occur once in {path.name}")
    path.write_text(source.replace(before, after), encoding="utf-8")


def instrument(source: Path) -> None:
    replace(
        source / "gen/cone/semantic.rs",
        "                                    BitwiseBound::AllOnes => all_ones,",
        """                                    BitwiseBound::AllOnes => {
                                        static CORPUS_TIGHT_OR: std::sync::OnceLock<bool> =
                                            std::sync::OnceLock::new();
                                        if *CORPUS_TIGHT_OR.get_or_init(|| {
                                            std::env::var_os("ANVIL_CORPUS_TIGHT_OR").is_some()
                                        }) {
                                            covering_mask(&live, 0) & all_ones
                                        } else {
                                            all_ones
                                        }
                                    },""",
    )
    replace(
        source / "gen/cone/primitives.rs",
        """    if let Some(value) = obvious_unsigned_compare_result(m, op, lhs, rhs) {
        return make_constant(m, pool, 1, value);
    }""",
        """    if let Some(value) = obvious_unsigned_compare_result(m, op, lhs, rhs) {
        eprintln!("OR_CORPUS early_fold {op:?}");
        return make_constant(m, pool, 1, value);
    }
    eprintln!("OR_CORPUS early_keep {op:?}");""",
    )
    replace(
        source / "ir/compact.rs",
        """                m.nodes[node_id as usize] = Node::Constant { width, value };
                simplified += 1;""",
        """                m.nodes[node_id as usize] = Node::Constant { width, value };
                eprintln!("OR_CORPUS late_fold {op:?}");
                simplified += 1;""",
    )
    replace(
        source / "gen/module.rs",
        "    let repaired_constant_drives = repair_constant_output_roots(g, m, pool);",
        """    let repaired_constant_drives = repair_constant_output_roots(g, m, pool);
    eprintln!("OR_CORPUS root_repairs {repaired_constant_drives}");""",
    )
    replace(
        source / "gen/module.rs",
        "        repair_static_fold_decision_operands(g, m, pool, decision_fallback_pool);",
        """        repair_static_fold_decision_operands(g, m, pool, decision_fallback_pool);
    eprintln!("OR_CORPUS decision_repairs {repaired_decision_operands}");
    eprintln!("OR_CORPUS skipped_repairs {skipped_decision_operands}");""",
    )


def build(work: Path, env: dict[str, str]) -> Path:
    source = work / "source"
    source.mkdir()
    archived = subprocess.check_output(
        ["git", "archive", REVISION, "--", "Cargo.toml", "Cargo.lock", "src"], cwd=ROOT,
    )
    with tarfile.open(fileobj=io.BytesIO(archived), mode="r:") as archive:
        archive.extractall(source, filter="data")
    instrument(source / "src")
    target = SCRATCH / "target"
    build_env = {**env, "CARGO_TARGET_DIR": str(target), "CARGO_BUILD_JOBS": "1"}
    build_env.setdefault("CARGO_HOME", str(ROOT / ".cache/scratch/cargo-home"))
    with (work / "build.log").open("w") as log:
        subprocess.run(["cargo", "+1.98.0", "build", "--release", "--locked", "--bin", "anvil"],
                       cwd=source, env=build_env, stdout=log, stderr=subprocess.STDOUT,
                       timeout=600, check=True)
    return target / "release/anvil"


def run(
    binary: Path, seed: int, env: dict[str, str], *, measure: bool
) -> subprocess.CompletedProcess:
    command = [str(binary), "--seed", str(seed)]
    if measure:
        command.append("--metrics")
    return subprocess.run(command, env=env, capture_output=True, timeout=30, check=True)


def read_metrics(result: subprocess.CompletedProcess) -> dict:
    prelude, marker, payload = result.stderr.decode().partition("\n{\n")
    if not marker:
        raise ValueError("The instrumented generator did not emit metrics")
    metrics = json.loads("{\n" + payload)
    counts = Counter()
    for line in prelude.splitlines():
        if not line.startswith("OR_CORPUS "):
            continue
        _, action, detail = line.split(maxsplit=2)
        if action in REPAIR_COUNTS:
            counts[action] += int(detail)
        elif action in {"early_fold", "early_keep", "late_fold"}:
            counts[action] += 1
            if action == "late_fold" and detail.lower() in COMPARE_OPS:
                counts["late_comparison_folds"] += 1
        else:
            raise ValueError(f"Unrecognized count: {action}")
    kinds = metrics["gates_by_kind"]
    if sum(kinds.values()) != metrics["num_gates"] or not REPAIR_COUNTS <= counts.keys():
        raise ValueError("The gate inventory or repair counters are incomplete")
    counts["emitted_comparisons"] = sum(kinds.get(op, 0) for op in COMPARE_OPS)
    counts["emitted_gates"] = metrics["num_gates"]
    counts["emitted_flops"] = metrics["num_flops"]
    counts["nodes_compacted"] = metrics["nodes_compacted"]
    return {
        "rtl_sha256": hashlib.sha256(result.stdout).hexdigest(),
        "counts": dict(counts),
        "gate_counts": kinds,
        "ports": (metrics["num_inputs"], metrics["num_outputs"]),
    }


def main() -> None:
    SCRATCH.mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="run-", dir=SCRATCH))
    tmp = work / "tmp"
    tmp.mkdir()
    env = {**os.environ, "TMPDIR": str(tmp)}
    env.pop(TOGGLE, None)
    print(f"OR-bound comparison: {work.relative_to(ROOT)}", flush=True)
    reference = ROOT / "target/release/anvil"
    if not reference.is_file():
        raise FileNotFoundError("Build target/release/anvil at the measured revision first")
    probe = build(work, env)
    totals = {side: Counter() for side in ("current", "tight")}
    kinds = {side: Counter() for side in totals}
    report = []
    moved = []
    changed_port_counts = []
    for seed in range(1, 201):
        current = run(probe, seed, env, measure=True)
        reference_rtl = run(reference, seed, env, measure=False).stdout
        if current.stdout != reference_rtl:
            raise ValueError(f"Seed {seed} does not match the reference generator")
        tight = run(probe, seed, {**env, TOGGLE: "1"}, measure=True)
        variants = {"current": read_metrics(current), "tight": read_metrics(tight)}
        report.append({"seed": seed, **variants})
        if current.stdout != tight.stdout:
            moved.append(seed)
        if variants["current"]["ports"] != variants["tight"]["ports"]:
            changed_port_counts.append(seed)
        for side, record in variants.items():
            totals[side].update(record["counts"])
            kinds[side].update(record["gate_counts"])

    path = work / "report.json"
    path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(f"Changed RTL ({len(moved)} seeds): {moved}")
    print(f"Changed port counts ({len(changed_port_counts)} seeds): {changed_port_counts}")
    print(f"{'Count':26} {'Current':>7} {'Tight':>7}")
    for source in (totals, kinds):
        for key in sorted(source["current"].keys() | source["tight"].keys()):
            print(f"{key:26} {source['current'][key]:7} {source['tight'][key]:7}")
    print(f"Report: {path.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
