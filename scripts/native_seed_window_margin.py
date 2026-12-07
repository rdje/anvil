#!/usr/bin/env python3
"""Replay native seed sweeps at their original and doubled bounds in scratch."""

import json
import os
import re
import subprocess
from pathlib import Path
from tempfile import mkdtemp
from time import monotonic

ROOT = Path(__file__).resolve().parents[1]
SCRATCH = ROOT / ".cache" / "scratch"
PIPELINE = "tests/pipeline.rs"
DOUBLED = "ANVIL_NATIVE_MARGIN_DOUBLE"

# Each observation sits beside the native input it reports. Exact anchors give
# the probe an error when the test changes shape instead of measuring a guess.
PROBES = {
    PIPELINE: {
        "slice_and_concat_are_selectable_surfaces_across_all_strategies": (
            64, 1, {
                "if saw_slice && saw_concat {": (
                    'eprintln!("margin|{seed}|{strategy:?}|{saw_slice}|{saw_concat}");\n'
                    "            if saw_slice && saw_concat {"
                ),
            },
        ),
        "packed_aggregate_is_default_off_and_projects_when_forced_on": (
            6, 2, {
                "total_projected += 1;": (
                    'eprintln!("margin|{seed}|{strategy:?}|projected");\n'
                    "            total_projected += 1;"
                ),
            },
        ),
        "array_packed_aggregate_selected_with_uniform_widths": (
            12, 1, {
                "saw_array += 1;": (
                    'eprintln!("margin|{seed}|{strategy:?}|array");\n'
                    "            saw_array += 1;"
                ),
            },
        ),
        "fsm_block_is_default_off_and_constructs_when_forced_on": (
            6, 2, {
                "match fsm.encoding {": (
                    'eprintln!("margin|{seed}|{strategy:?}|{:?}", fsm.encoding);\n'
                    "            match fsm.encoding {"
                ),
            },
        ),
        "fsm_block_matches_probed_template_and_is_factorization_opaque": (
            6, 1, {
                "match fsm.encoding {": (
                    'eprintln!("margin|{seed}|{strategy:?}/{fl:?}|{:?}", fsm.encoding);\n'
                    "                match fsm.encoding {"
                ),
            },
        ),
        "width_parameterization_instances_override_at_multiple_values": (
            4, 1, {
                "distinct_values.insert(*value);": (
                    'eprintln!("margin|{seed}|{strategy:?}|{value}");\n'
                    "                    distinct_values.insert(*value);"
                ),
            },
        ),
        "dynamic_decision_operand_reduces_static_folds_end_to_end": (
            8, 1, {
                "let off = Generator::new(cfg(0.0)).generate_module();": (
                    "let (previous_control, previous_treated) = (control_folds, treated_folds);\n"
                    "                let off = Generator::new(cfg(0.0)).generate_module();"
                ),
                "treated_folds += foldable_structured_gates(&on).len();": (
                    "treated_folds += foldable_structured_gates(&on).len();\n"
                    '                eprintln!("margin|{seed}|{label}/{strategy:?}|{}|{}",\n'
                    "                    control_folds - previous_control, treated_folds - previous_treated);"
                ),
            },
        ),
        "static_fold_counter_falls_when_the_dynamic_decision_operand_knob_is_raised": (
            8, 1, {
                "control += folds(&Generator::new(cfg(0.0)).generate_module());": (
                    "let control_folds = folds(&Generator::new(cfg(0.0)).generate_module());\n"
                    "                control += control_folds;"
                ),
                "treated += folds(&Generator::new(cfg(1.0)).generate_module());": (
                    "let treated_folds = folds(&Generator::new(cfg(1.0)).generate_module());\n"
                    "                treated += treated_folds;\n"
                    '                eprintln!("margin|{seed}|{_label}/{strategy:?}|{control_folds}|{treated_folds}");'
                ),
            },
        ),
    },
    "src/emit/sv.rs": {
        "static_fold_counter_agrees_with_the_emitted_text": (
            8, 1, {
                "let (mut case_mux, mut casez_mux, mut for_fold)": (
                    "let previous_structured = total_structured;\n"
                    "                    let (mut case_mux, mut casez_mux, mut for_fold)"
                ),
                "total_folded += case_mux + casez_mux + for_fold;": (
                    "let folded = case_mux + casez_mux + for_fold;\n"
                    "                    total_folded += folded;\n"
                    '                    eprintln!("margin|{seed}|{label}/{strategy:?}|{}|{folded}",\n'
                    "                        total_structured - previous_structured);"
                ),
            },
        ),
    },
    "src/gen/cone.rs": {
        "dynamic_decision_operand_never_builds_a_constant_decision_operand": (
            8, 1, {
                "control += build(0.0, seed);": (
                    "let control_count = build(0.0, seed);\n"
                    "            control += control_count;\n"
                    '            eprintln!("margin|{seed}|direct-builders|{control_count}");'
                ),
            },
        ),
    },
}


