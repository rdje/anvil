#!/usr/bin/env python3
"""scripts/structured_emission_max_calibration.py — re-run decision 0032's MAX-MIN
calibration of `STRUCTURED_EMISSION_MAX_PROB` over the CURRENT surface set.

WHY A TRACKED SCRIPT AND NOT A ONE-LINER. `0032` §5 published a four-row table and
adopted `0.25` from it, over EIGHT surfaces. A tenth surface has since joined the
`structured-emission-max` preset, and `0032`'s own instruction is that the max-min is
then RECALIBRATED — a different experiment, not a bigger number. That recalibration
will be owed again on the eleventh surface, so the producer is an instrument rather
than a transcript (`TOOLBOX.md` §9: promote anything that outlives the slice).

WHAT IT MEASURES. For each probability `p` in the grid, every `*_emit_prob` knob the
preset sets is forced to `p`; for each seed the per-surface emitted count is read from
`--introspect`, and the row is the MINIMUM across surfaces — *how well represented is
the least-represented surface*. `0032` §5's argument in full: raising `p` monotonically
starves the LATER passes as the earlier ones claim more gates, so "how many surfaces
fire" is not the criterion and the floor is.

EVERYTHING IS DERIVED THROUGH THE BINARY, NEVER COPIED.
  * the base shape is `anvil --profile structured-emission-max --dump-config`, so the
    preset stays its own authority (`0033`);
  * the SURFACE SET is the `*_emit_prob` keys whose value the preset MOVES off the
    default — computed by diffing that dump against a plain `--dump-config`. A new
    surface joins this experiment by joining the preset, with nothing to re-type.

FOUR FLOORS, because every leg here has a way of passing vacuously:
  S1  UNKNOWN-KEY. Every override key is checked against the key set `--dump-config`
      really emits; an unknown one is a hard failure (`hunt_sweep.py`'s own floor).
      It fires EARLIER than the binary and names the offending profile. Before
      `KNOB-ERGONOMICS-AND-PRESETS.3` (2026-08-15) it was the ONLY guard: `Config`
      carried no `deny_unknown_fields` and `--config` silently dropped an unknown key.
  S2  METRIC-MAP TOTALITY. The knob -> metric map below cannot be derived (the names do
      not correspond: `function_emit_prob` -> `num_emitted_combinational_functions`), so
      it is a table — and a stale table is the failure mode. Asserted total in BOTH
      directions against the derived surface set, and every mapped key must be PRESENT
      in the emitted document.
  S3  NON-VACUITY. A grid point where every surface reports 0 means the shape, not the
      probability, is wrong. A row whose maximum is 0 is a hard failure.
  S4  CONTROL. `--control` re-runs the experiment over the EIGHT surfaces `0032`
      measured, so the harness can be checked against that record's published table
      before any new number is read off it.

Deterministic. Writes only under `.cache/scratch/` (decision `0031` §1).
Exit 0 iff every floor holds; the verdict is the printed table, not the exit code.
"""
from __future__ import annotations

import argparse
import json
import pathlib
import statistics
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
WORK = ROOT / ".cache" / "scratch" / "se_max_calibration"
PRESET = "structured-emission-max"

# S2's table. Keyed by the knob; the value is the `Metrics` field that counts what that
# knob emitted. NOT derivable — the names do not correspond — so it is floored instead.
KNOB_TO_METRIC = {
    "function_emit_prob": "num_emitted_combinational_functions",
    "generate_loop_emit_prob": "num_emitted_generate_loops",
    "task_emit_prob": "num_emitted_combinational_tasks",
    "multi_output_task_emit_prob": "num_emitted_multi_output_tasks",
    "cone_function_emit_prob": "num_emitted_cone_functions",
    "mux_if_emit_prob": "num_emitted_mux_if_blocks",
    "case_mux_if_emit_prob": "num_emitted_case_mux_if_chains",
    "casez_mux_if_emit_prob": "num_emitted_casez_mux_if_chains",
    "nested_generate_loop_emit_prob": "num_emitted_nested_generate_loops",
}

# The eight `0032` measured, in its own order. `--control` restricts to these.
CONTROL_KNOBS = [
    "function_emit_prob",
    "generate_loop_emit_prob",
    "task_emit_prob",
    "multi_output_task_emit_prob",
    "cone_function_emit_prob",
    "mux_if_emit_prob",
    "case_mux_if_emit_prob",
    "casez_mux_if_emit_prob",
]
# `0032` §5's published table, for the control to be checked against — and the SEED SET
# it was measured over. The comparison is scoped to that sample and REFUSED otherwise:
# `0032` published a 5-seed mean, so re-running the same experiment at 20 seeds reports
# 70.8 / 66.5 where it published 73.8 / 70.2 and a naive comparison reads that as the
# record being wrong. It is not; the sample changed. A control that fires on a legitimate
# widening is the cry-wolf shape `TOOLBOX.md` §6 records — the near-miss half is what
# separates a floor from a nuisance — so the scope is asserted rather than assumed.
CONTROL_PUBLISHED = {0.15: 51.4, 0.25: 73.8, 0.35: 70.2, 0.50: 37.0}
CONTROL_SEEDS = [1, 2, 3, 4, 5]


