#!/usr/bin/env python3
"""How much MARGIN a fixed-seed coverage sweep has left — the number nobody measured.

`tests/pipeline.rs`'s `gate_categories_are_exercisable_end_to_end` asserts that every
gate op in a category shows up somewhere in a fixed window of seeds, breaking out as
soon as it has seen them all. That is an *existence* property sampled over an
arbitrary window, so it has a margin: the distance between the window and the worst
first-hit seed. **Nothing measured that margin, and a generator change that merely
perturbs the draw order spends it.** `POOL-INDEX-STALENESS.3` did exactly that — the
`reduce` category's worst first-hit moved 26 -> 38 against a window of 32, and the
test failed naming `red_and` as if the op had been lost. It had not: `red_and` fires
on about one seed in 64 at those knobs, and it had been passing with five seeds to
spare.

The probe reads the category names, expected operations and literal config
overrides from the test, and checks each effective config with `--dump-config`.
Widths matter in particular:
`pick_gate`'s `bucket_live` only lets `compare` and `reduce` fire at `target_width ==
1`, so a hand-written table that puts `compare` at width 4 measures a run in which the
bucket never fires at all — 209 gates, zero comparisons, and a *"NOT ALL SEEN"* verdict
that is entirely the probe's fault. That is not hypothetical; it is what the first
draft of this file did, and its "0 gates" floor could not catch it because there were
plenty of gates. The floors below assert the parse, the config keys and the
denominators instead.

**NOT a gate.** It uses a release binary and runs it once per seed, so it cannot
meet `DOCTRINE_ENFORCEMENT.md` §4(3)/(4); the exit code reports *instrument* health.
The property it measures is asserted by the `cargo test` oracle, which is where a lost
op is supposed to be caught — this tool exists to tell a lost op apart from a spent
margin, which that oracle cannot do.

    python3 scripts/category_coverage_margin.py            # every category
    python3 scripts/category_coverage_margin.py --seeds 256
    python3 scripts/category_coverage_margin.py --motifs --seeds 64
    python3 scripts/category_coverage_margin.py --counters --seeds 80
    python3 scripts/category_coverage_margin.py --hierarchy --seeds 64
    python3 scripts/category_coverage_margin.py --json
    python3 scripts/category_coverage_margin.py --self-test
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parent.parent
BINARY = ROOT / "target" / "release" / "anvil"
PIPELINE_RS = ROOT / "tests" / "pipeline.rs"
SCRATCH = ROOT / ".cache" / "scratch" / "category-coverage-margin"

# Every binary invocation carries a deadline: a sweep that stalled and a sweep that
# found nothing print the same number (`0126`).
BINARY_TIMEOUT_S = 120

WEIGHT_KNOBS = (
    "gate_bitwise_weight",
    "gate_arith_weight",
    "gate_struct_weight",
    "gate_compare_weight",
    "gate_reduce_weight",
    "gate_shift_weight",
)

TEST_FN = "fn gate_categories_are_exercisable_end_to_end()"
MOTIF_TESTS = {
    "coefficient": "coefficient_motif_emits_compound_shapes",
    "constant-shift": "const_shift_amount_appears_in_output",
    "variable-shift": "variable_shift_amount_appears_in_output",
}
COUNTER_TESTS = {
    "constant-fold": "constant_fold_layer_fires_at_default_knobs",
    "peephole": "peephole_layer_fires_at_default_knobs",
    "compaction": "compaction_preserves_rule_18_and_records_removals",
    "knob-rolls": "knob_rolls_recorded_across_seeds",
}
HIERARCHY_TESTS = {
    "sibling-route": "hierarchy_child_inputs_can_be_routed_from_sibling_instance_outputs",
    "parent-composed-route": "hierarchy_child_inputs_can_be_bound_through_parent_composed_logic",
    "parent-local-flops": "hierarchy_parents_can_emit_local_flops",
    "registered-sibling-route": "hierarchy_child_inputs_can_be_registered_from_sibling_instance_outputs",
    "registered-parent-composed-route": "hierarchy_child_inputs_can_be_registered_from_parent_composed_logic",
}
STRATEGY_NAMES = {
    "ConstructionStrategy::Sequential": "sequential",
    "ConstructionStrategy::Shuffled": "shuffled",
    "ConstructionStrategy::Interleaved": "interleaved",
    "ConstructionStrategy::GraphFirst": "graph-first",
}


class ProbeError(RuntimeError):
    """A floor tripped: the measurement did not happen, so no number is published."""


def _run(cmd: list[str], timeout: int | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, timeout=timeout)


# --------------------------------------------------------------------------- parse


def test_body(source: str, signature: str) -> str:
    _, marker, body = source.partition(signature)
    if not marker:
        raise ProbeError(f"{signature} is absent from tests/pipeline.rs")
    return body.split("\n#[test]", 1)[0]


def parse_config_fields(fields: str, name: str, *, strategy: str | None = None) -> dict:
    fields = fields.strip()
    defaults = "..Config::default()"
    if not fields.endswith(defaults):
        raise ProbeError(f"{name}: Config must extend Config::default()")
    overrides = {}
    for line in fields.removesuffix(defaults).splitlines():
        line = line.partition("//")[0].strip()
        if not line:
            continue
        field = re.fullmatch(r"([a-z_][a-z_0-9]*):\s*(.+),", line)
        if field is None:
            raise ProbeError(f"{name}: unsupported Config field {line!r}")
        key, literal = field.groups()
        if key == "construction_strategy":
            value = strategy if literal == "strategy" else STRATEGY_NAMES.get(literal)
            if value is None:
                raise ProbeError(f"{name}: unsupported construction strategy {literal!r}")
        else:
            try:
                value = json.loads(literal)
            except json.JSONDecodeError as exc:
                raise ProbeError(f"{name}: unsupported Config value for {key}: {literal}") from exc
            if type(value) not in (int, float, bool):
                raise ProbeError(f"{name}: unsupported Config value for {key}: {literal}")
        if key in overrides:
            raise ProbeError(f"{name}: repeated Config field {key}")
        overrides[key] = value
    return overrides


def parse_categories(source: str) -> list[dict]:
    """Read the categories, literal config overrides and expected ops from the test."""
    body = test_body(source, TEST_FN)
    table_match = re.search(r"let category_runs = \[(.*?)\n    \];", body, re.S)
    if table_match is None:
        raise ProbeError(f"category_runs table not found inside {TEST_FN}")
    table = table_match[1]
    cats: list[dict] = []
    row_pattern = re.compile(
        r'\(\s*"([a-z_]+)",\s*Config\s*\{([^}]+)\},\s*'
        r'BTreeSet::from\(\[([^\]]*)\]\.map\(str::to_string\)\),\s*\),'
    )
    previous_end = 0
    for match in row_pattern.finditer(table):
        if table[previous_end:match.start()].strip():
            raise ProbeError("unrecognized entry in the category_runs table")
        previous_end = match.end()
        name, fields, op_text = match.groups()
        overrides = parse_config_fields(fields, f"category {name}")
        if not all(key in overrides for key in (*WEIGHT_KNOBS, "min_width", "max_width")):
            raise ProbeError(f"category {name}: weights and both widths must be explicit")
        live = [key for key in WEIGHT_KNOBS if overrides[key] != 0]
        if len(live) != 1:
            raise ProbeError(
                f"category {name}: {len(live)} live weight(s) {live} — the table is "
                "expected to raise exactly one bucket per category"
            )
        try:
            ops = json.loads("[" + op_text.rstrip().removesuffix(",") + "]")
        except json.JSONDecodeError as exc:
            raise ProbeError(f"category {name}: invalid expected operations") from exc
        if not ops or any(type(op) is not str for op in ops) or len(ops) != len(set(ops)):
            raise ProbeError(f"category {name}: expected operations must be distinct names")
        cats.append({"name": name, "ops": ops, "overrides": overrides})
    if table[previous_end:].strip():
        raise ProbeError("unrecognized entry in the category_runs table")
    if not cats:
        raise ProbeError("parsed 0 categories out of a non-empty category_runs table")
    if len({cat["name"] for cat in cats}) != len(cats):
        raise ProbeError("category_runs contains duplicate category names")
    return cats


def parse_seed_window(source: str) -> int:
    """The window the test actually declares — the figure every margin is against."""
    m = re.search(r"const SEED_WINDOW: u64 = (\d+);", test_body(source, TEST_FN))
    if m is None:
        raise ProbeError(
            "no `const SEED_WINDOW: u64 = N;` in tests/pipeline.rs — the window is "
            "back to being a literal in the loop, and a margin has nothing to be "
            "measured against"
        )
    return int(m.group(1))


def parse_seed_loop(body: str, function: str) -> tuple[int, str]:
    matches = re.findall(
        r"for seed in 0\.\.(\d+)u64 \{\s*let cfg = Config\s*\{\s*seed,\s*([^}]+)\};",
        body,
    )
    if len(matches) != 1:
        raise ProbeError(f"{function}: expected a single literal seed loop and Config")
    window, fields = matches[0]
    return int(window), fields


def parse_seeded_test(source: str, name: str, function: str) -> tuple[dict, str]:
    body = test_body(source, f"fn {function}()")
    window, fields = parse_seed_loop(body, function)
    return {
        "name": name,
        "test": function,
        "window": window,
        "overrides": parse_config_fields(fields, function),
    }, body


def parse_motif_sweeps(source: str) -> list[dict]:
    return [parse_seeded_test(source, name, test)[0] for name, test in MOTIF_TESTS.items()]


def parse_counter_sweeps(source: str) -> list[dict]:
    sweeps = []
    for name, function in COUNTER_TESTS.items():
        sweep, body = parse_seeded_test(source, name, function)
        if name == "knob-rolls":
            expected = re.search(r"let expected_knobs = \[([^\]]+)\];", body)
            attempts = re.search(r"for \(k, v\) in &metrics\.(\w+) \{\s*\*total_attempts\.entry", body)
            if expected is None or attempts is None or not re.search(r"assert!\(\s*attempts > 0,", body):
                raise ProbeError(f"{function}: cannot derive the expected knob attempts")
            try:
                keys = json.loads("[" + expected[1].rstrip().removesuffix(",") + "]")
            except json.JSONDecodeError as exc:
                raise ProbeError(f"{function}: unsupported knob list") from exc
            if not keys or any(type(key) is not str for key in keys) or len(keys) != len(set(keys)):
                raise ProbeError(f"{function}: expected distinct knob names")
            sweep.update(metric=attempts[1], keys=keys)
        else:
            totals = re.findall(r"(\w+) \+= metrics\.(\w+);", body)
            if len(totals) != 1:
                raise ProbeError(f"{function}: expected one accumulated metric")
            total, metric = totals[0]
            if not re.search(rf"assert!\(\s*{total}\s*>\s*0,", body):
                raise ProbeError(f"{function}: the summed counter no longer uses a positive hit")
            sweep.update(metric=metric, keys=[])
        sweeps.append(sweep)
    return sweeps


def parse_hierarchy_sweeps(source: str) -> list[dict]:
    sweeps = []
    for name, function in HIERARCHY_TESTS.items():
        body = test_body(source, f"fn {function}()")
        window, fields = parse_seed_loop(body, function)
        choices = re.search(r"for strategy in \[([^\]]+)\]\s*\{", body)
        if choices is None or not re.search(r"\bconstruction_strategy:\s*strategy,", fields):
            raise ProbeError(f"{function}: expected a strategy list used by the seed config")
        variants = [item.strip() for item in choices[1].rstrip().removesuffix(",").split(",")]
        if len(variants) != len(set(variants)) or any(item not in STRATEGY_NAMES for item in variants):
            raise ProbeError(f"{function}: expected distinct recognized construction strategies")
        guards = re.findall(r"if\s+metrics\.(\w+)\s*>\s*0\s*\{", body)
        if len(guards) != 1:
            raise ProbeError(f"{function}: expected one positive metric guard")
        for variant in variants:
            strategy = STRATEGY_NAMES[variant]
            sweeps.append({
                "name": f"{name}-{strategy}",
                "test": function,
                "window": window,
                "overrides": parse_config_fields(fields, function, strategy=strategy),
                "metric": guards[0],
                "keys": [],
            })
    return sweeps


# ----------------------------------------------------------------------- measuring


def default_config() -> dict:
    """The effective default `Config`, DERIVED through the binary rather than typed.

    A hand-built config naming a key wrong is rejected outright (`Config` carries
    `deny_unknown_fields` since `KNOB-ERGONOMICS-AND-PRESETS.3`) — but a key that is
    merely *missing* from a hand-written file is a different failure, and this is how
    neither can happen.
    """
    if not BINARY.exists():
        raise ProbeError(
            f"{BINARY.relative_to(ROOT)} is absent — run `cargo build --release` first"
        )
    res = _run([str(BINARY), "--seed", "0", "--dump-config"], timeout=BINARY_TIMEOUT_S)
    if res.returncode != 0:
        raise ProbeError(f"--dump-config exited {res.returncode}: {res.stderr[-300:]}")
    return json.loads(res.stdout)


def config_for(cat: dict, base: dict, scratch: Path) -> Path:
    over = cat["overrides"]
    missing = [k for k in over if k not in base]
    if missing:
        raise ProbeError(
            f"category {cat['name']}: keys absent from --dump-config: {missing} — the "
            "override set has drifted from the binary's own Config"
        )
    cfg = {**base, **over}
    path = scratch / f"{cat['name']}.json"
    path.write_text(json.dumps(cfg, indent=2), encoding="utf-8")
    result = _run(
        [str(BINARY), "--config", str(path), "--seed", "0", "--dump-config"],
        timeout=BINARY_TIMEOUT_S,
    )
    if result.returncode:
        raise ProbeError(f"category {cat['name']}: config rejected: {result.stderr.strip()}")
    if json.loads(result.stdout) != cfg:
        raise ProbeError(f"category {cat['name']}: --dump-config did not match the extracted config")
    return path


def parse_metrics_stream(stream: str, name: str) -> dict:
    decoder = json.JSONDecoder()
    records = []
    while stream := stream.lstrip():
        try:
            record, end = decoder.raw_decode(stream)
        except json.JSONDecodeError as exc:
            raise ProbeError(f"{name}: stderr did not contain a complete metrics stream") from exc
        if not isinstance(record, dict):
            raise ProbeError(f"{name}: expected metrics objects on stderr")
        records.append(record)
        stream = stream[end:]
    if not records:
        raise ProbeError(f"{name}: stderr did not contain metrics")
    first, *modules = records
    if isinstance(first.get("module"), str) and not modules:
        return first
    if (isinstance(first.get("design"), str) and modules
            and all(isinstance(module.get("module"), str) for module in modules)):
        return first
    raise ProbeError(f"{name}: expected one module or a design followed by its module metrics")


def generate_seed(path: Path, seed: int, name: str) -> tuple[str, dict]:
    try:
        res = _run(
            [str(BINARY), "--seed", str(seed), "--config", str(path), "--metrics"],
            timeout=BINARY_TIMEOUT_S,
        )
    except subprocess.TimeoutExpired as exc:
        raise ProbeError(f"{name}: seed {seed} exceeded the {BINARY_TIMEOUT_S}s deadline") from exc
    if res.returncode:
        raise ProbeError(f"{name}: seed {seed} exited {res.returncode}: {res.stderr.strip()[-300:]}")
    return res.stdout, parse_metrics_stream(res.stderr, f"{name}, seed {seed}")


def measure(cat: dict, base: dict, seeds: int, scratch: Path) -> dict:
    path = config_for(cat, base, scratch)
    first: dict[str, int] = {}
    gates = 0
    scanned = 0
    for seed in range(seeds):
        scanned = seed + 1
        _, metrics = generate_seed(path, seed, cat["name"])
        by_kind = metrics["gates_by_kind"]
        gates += sum(by_kind.values())
        for op in cat["ops"]:
            if by_kind.get(op, 0) > 0 and op not in first:
                first[op] = seed
        if len(first) == len(cat["ops"]):
            break
    if gates == 0:
        raise ProbeError(
            f"category {cat['name']}: 0 gates over {scanned} seed(s) — the probe "
            "measured nothing, which is not the same fact as a missing op"
        )
    missing = [op for op in cat["ops"] if op not in first]
    return {
        "gates": gates,
        "seeds_scanned": scanned,
        "first_hit": first,
        "missing": missing,
        "worst_first_hit": max(first.values()) if not missing else None,
    }


def motif_present(name: str, rtl: str, metrics: dict) -> bool:
    lines = rtl.splitlines()
    if name == "coefficient":
        for line in lines:
            assignment = line.strip()
            rhs = assignment.partition("=")[2].lstrip()
            if assignment.startswith("assign ") and rhs.count(" * ") >= 2:
                if re.match(r"[0-9]", rhs) and "'h" in rhs:
                    return True
        return False
    shifts = (" << ", " >> ")
    if name == "constant-shift":
        return any(
            re.fullmatch(
                r"[0-9]+'(?:h[0-9a-fA-F]+|b[01]+)",
                line.split(op, 1)[1].strip().rstrip(";").strip(),
            )
            for line in lines for op in shifts if op in line
        )
    if metrics["gates_by_kind"].keys() & {"ashl", "ashr"}:
        raise ProbeError("variable-shift: metrics include signed shifts outside the test predicate")
    return metrics["num_variable_shift_gates"] > 0 and any(
        op in line and "'h" not in line.split(op, 1)[1] for line in lines for op in shifts
    )


def measure_motif(test: dict, base: dict, seeds: int, scratch: Path) -> dict:
    name = test["name"]
    path = config_for(test, base, scratch)
    first_hit = None
    scanned = 0
    for seed in range(seeds):
        scanned = seed + 1
        rtl, metrics = generate_seed(path, seed, name)
        if motif_present(name, rtl, metrics):
            first_hit = seed
            break
    return {
        "test": test["test"],
        "seed_window": test["window"],
        "seeds_scanned": scanned,
        "first_hit": first_hit,
        "margin": None if first_hit is None else test["window"] - scanned,
    }


def measure_counter(test: dict, base: dict, seeds: int, scratch: Path) -> dict:
    name = test["name"]
    metric = test["metric"]
    keys = test["keys"]
    expected = keys or [metric]
    path = config_for(test, base, scratch)
    first_hit = {}
    scanned = 0
    for seed in range(seeds):
        scanned = seed + 1
        _, metrics = generate_seed(path, seed, name)
        value = metrics.get(metric)
        if keys and not isinstance(value, dict):
            raise ProbeError(f"{name}: {metric} is absent or not a map")
        counters = value if keys else {metric: value}
        for key in expected:
            count = counters.get(key, 0)
            if type(count) is not int or count < 0:
                raise ProbeError(f"{name}: {key} is absent or not a nonnegative counter")
            if count > 0 and key not in first_hit:
                first_hit[key] = seed
        if len(first_hit) == len(expected):
            break
    missing = [key for key in expected if key not in first_hit]
    worst = max(first_hit.values()) if not missing else None
    return {
        "test": test["test"],
        "seed_window": test["window"],
        "seeds_scanned": scanned,
        "first_hit": first_hit,
        "worst_first_hit": worst,
        "margin": None if worst is None else test["window"] - scanned,
        "missing": missing,
    }


# ---------------------------------------------------------------------- self-test


def self_test() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(name: str, ok: bool, note: str = "") -> None:
        rows.append((name, ok, note))

    source = PIPELINE_RS.read_text(encoding="utf-8")

    cats = parse_categories(source)
    names = [c["name"] for c in cats]
    row("T1 every category in the test is parsed", len(cats) == 6, f"{len(cats)}: {names}")

    # T2 — the widths are READ, not assumed. `compare` and `reduce` only fire at
    # width 1 (`pick_gate`'s `bucket_live`); a table that guessed 4 would measure a
    # run in which the bucket never fires, and report the probe's own bug as a
    # missing op.
    narrow = {c["name"]: c["overrides"]["min_width"] for c in cats}
    row("T2 compare and reduce are parsed at width 1",
        narrow.get("compare") == 1 and narrow.get("reduce") == 1, str(narrow))

    # T3 — exactly one bucket is live per category, or the measurement is of a mix.
    row("T3 each category raises exactly one gate bucket",
        all(sum(c["overrides"][key] != 0 for key in WEIGHT_KNOBS) == 1 for c in cats))

    # T4 — the op sets are the test's own, not this file's.
    reduce_ops = next((c["ops"] for c in cats if c["name"] == "reduce"), [])
    row("T4 the expected-op set comes from the test",
        sorted(reduce_ops) == ["red_and", "red_or", "red_xor"], str(reduce_ops))

    # T5 — the window is declared as a named constant and is readable.
    try:
        window = parse_seed_window(source)
        row("T5 the test declares a named seed window", window > 0, f"SEED_WINDOW = {window}")
    except ProbeError as exc:
        window = 0
        row("T5 the test declares a named seed window", False, str(exc)[:80])

    # T6 — THE FLOOR THAT MATTERS: a renamed test must abort rather than report a
    # comfortable empty table.
    try:
        parse_categories(source.replace(TEST_FN, "fn gate_categories_renamed()"))
        row("T6 a renamed subject is a floor", False, "no ProbeError raised")
    except ProbeError:
        row("T6 a renamed subject is a floor", True)

    # T7 — a literal window (the pre-repair shape) is a floor, not a silent default.
    try:
        parse_seed_window(source.replace("const SEED_WINDOW: u64 =", "let _unused ="))
        row("T7 a window with no named constant is a floor", False, "no ProbeError raised")
    except ProbeError:
        row("T7 a window with no named constant is a floor", True)

    # T8 — a category whose weights all went to zero is a floor: it would otherwise
    # measure `pick_gate`'s `total == 0` fallback, which returns `And` for everything.
    broken = source.replace("gate_reduce_weight: 1,", "gate_reduce_weight: 0,")
    try:
        parse_categories(broken)
        row("T8 a category with no live bucket is a floor", False, "no ProbeError raised")
    except ProbeError:
        row("T8 a category with no live bucket is a floor", True)

    prefix, body = source.split(TEST_FN, 1)
    changed = body.replace("gate_bitwise_weight: 1,", "gate_bitwise_weight: 9,", 1)
    changed = changed.replace("flop_prob: 0.0,", "flop_prob: 0.25,", 1)
    overrides = parse_categories(prefix + TEST_FN + changed)[0]["overrides"]
    row("T9 literal weights and probabilities are read exactly",
        overrides["gate_bitwise_weight"] == 9 and overrides["flop_prob"] == 0.25)

    unsupported = body.replace("flop_prob: 0.0,", "flop_prob: test_probability(),", 1)
    try:
        parse_categories(prefix + TEST_FN + unsupported)
        row("T10 config expressions outside the literal parser are a floor", False)
    except ProbeError as exc:
        row("T10 config expressions outside the literal parser are a floor",
            "unsupported Config value for flop_prob" in str(exc))

    duplicate = body.replace('"arith",', '"bitwise",', 1)
    try:
        parse_categories(prefix + TEST_FN + duplicate)
        row("T11 duplicate names cannot overwrite a result", False)
    except ProbeError as exc:
        row("T11 duplicate names cannot overwrite a result", "duplicate category names" in str(exc))

    motifs = parse_motif_sweeps(source)
    row("T12 the three motif tests supply their own windows and strategy",
        [test["window"] for test in motifs] == [16, 32, 32]
        and all(test["overrides"]["construction_strategy"] == "graph-first" for test in motifs))

    variable = "assign shl_0 = i_0 << i_1;"
    constant = "assign shl_0 = i_0 << 2'h1;"
    metrics = {"gates_by_kind": {"shl": 1}, "num_variable_shift_gates": 1}
    row("T13 variable shifts need both the IR count and the RTL form",
        motif_present("variable-shift", variable, metrics)
        and not motif_present("variable-shift", constant, metrics)
        and not motif_present("variable-shift", variable, {**metrics, "num_variable_shift_gates": 0}))

    row("T14 constant shifts require a complete literal RHS",
        motif_present("constant-shift", constant, {})
        and motif_present("constant-shift", "assign shr_0 = i_0 >> 2'b01;", {})
        and not motif_present("constant-shift", "assign shl_0 = 4'h1 << i_0;", {})
        and not motif_present("constant-shift", "assign shl_0 = i_0 << 2'h1 + i_1;", {}))

    counters = parse_counter_sweeps(source)
    row("T15 counter windows and metric names come from the native tests",
        [test["window"] for test in counters] == [40, 40, 40, 20]
        and [test["metric"] for test in counters] == [
            "fold_identities_applied", "peephole_rewrites_applied", "nodes_compacted", "knob_roll_attempts"
        ]
        and len(counters[-1]["keys"]) == 15)

    signature = "fn constant_fold_layer_fires_at_default_knobs()"
    before, after = source.split(signature, 1)
    changed = before + signature + after.replace("total_fires > 0,", "total_fires > 1,", 1)
    try:
        parse_counter_sweeps(changed)
        row("T16 a different threshold is not a first-positive-counter probe", False)
    except ProbeError as exc:
        row("T16 a different threshold is not a first-positive-counter probe",
            "no longer uses a positive hit" in str(exc))

    hierarchy = parse_hierarchy_sweeps(source)
    row("T17 five hierarchy tests provide four strategies, exact windows and positive metrics",
        len(hierarchy) == 20
        and {test["window"] for test in hierarchy} == {32}
        and [test["overrides"]["construction_strategy"] for test in hierarchy]
            == list(STRATEGY_NAMES.values()) * 5
        and [test["metric"] for test in hierarchy[::4]] == [
            "child_input_bindings_from_instance_outputs",
            "child_input_bindings_from_parent_composed_logic",
            "hierarchy_parent_local_flops",
            "child_input_bindings_from_registered_instance_outputs",
            "child_input_bindings_from_registered_parent_composed_logic",
        ])
    signature = f"fn {HIERARCHY_TESTS['sibling-route']}()"
    guard = "if metrics.child_input_bindings_from_instance_outputs > 0 {"
    before, after = source.split(signature, 1)
    changed = before + signature + after.replace(guard, guard.replace("> 0", "> 1"), 1)
    try:
        parse_hierarchy_sweeps(changed)
        row("T18 a different hierarchy condition is rejected", False)
    except ProbeError as exc:
        row("T18 a different hierarchy condition is rejected", "positive metric guard" in str(exc))

    module = '{"module": "leaf", "nodes_compacted": 3}\n'
    design = '{"design": "top", "hierarchy_parent_local_flops": 1}\n'
    row("T19 the metrics stream keeps the first design object or the single flat module",
        parse_metrics_stream(module, "control")["nodes_compacted"] == 3
        and parse_metrics_stream(design + module, "control")["hierarchy_parent_local_flops"] == 1)
    try:
        parse_metrics_stream(module + design, "control")
        row("T20 a metrics stream in the wrong order is rejected", False)
    except ProbeError as exc:
        row("T20 a metrics stream in the wrong order is rejected", "design followed by" in str(exc))

    failed = sum(1 for _, ok, _ in rows if not ok)
    for name, ok, note in rows:
        print(f"  [{'ok' if ok else 'FAIL'}] {name}{(' — ' + note) if note else ''}")
    print(f"category-coverage-margin --self-test: {len(rows) - failed}/{len(rows)} rows ok")
    return 0 if failed == 0 else 1


# --------------------------------------------------------------------------- main


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--seeds", type=int, default=128,
                    help="how far to scan for a first hit (default 128)")
    ap.add_argument("--only", help="measure only probes whose names contain this text")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    mode_options = ap.add_mutually_exclusive_group()
    mode_options.add_argument("--motifs", action="store_true", help="measure the coefficient and shift tests")
    mode_options.add_argument("--counters", action="store_true", help="measure the four default-config counter tests")
    mode_options.add_argument("--hierarchy", action="store_true", help="measure hierarchy routes and parent flops")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        source = PIPELINE_RS.read_text(encoding="utf-8")
        if args.motifs:
            mode, cases, probe = "motifs", parse_motif_sweeps(source), measure_motif
        elif args.counters:
            mode, cases, probe = "counters", parse_counter_sweeps(source), measure_counter
        elif args.hierarchy:
            mode, cases, probe = "hierarchy", parse_hierarchy_sweeps(source), measure_counter
        else:
            mode, cases, probe = "categories", parse_categories(source), measure
        if args.only:
            cases = [case for case in cases if args.only in case["name"]]
            if not cases:
                raise ProbeError(f"--only {args.only!r} matched no probe")
        base = default_config()
        out = {"seeds_scanned_max": args.seeds}
        if mode == "categories":
            out["seed_window"] = parse_seed_window(source)
        SCRATCH.mkdir(parents=True, exist_ok=True)
        with TemporaryDirectory(dir=SCRATCH) as scratch:
            directory = Path(scratch)
            out[mode] = {case["name"]: probe(case, base, args.seeds, directory) for case in cases}
    except ProbeError as exc:
        print(f"category-coverage-margin: FLOOR — {exc}", file=sys.stderr)
        return 2

    if args.json:
        print(json.dumps(out, indent=2, sort_keys=True))
        return 0

    if args.motifs:
        for name, result in out["motifs"].items():
            if result["first_hit"] is None:
                print(f"{name}: no hit in {result['seeds_scanned']} seeds")
            else:
                print(f"{name}: first hit at seed {result['first_hit']}, "
                      f"margin {result['margin']} in the {result['seed_window']}-seed window")
        return 0

    if mode in ("counters", "hierarchy"):
        for name, result in out[mode].items():
            if result["missing"]:
                print(f"{name}: no hit for {', '.join(result['missing'])} in {result['seeds_scanned']} seeds")
            else:
                print(f"{name}: last first hit at seed {result['worst_first_hit']}, "
                      f"margin {result['margin']} in the {result['seed_window']}-seed window")
        return 0

    print(f"seed window declared by the test: {out['seed_window']}")
    print(f"scanned up to {args.seeds} seed(s) per category\n")
    print(f"{'category':<10} {'gates':>6} {'worst':>6} {'margin':>7}  first hit per op")
    for name, r in out["categories"].items():
        worst = r["worst_first_hit"]
        if worst is None:
            verdict = f"{'—':>6} {'NOT SEEN':>7}"
            detail = "missing " + ",".join(r["missing"])
        else:
            margin = out["seed_window"] - (worst + 1)
            verdict = f"{worst:>6} {margin:>7}"
            detail = ", ".join(f"{op}@{r['first_hit'][op]}" for op in sorted(r["first_hit"]))
        print(f"{name:<10} {r['gates']:>6} {verdict}  {detail}")
    print(
        "\n`worst` is the highest first-hit seed; `margin` is how many seeds the "
        "declared\nwindow has left over it. A margin is not a health target — it is "
        "what a change to\nthe RNG stream spends, and it is reported so the next "
        "spend is visible before it\nlands as a lost-op failure."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