def instrument(source: str, name: str, bound: int, loops: int, observations: dict) -> str:
    pattern = rf"^(?P<indent> *)fn {name}\(\) \{{\n.*?^(?P=indent)\}}"
    matches = list(re.finditer(pattern, source, re.MULTILINE | re.DOTALL))
    if len(matches) != 1:
        raise ValueError(f"{name}: expected one test body")
    test = matches[0]
    original = test[0]
    loop = f"for seed in 0..{bound}u64 {{"
    if original.count(loop) != loops or original.count("for seed in ") != loops:
        raise ValueError(f"{name}: expected {loops} seed loops with bound {bound}")
    new_loop = (
        f'for seed in 0..({bound}u64 * if std::env::var_os("{DOUBLED}").is_some() '
        "{ 2 } else { 1 }) {"
    )
    body = original.replace(loop, new_loop)
    for anchor, observation in observations.items():
        if body.count(anchor) != 1:
            raise ValueError(f"{name}: expected one observation point {anchor!r}")
        body = body.replace(anchor, observation, 1)
    return source[:test.start()] + body + source[test.end():]


def main() -> None:
    SCRATCH.mkdir(parents=True, exist_ok=True)
    run = Path(mkdtemp(prefix="native-seed-window.", dir=SCRATCH))
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    print(f"Native seed window records for {revision}: {run.relative_to(ROOT)}", flush=True)
    archive = run / "source.tar"
    subprocess.run(["git", "archive", revision, "-o", str(archive)], cwd=ROOT, check=True)
    subprocess.run(["tar", "-xf", str(archive)], cwd=run, check=True)
    archive.unlink()

    for path, probes in PROBES.items():
        file = run / path
        source = file.read_text(encoding="utf-8")
        for name, (bound, loops, observations) in probes.items():
            source = instrument(source, name, bound, loops, observations)
        file.write_text(source, encoding="utf-8")

    target = run / "target"
    env = {
        **os.environ,
        "TMPDIR": str(run),
        "CARGO_HOME": str(SCRATCH / "cargo-home"),
        "CARGO_TARGET_DIR": str(target),
        "CARGO_BUILD_JOBS": "1",
        "CARGO_NET_OFFLINE": "true",
        "RUST_TEST_THREADS": "1",
    }
    env.pop(DOUBLED, None)
    env.pop("ANVIL_SANDBOX_ROOT", None)
    with (run / "build.jsonl").open("w") as log:
        subprocess.run(
            ["cargo", "test", "--locked", "--release", "--lib", "--test", "pipeline", "--no-run",
             "--message-format=json"],
            cwd=run, env=env, stdout=log, check=True, timeout=900,
        )
    executables = {}
    with (run / "build.jsonl").open() as log:
        for line in log:
            message = json.loads(line)
            if message.get("executable") and message["profile"]["test"]:
                executables[message["target"]["name"]] = message["executable"]

    failures = []
    for path, probes in PROBES.items():
        binary = executables["pipeline" if path == PIPELINE else "anvil"]
        for name in probes:
            for doubled in (False, True):
                settings = {**env, DOUBLED: "1"} if doubled else env
                bound = "doubled" if doubled else "declared"
                start = monotonic()
                result = subprocess.run(
                    [binary, name, "--nocapture", "--format", "terse"],
                    cwd=run, env=settings, text=True,
                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120,
                )
                (run / f"{name}-{bound}.txt").write_text(result.stdout, encoding="utf-8")
                if (result.returncode or "1 passed; 0 failed" not in result.stdout
                        or not re.search(r"(?m)^margin\|", result.stdout)):
                    failures.append(f"{name} {bound}")
                print(f"{name} {bound} {monotonic() - start:.3f}s", flush=True)
    if failures:
        raise SystemExit(f"Native replay failed for {', '.join(failures)}. See the run logs.")


if __name__ == "__main__":
    main()