def die(msg: str) -> None:
    print(f"se-max-calibration: {msg}", file=sys.stderr)
    sys.exit(2)


def run(args: list[str]) -> str:
    proc = subprocess.run(
        [str(ROOT / "target" / "debug" / "anvil"), *args],
        capture_output=True,
        text=True,
        cwd=ROOT,
    )
    if proc.returncode != 0:
        die(f"anvil {' '.join(args)} exited {proc.returncode}: {proc.stderr[:400]}")
    return proc.stdout


def derive_surface_set() -> list[str]:
    """The `*_emit_prob` knobs the preset MOVES — derived, never typed."""
    default = json.loads(run(["--seed", "1", "--dump-config"]))
    preset = json.loads(run(["--seed", "1", "--profile", PRESET, "--dump-config"]))
    moved = [
        k
        for k in preset
        if k.endswith("_emit_prob") and default.get(k) != preset[k]
    ]
    if not moved:
        die("the preset moves no *_emit_prob key — the derivation is broken, not the preset")
    return sorted(moved)


def check_metric_map(surfaces: list[str]) -> None:
    """S2: the table is total in both directions against the derived set."""
    missing = [k for k in surfaces if k not in KNOB_TO_METRIC]
    extra = [k for k in KNOB_TO_METRIC if k not in surfaces]
    if missing:
        die(
            f"KNOB_TO_METRIC has no metric for {missing} — a surface joined the preset "
            f"and this table did not follow it"
        )
    if extra:
        die(
            f"KNOB_TO_METRIC maps {extra}, which the preset no longer sets — the table "
            f"has outlived its subject"
        )


