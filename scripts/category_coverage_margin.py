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

**The category table is READ OFF the test, never copied.** Widths in particular:
`pick_gate`'s `bucket_live` only lets `compare` and `reduce` fire at `target_width ==
1`, so a hand-written table that puts `compare` at width 4 measures a run in which the
bucket never fires at all — 209 gates, zero comparisons, and a *"NOT ALL SEEN"* verdict
that is entirely the probe's fault. That is not hypothetical; it is what the first
draft of this file did, and its "0 gates" floor could not catch it because there were
plenty of gates. The floors below assert the parse, the config keys and the
denominators instead.

**NOT a gate.** It builds a release binary and shells out once per seed, so it cannot
meet `DOCTRINE_ENFORCEMENT.md` §4(3)/(4); the exit code reports *instrument* health.
The property it measures is asserted by the `cargo test` oracle, which is where a lost
op is supposed to be caught — this tool exists to tell a lost op apart from a spent
margin, which that oracle cannot do.

    python3 scripts/category_coverage_margin.py            # every category
    python3 scripts/category_coverage_margin.py --seeds 256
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

ROOT = Path(__file__).resolve().parent.parent
BINARY = ROOT / "target" / "release" / "anvil"
PIPELINE_RS = ROOT / "tests" / "pipeline.rs"
SCRATCH = ROOT / ".cache" / "scratch" / "category-coverage-margin"

# Every binary invocation carries a deadline: a sweep that stalled and a sweep that
# found nothing print the same number (`0126`).
BINARY_TIMEOUT_S = 120

# The knobs the test silences so a category's own bucket is the only live one. Read
# here rather than parsed, because they are the same in every entry and a per-entry
# parse would report their uniformity as a finding.
QUIET_KNOBS = (
    "flop_prob",
    "comb_mux_prob",
    "case_mux_prob",
    "casez_mux_prob",
    "for_fold_prob",
    "priority_encoder_prob",
    "coefficient_prob",
)
WEIGHT_KNOBS = (
    "gate_bitwise_weight",
    "gate_arith_weight",
    "gate_struct_weight",
    "gate_compare_weight",
    "gate_reduce_weight",
    "gate_shift_weight",
)

TEST_FN = "fn gate_categories_are_exercisable_end_to_end()"


class ProbeError(RuntimeError):
    """A floor tripped: the measurement did not happen, so no number is published."""


def _run(cmd: list[str], timeout: int | None = None) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, timeout=timeout)


# --------------------------------------------------------------------------- parse


def parse_categories(source: str) -> list[dict]:
    """Extract the test's own `category_runs` table: name, live weight, width, ops.

    Anchored on the test function and on `let category_runs = [`, so a second array
    elsewhere in the file cannot be picked up by accident.
    """
    if TEST_FN not in source:
        raise ProbeError(
            f"{TEST_FN} is not in tests/pipeline.rs — the test this instrument "
            "measures the margin of has been renamed or removed"
        )
    body = source[source.index(TEST_FN) :]
    marker = "let category_runs = ["
    if marker not in body:
        raise ProbeError(f"'{marker}' not found inside {TEST_FN}")
    body = body[body.index(marker) :]

    cats: list[dict] = []
    for name, chunk in re.findall(
        r'\(\s*\n\s*"([a-z_]+)",\s*\n\s*Config\s*\{(.*?)\n\s*\},', body, re.S
    ):
        ops_m = re.search(r"BTreeSet::from\(\[([^\]]*)\]", body[body.index(chunk) :])
        if ops_m is None:
            raise ProbeError(f"category {name}: no BTreeSet::from([...]) follows its Config")
        ops = re.findall(r'"([a-z_0-9]+)"', ops_m.group(1))
        weights = {
            k: int(v) for k, v in re.findall(r"(gate_\w+_weight):\s*(\d+)", chunk)
        }
        live = [k for k, v in weights.items() if v != 0]
        widths = {k: int(v) for k, v in re.findall(r"((?:min|max)_width):\s*(\d+)", chunk)}
        if len(live) != 1:
            raise ProbeError(
                f"category {name}: {len(live)} live weight(s) {live} — the table is "
                "expected to raise exactly one bucket per category"
            )
        if not ops:
            raise ProbeError(f"category {name}: empty expected-op set")
        if "min_width" not in widths or "max_width" not in widths:
            raise ProbeError(f"category {name}: min_width/max_width not both pinned")
        cats.append(
            {"name": name, "live": live[0], "ops": ops, "weights": weights, "widths": widths}
        )
    if not cats:
        raise ProbeError("parsed 0 categories out of a non-empty category_runs table")
    return cats


def parse_seed_window(source: str) -> int:
    """The window the test actually declares — the figure every margin is against."""
    m = re.search(r"const SEED_WINDOW: u64 = (\d+);", source)
    if m is None:
        raise ProbeError(
            "no `const SEED_WINDOW: u64 = N;` in tests/pipeline.rs — the window is "
            "back to being a literal in the loop, and a margin has nothing to be "
            "measured against"
        )
    return int(m.group(1))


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


def config_for(cat: dict, base: dict) -> Path:
    cfg = dict(base)
    over: dict[str, object] = {w: (1 if w == cat["live"] else 0) for w in WEIGHT_KNOBS}
    over.update({k: 0.0 for k in QUIET_KNOBS})
    over.update(cat["widths"])
    missing = [k for k in over if k not in base]
    if missing:
        raise ProbeError(
            f"category {cat['name']}: keys absent from --dump-config: {missing} — the "
            "override set has drifted from the binary's own Config"
        )
    cfg.update(over)
    SCRATCH.mkdir(parents=True, exist_ok=True)
    path = SCRATCH / f"{cat['name']}.json"
    path.write_text(json.dumps(cfg, indent=2), encoding="utf-8")
    return path


def measure(cat: dict, base: dict, seeds: int) -> dict:
    path = config_for(cat, base)
    first: dict[str, int] = {}
    gates = 0
    scanned = 0
    for seed in range(seeds):
        scanned = seed + 1
        try:
            res = _run(
                [str(BINARY), "--seed", str(seed), "--config", str(path), "--metrics"],
                timeout=BINARY_TIMEOUT_S,
            )
        except subprocess.TimeoutExpired as exc:
            raise ProbeError(
                f"category {cat['name']}: anvil did not finish within "
                f"{BINARY_TIMEOUT_S}s at seed {seed} — the sweep is incomplete, so "
                f"every figure below it is a FLOOR and not a count ({exc})"
            ) from exc
        if res.returncode != 0:
            raise ProbeError(
                f"category {cat['name']}: anvil exited {res.returncode} at seed "
                f"{seed}: {res.stderr.strip()[-300:]}"
            )
        by_kind = json.loads(res.stderr)["gates_by_kind"]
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
    narrow = {c["name"]: c["widths"]["min_width"] for c in cats}
    row("T2 compare and reduce are parsed at width 1",
        narrow.get("compare") == 1 and narrow.get("reduce") == 1, str(narrow))

    # T3 — exactly one bucket is live per category, or the measurement is of a mix.
    row("T3 each category raises exactly one gate bucket",
        all(sum(1 for v in c["weights"].values() if v) == 1 for c in cats))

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
    ap.add_argument("--only", help="measure just the category whose name contains this")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        source = PIPELINE_RS.read_text(encoding="utf-8")
        cats = parse_categories(source)
        window = parse_seed_window(source)
        if args.only:
            cats = [c for c in cats if args.only in c["name"]]
            if not cats:
                raise ProbeError(f"--only {args.only!r} matched no category")
        base = default_config()
        out = {"seed_window": window, "seeds_scanned_max": args.seeds, "categories": {}}
        for cat in cats:
            out["categories"][cat["name"]] = measure(cat, base, args.seeds)
    except ProbeError as exc:
        print(f"category-coverage-margin: FLOOR — {exc}", file=sys.stderr)
        return 2

    if args.json:
        print(json.dumps(out, indent=2, sort_keys=True))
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