def measure(
    base: dict,
    surfaces: list[str],
    p: float,
    seed: int,
    silenced: str | None = None,
) -> dict[str, int]:
    cfg = dict(base)
    for k in surfaces:
        if k not in base:  # S1
            die(f"override key {k!r} is not in --dump-config's key set — it would be SILENTLY DROPPED")
        cfg[k] = p
    # A knob outside the measured set must be OFF, or its pass competes unmeasured.
    for k in KNOB_TO_METRIC:
        if k in base and k not in surfaces:
            cfg[k] = 0.0
    # `--silence`: hold one surface's knob at 0.0 while the rest sweep, so a POOL
    # competition is visible as a delta rather than argued from the pass order.
    if silenced is not None:
        cfg[silenced] = 0.0
    cfg["seed"] = seed
    path = WORK / f"cfg_{p}_{seed}.json"
    path.write_text(json.dumps(cfg))
    doc = json.loads(run(["--seed", str(seed), "--config", str(path), "--introspect"]))
    metrics = doc["introspection"]["module_metrics"]
    out = {}
    for k in surfaces:
        m = KNOB_TO_METRIC[k]
        if m not in metrics:  # S2
            die(f"metric {m!r} is absent from the introspection document — the map is stale")
        out[k] = int(metrics[m])
    return out


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--grid", default="0.15,0.25,0.35,0.50")
    ap.add_argument("--seeds", default="1,2,3,4,5")
    ap.add_argument(
        "--control",
        action="store_true",
        help="restrict to the EIGHT surfaces 0032 measured, and check the result "
        "against its published table",
    )
    ap.add_argument(
        "--silence",
        default=None,
        metavar="KNOB",
        help="hold this *_emit_prob at 0.0 while the rest sweep — the delta against a "
        "plain run is what a shared candidate pool looks like, measured rather than "
        "argued from the pass order",
    )
    ap.add_argument(
        "--paired",
        default=None,
        metavar="P",
        help="after the sweep, report the PAIRED comparison of grid point P against every "
        "other point over the SAME seeds. A max-min table invites reading its argmax as a "
        "choice; this says whether the experiment can tell that point from its neighbours "
        "at all, which is a different question and the one that decides whether a shipped "
        "constant may move.",
    )
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args()

    WORK.mkdir(parents=True, exist_ok=True)
    grid = [float(x) for x in args.grid.split(",")]
    seeds = [int(x) for x in args.seeds.split(",")]

    surfaces = derive_surface_set()
    check_metric_map(surfaces)
    if args.control:
        absent = [k for k in CONTROL_KNOBS if k not in surfaces]
        if absent:
            die(f"the control's eight are not all in the preset any more: {absent}")
        surfaces = [k for k in CONTROL_KNOBS]

    silenced = args.silence
    if silenced is not None:
        if silenced not in surfaces:
            die(f"--silence {silenced!r} is not one of the measured surfaces: {surfaces}")
        surfaces = [k for k in surfaces if k != silenced]

    base = json.loads(run(["--seed", "1", "--profile", PRESET, "--dump-config"]))
    rows, failures = [], []
    for p in grid:
        per_seed, worst = [], []
        for seed in seeds:
            counts = measure(base, surfaces, p, seed, silenced)
            if max(counts.values()) == 0:  # S3
                die(f"p={p} seed={seed}: every surface reported 0 — the SHAPE is wrong, not p")
            lo = min(counts.values())
            per_seed.append(lo)
            worst.append(min(counts, key=lambda k: counts[k]))
        mean = sum(per_seed) / len(per_seed)
        rows.append({"p": p, "per_seed_min": per_seed, "mean_min": mean, "limiting": worst})

    best = max(rows, key=lambda r: r["mean_min"])

    # `--paired`: the seeds are MATCHED across grid points, so the paired difference is
    # the right comparison and it is much tighter than comparing two means. Reported as
    # the mean delta, the t statistic, and the win/loss/tie split — three numbers rather
    # than one, because a favourable mean with 5 of 20 seeds worse is not a result.
    paired: list[dict] = []
    if args.paired is not None:
        ref = float(args.paired)
        by_p = {r["p"]: r["per_seed_min"] for r in rows}
        if ref not in by_p:
            die(f"--paired {ref} is not in the grid {sorted(by_p)}")
        if len(seeds) < 3:
            die(f"--paired needs at least 3 seeds to form a variance; got {len(seeds)}")
        for p in sorted(by_p):
            if p == ref:
                continue
            d = [a - b for a, b in zip(by_p[ref], by_p[p])]
            sd = statistics.stdev(d)
            mean = statistics.mean(d)
            # A zero spread means every seed moved identically; report it rather than
            # dividing by zero and printing an infinity that reads as certainty.
            t = None if sd == 0 else mean / (sd / len(d) ** 0.5)
            paired.append({
                "vs": p,
                "mean_delta": mean,
                "t": t,
                "better": sum(1 for x in d if x > 0),
                "worse": sum(1 for x in d if x < 0),
                "tied": sum(1 for x in d if x == 0),
            })
    compared = False
    if args.control:
        if seeds != CONTROL_SEEDS:
            print(
                f"se-max-calibration: control comparison SKIPPED — 0032 published a "
                f"{CONTROL_SEEDS}-seed mean and this run used {seeds}. The surfaces are "
                f"still 0032's eight; only the published-number check is out of scope.",
                file=sys.stderr,
            )
        else:
            compared = True
            for r in rows:
                exp = CONTROL_PUBLISHED.get(r["p"])
                if exp is not None and abs(r["mean_min"] - exp) > 0.05:
                    failures.append(
                        f"control p={r['p']}: mean min {r['mean_min']:.1f} != 0032's published {exp}"
                    )

    if args.json:
        print(json.dumps({"surfaces": surfaces, "rows": rows, "argmax": best["p"],
                          "control": args.control, "silenced": silenced,
                          "paired": paired, "failures": failures}, indent=1))
    else:
        n = len(surfaces)
        print(f"se-max-calibration: max-min over {n} surface(s), seeds {seeds}"
              + ("  [CONTROL: 0032's eight]" if args.control else "")
              + (f"  [{silenced} SILENCED at 0.0]" if silenced else ""))
        print(f"  surfaces: {', '.join(s.removesuffix('_emit_prob') for s in surfaces)}")
        print(f"  {'p':>6} | {'per-seed min':<24} | {'mean min':>9} | limiting surface(s)")
        for r in rows:
            lim = sorted(set(x.removesuffix("_emit_prob") for x in r["limiting"]))
            mark = " <-" if r is best else "   "
            print(f"  {r['p']:>6} | {str(r['per_seed_min']):<24} | {r['mean_min']:>9.1f}{mark}| {', '.join(lim)}")
        print(f"  argmax: p = {best['p']}  (mean min {best['mean_min']:.1f})")
        if paired:
            print(f"  paired against p = {args.paired}, over the SAME {len(seeds)} seeds:")
            print(f"  {'vs':>6} | {'mean delta':>10} | {'t':>6} | better/worse/tied")
            for q in paired:
                tt = "  n/a " if q["t"] is None else f"{q['t']:+6.2f}"
                print(f"  {q['vs']:>6} | {q['mean_delta']:>+10.2f} | {tt} | "
                      f"{q['better']}/{q['worse']}/{q['tied']}")
            live = [abs(q["t"]) for q in paired if q["t"] is not None]
            if live:
                print(f"  |t| over the other points: {min(live):.2f} .. {max(live):.2f} — "
                      f"if the TOP of that range is small, this criterion is not selecting "
                      f"a grid point at all, whatever its argmax says")
        for f in failures:
            print(f"se-max-calibration: FAIL {f}", file=sys.stderr)
        if compared and not failures:
            print("  control: reproduces 0032's published table at every grid point")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
