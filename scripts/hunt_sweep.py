#!/usr/bin/env python3
"""hunt_sweep.py — the multi-profile campaign driver over `anvil hunt`.

Owning leaf: `CAPABILITY-BREADTH-EXPANSION.5a`.

`anvil hunt` fuzzes a seed sweep at ONE knob profile. A campaign that means to
let findings nominate work has to sweep the *knob space* as well, because the
seed axis at default knobs re-measures the corner every gate and every snapshot
already covers. This driver owns that second axis: it derives one `Config` per
profile, runs `anvil hunt` against each, and aggregates the reports. The
optional swarm comparison pairs a profile's config with a deterministic
subset of its active features at each seed.

NOT A FORK OF `scripts/anvil_hunt_action.sh`. That script resolves a released
binary and runs ONE `anvil hunt` for CI; it has no profile axis, no config
derivation and no aggregation. This one never downloads anything and never
re-implements the hunt loop — it shells out to the same CLI (decision `0017`:
the CLI is a shim over the API, and a campaign driver is a caller of the shim).

── WHY THE UNKNOWN-KEY FLOOR EXISTS (AND IS NOW BELT-AND-BRACES) ─────────────
REPAIRED UPSTREAM at `KNOB-ERGONOMICS-AND-PRESETS.3`: `Config` now carries
`#[serde(deny_unknown_fields)]`, so `anvil --config` REJECTS an unknown key by
name. This floor is kept because it fails EARLIER and more usefully — it names
the offending profile before a single seed runs, where the binary's error names
only the key — but it is no longer the only thing standing between a typo and a
campaign that measures the default. The paragraph below is the state that made
it load-bearing, kept because it is why the floor is written the way it is.

`Config` did not `deny_unknown_fields`, so `anvil --config` **silently ignored
a key it did not know** and fell back to that field's serde default. Measured
at `.5a` on this host: a config whose `fsm_prob` was renamed to `fsm_probb`
and set to `1.0` produced output BYTE-IDENTICAL to the default config, exit 0,
no diagnostic. (The same input now exits 1.) A campaign whose profiles are hand-written override dicts is
therefore one typo away from measuring the default profile eleven times and
reporting it as breadth — decision `0047`'s *the experiment did not run*,
arriving through the config rather than through a mutation.

So every override key is checked against the keys `anvil --dump-config` really
emits, and an unknown key is a HARD FAILURE (exit 2), never a warning. The key
set is DERIVED from the binary on every run, so a knob rename fails here rather
than silently narrowing the campaign.

── THE PROFILE REGISTRY ─────────────────────────────────────────────────────
Two kinds, and the distinction is decision `0033`'s shadow test, not taste:

  * `preset:<name>` — derived by running `anvil --profile <name> --dump-config`.
    `config::presets()` is already the authority for those four, so copying
    their overrides here would be a shadow. Nothing is copied; the binary is
    asked.
  * an override dict — AUTHORITATIVE. No set in the repository enumerates these
    breadth profiles, so there is nothing for them to fall out of date against
    (`0033` rule (a) test 1 fails ⇒ not a shadow). They exist because the four
    curated presets leave the motif, type, qualifier and duplication surfaces
    at their defaults, so no preset ever puts them in the same module.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import time
from collections import Counter
from collections.abc import Iterator

from tool_process import run_replay_tool

ROOT = pathlib.Path(__file__).resolve().parents[1]
DEFAULT_BIN = ROOT / "target/release/anvil"

# The standard HDL checks for a profile sweep. A missing tool appears in the
# per-seed tools_not_run field. Callers can select other tools with --tools.
DEFAULT_TOOLS = "verilator,yosys,iverilog"

# ── The profile registry ────────────────────────────────────────────────────
# name -> (preset-or-None, overrides). `overrides` keys are validated against
# the binary's own --dump-config key set before anything runs.
# A `case` with a constant selector prints as a plain `assign` of one arm, so it exercises no
# procedural form and no qualifier, and a net that reads it can never move. These profiles exist
# to exercise that structure, so they refuse a constant selector. Over 4 seeds and 256 vectors,
# moving nets in `all-live` went from 16,103 to 58,714 (TRUST-HARDENING.41). The rest keep the
# default, which is what keeps the static-fold path covered.
REFUSE_CONSTANT_SELECTOR = {"dynamic_decision_operand_prob": 1.0}
# The preset sets it for itself, in `config::presets()`, so this is the whole list and S11 holds it.
REFUSING_PROFILES = {"all-live", "motif-max", "qualifiers-max", "structured-emission-max"}
SHALLOW_TWO_CHILDREN = {
    "min_hierarchy_depth": 1,
    "max_hierarchy_depth": 1,
    "min_child_instances_per_module": 2,
    "max_child_instances_per_module": 2,
}

PROFILES: dict[str, tuple[str | None, dict]] = {
    # The control. Not decoration: every gate and every snapshot lives here, so
    # a finding at `default` would mean something the repo's own oracles missed.
    "default": (None, {}),
    # The four curated presets, derived from `config::presets()` via the binary.
    "arithmetic-heavy": ("arithmetic-heavy", {}),
    "deep-hierarchy": ("deep-hierarchy", {}),
    "structured-emission-max": ("structured-emission-max", {}),
    "sv2023-upopts": ("sv2023-upopts", {}),
    # ── Breadth profiles: the surfaces no preset raises ──────────────────────
    # Procedural motifs, including the standalone memory and FSM templates.
    "motif-max": (None, {
        # A shallow wrapper puts a general cone around the memory and FSM
        # leaf templates. Clock promotion needs a directly flop-driven output
        # on the top or a standalone module, so S13b checks that separately.
        **SHALLOW_TWO_CHILDREN,
        "max_width": 4, "flop_prob": 0.6,
        "memory_prob": 0.5, "fsm_prob": 0.5, "fsm_mealy_prob": 0.5,
        "multi_clock_prob": 0.5, "priority_encoder_prob": 0.3,
        "for_fold_prob": 0.3, "case_mux_prob": 0.2, "casez_mux_prob": 0.2,
        "comb_mux_prob": 0.3, **REFUSE_CONSTANT_SELECTOR,
    }),
    # Parameterized leaves can carry width overrides beneath a packed parent.
    # A short width range gives each projected group a chance to be uniform.
    "types-max": (None, {
        **SHALLOW_TWO_CHILDREN,
        "min_width": 2, "max_width": 4,
        "width_parameterization_prob": 0.6,
        "aggregate_prob": 0.6, "aggregate_array_prob": 0.6,
    }),
    # The two case qualifiers, with the selector knobs raised so they have
    # candidates (the `structured-emission-max` precedent: a preset may raise a
    # structural knob to keep its own surface from starving).
    "qualifiers-max": (None, {
        "unique_case_prob": 0.5, "priority_case_prob": 0.5,
        "case_mux_prob": 0.35, "casez_mux_prob": 0.35, "comb_mux_prob": 0.35,
        **REFUSE_CONSTANT_SELECTOR,
    }),
    # Node-ID and e-graph factorization make all four deduplication passes eligible.
    "dedup-identity": (None, {
        "min_hierarchy_depth": 2, "max_hierarchy_depth": 3,
        "min_child_instances_per_module": 2,
        "max_child_instances_per_module": 3,
        "hierarchy_module_dedup": True,
        "hierarchy_semantic_module_dedup": True,
        "hierarchy_sequential_module_dedup": True,
        "bisimulation_flop_merge": True,
        "identity_mode": "node-id", "factorization_level": "e-graph", "flop_prob": 0.35,
    }),
    # Exercise repeated arithmetic operands and mux arms. Add/Mul operand
    # uniqueness is relaxed at the unrestricted rate.
    "duplication": (None, {
        "operand_duplication_rate": 1.0, "mux_arm_duplication_rate": 0.5,
        "comb_mux_prob": 0.3, "share_prob": 0.5,
    }),
    # Mix procedural, structured, type and hierarchy features at the common
    # 2012 language target. The separate sv2023-upopts preset supplies union soft.
    "all-live": (None, {
        "sv_version": "2012",
        "memory_prob": 0.35, "fsm_prob": 0.35, "fsm_mealy_prob": 0.35,
        "multi_clock_prob": 0.35, "priority_encoder_prob": 0.2,
        "for_fold_prob": 0.2,
        "width_parameterization_prob": 0.35,
        "aggregate_prob": 0.35, "aggregate_array_prob": 0.35,
        "function_emit_prob": 0.25, "generate_loop_emit_prob": 0.25,
        "nested_generate_loop_emit_prob": 0.25,
        "task_emit_prob": 0.25, "cone_function_emit_prob": 0.25,
        "multi_output_task_emit_prob": 0.25, "mux_if_emit_prob": 0.25,
        "case_mux_if_emit_prob": 0.25, "casez_mux_if_emit_prob": 0.25,
        "unique_case_prob": 0.25, "priority_case_prob": 0.25,
        "comb_mux_prob": 0.35, "case_mux_prob": 0.35, "casez_mux_prob": 0.35,
        "min_hierarchy_depth": 2, "max_hierarchy_depth": 2,
        "min_child_instances_per_module": 2,
        "max_child_instances_per_module": 2,
        "hierarchy_sibling_route_prob": 0.5,
        "hierarchy_child_input_cone_prob": 0.5,
        "hierarchy_parent_flop_prob": 0.3, "flop_prob": 0.3,
        **REFUSE_CONSTANT_SELECTOR,
    }),
}


class SweepError(RuntimeError):
    """A floor tripped: the campaign cannot be trusted, so it does not run."""


# ── Config derivation ───────────────────────────────────────────────────────


def dump_config(binary: pathlib.Path, preset: str | None) -> dict:
    """The binary's own effective `Config`, optionally through a preset."""
    argv = [str(binary), "--dump-config"]
    if preset:
        argv += ["--profile", preset]
    r = subprocess.run(argv, capture_output=True, text=True, cwd=ROOT)
    if r.returncode != 0:
        raise SweepError(f"`{' '.join(argv)}` exited {r.returncode}: {r.stderr.strip()[:300]}")
    return json.loads(r.stdout)


def derive_config(binary: pathlib.Path, name: str, known_keys: set[str]) -> dict:
    """Derive one profile's `Config`, floored on every override key existing.

    The floor is not defensive tidiness. `anvil --config` now REJECTS an unknown
    key by name (`KNOB-ERGONOMICS-AND-PRESETS.3`, 2026-08-15), but this fires
    EARLIER and names the offending PROFILE where the binary names only the key.
    Before that repair it was the only guard: a typo yielded the DEFAULT profile
    under a breadth profile's name and the campaign reported coverage it never had.
    """
    preset, overrides = PROFILES[name]
    unknown = sorted(set(overrides) - known_keys)
    if unknown:
        raise SweepError(
            f"profile {name!r} sets knob(s) the binary does not define: {', '.join(unknown)}. "
            "the binary rejects an unknown key by name, but this floor fires first and "
            "names the profile: without it a typo would have run the default profile "
            "under this profile's name."
        )
    cfg = dump_config(binary, preset)
    cfg.update(overrides)
    return cfg


def derive_all(binary: pathlib.Path, names: list[str]) -> dict[str, dict]:
    """Derive every requested profile and hold the two set-level floors."""
    if not names:
        raise SweepError("empty profile set — refusing to report a campaign over nothing")
    base = dump_config(binary, None)
    known = set(base)
    if not known:
        raise SweepError("`anvil --dump-config` emitted no keys — the key floor cannot be read")

    out: dict[str, dict] = {}
    for name in names:
        cfg = derive_all_one(binary, name, known, base)
        out[name] = cfg
    return out


def derive_all_one(
    binary: pathlib.Path, name: str, known: set[str], base: dict
) -> dict:
    """One profile, plus the *distinctness* floor.

    A profile that resolves byte-identically to `default` measures the default
    corner a second time under another name. Only `default` may do that.
    """
    cfg = derive_config(binary, name, known)
    if name != "default":
        differing = {k for k in cfg if cfg[k] != base.get(k)} - {"seed"}
        if not differing:
            raise SweepError(
                f"profile {name!r} resolves to the DEFAULT config — it would re-measure the "
                "control under a breadth profile's name"
            )
    return cfg


def omission_knobs(known_keys: set[str]) -> list[str]:
    """Read the reducer's registry of knobs with a meaningful disabled value."""
    source = (ROOT / "src/downstream/mod.rs").read_text(encoding="utf-8")
    _, start, rest = source.partition("fn prob_knobs() -> Vec<ProbKnob> {\n")
    table, end, _ = rest.partition("\n}")
    names = re.findall(r'^\s*name: "([a-z0-9_]+)",$', table, re.M)
    if not start or not end or not names or len(set(names)) != len(names) or len(names) != table.count("ProbKnob {"):
        raise SweepError("could not read the downstream probability-to-zero registry")
    unknown = set(names) - known_keys
    if unknown:
        raise SweepError(f"the binary lacks registered omission knobs: {', '.join(sorted(unknown))}")
    return names


def omit_features(config: dict, profile: str, seed: int, knobs: list[str]) -> tuple[dict, list[str]]:
    omitted = [
        name for name in knobs
        if config[name] > 0 and hashlib.sha256(f"{profile}:{seed}:{name}".encode()).digest()[0] < 128
    ]
    return {**config, **dict.fromkeys(omitted, 0.0)}, omitted


# ── Firing census ───────────────────────────────────────────────────────────


def declared_surface(name: str) -> set[str]:
    """The knobs a profile exists to exercise (its own probability overrides).

    A preset-backed profile declares nothing here: `config::presets()` owns
    what it sets, and re-listing it would be the shadow this file refuses.
    """
    _preset, overrides = PROFILES[name]
    return {k for k, v in overrides.items() if isinstance(v, float)}


def is_roll_capable(binary: pathlib.Path, knob: str) -> bool:
    """Does `knob` have a `KnobId` row — i.e. can `roll_knob` ever record it?

    DERIVED FROM THE BINARY, and that is the whole point. `coverage_readout`
    only ever names knobs that go through `roll_knob`, so a *threshold*
    parameter consumed directly (`operand_duplication_rate`, read as
    `m.operand_duplication_rate < 1.0`) is **correctly** absent from it — it is
    not a Bernoulli knob and was never rolled. Reporting that as *"never
    rolled"* beside a genuinely inert knob is the cry-wolf that gets a census
    ignored, and the first version of this file did exactly that on two knobs.

    `--steer` is the oracle because it already errors by name on anything that
    is not a knob or a category, so the answer comes from `KnobId` itself
    rather than from a list here that would go stale the day a row is added.
    """
    r = subprocess.run(
        [str(binary), "--seed", "1", "--steer", f"{knob}=1.0", "--dump-config"],
        capture_output=True, text=True, cwd=ROOT,
    )
    return r.returncode == 0


def firing_census(
    binary: pathlib.Path, name: str, cfg_path: pathlib.Path, seeds: int,
    roll_capable=is_roll_capable,
) -> dict:
    """How often each knob actually fired over `seeds` generation-only runs.

    Spawns no downstream tool. Splits the profile's declared surface into
    fired / rolled-but-never-fired / **never rolled** / not-roll-based, because
    those are four different facts and only the third is a defect signal: a
    knob that is never even ROLLED means the pass does not run in this lane at
    all, where one that rolls and loses is just probability.
    """
    fires: dict[str, list[int]] = {}
    for seed in range(1, seeds + 1):
        r = subprocess.run(
            [str(binary), "--config", str(cfg_path), "--seed", str(seed),
             "--count", "1", "--introspect"],
            capture_output=True, text=True, cwd=ROOT,
        )
        if r.returncode != 0:
            raise SweepError(
                f"firing census for {name!r} seed {seed} exited {r.returncode}: "
                f"{r.stderr.strip()[:300]}"
            )
        rates = json.loads(r.stdout)["introspection"]["coverage_readout"]["knob_fire_rates"]
        for knob, rec in rates.items():
            acc = fires.setdefault(knob, [0, 0])
            acc[0] += rec["attempts"]
            acc[1] += rec["fires"]

    declared = declared_surface(name)
    rollable = {k for k in declared if roll_capable(binary, k)}
    fired = sorted(k for k, (_a, f) in fires.items() if f)
    return {
        "seeds": seeds,
        "fired": {k: fires[k] for k in fired},
        "declared": sorted(declared),
        "declared_fired": sorted(declared & set(fired)),
        "declared_rolled_never_fired": sorted(
            k for k in rollable if k in fires and not fires[k][1]
        ),
        # The signal. A roll-capable knob the coverage readout never once names
        # was never rolled in this lane.
        "declared_never_rolled": sorted(k for k in rollable if k not in fires),
        # Expected silence, kept separate so it cannot be read as the above.
        "not_roll_based": sorted(declared - rollable),
        # A profile whose whole roll-capable surface is silent measures nothing.
        # Reported, never raised: `default` and the presets declare nothing, and
        # a genuinely inert knob is exactly the finding a campaign wants.
        "vacuous": bool(rollable) and not (rollable & set(fired)),
    }


# ── The campaign ────────────────────────────────────────────────────────────


def detection_sensitivity(n: int) -> dict:
    probability = 0.95
    rate = -math.expm1(math.log1p(-probability) / n) if n else None
    return {"eligible_seeds": n, "detection_probability": probability, "minimum_finding_rate": rate}


def zero_finding_sensitivity(report: dict, diff_sim: bool) -> dict | None:
    """Estimate the detection rate from distinct seeds with complete checks."""
    summary, verdicts = report.get("summary"), report.get("verdicts")
    if (not isinstance(summary, dict) or summary.get("n_failures") != 0
            or report.get("failures") != [] or not isinstance(verdicts, list)
            or len(verdicts) != summary.get("n_seeds")):
        return None

    eligible_seeds = set()
    for verdict in verdicts:
        if not isinstance(verdict, dict) or type(verdict.get("seed")) is not int:
            return None
        if verdict.get("ok") is not True or verdict.get("declined") or verdict.get("tools_not_run"):
            continue
        if diff_sim:
            simulation = verdict.get("diff_sim")
            if (not isinstance(simulation, dict) or simulation.get("ran") is not True
                    or type(simulation.get("compared_tokens")) is not int
                    or simulation["compared_tokens"] <= 0):
                continue
        eligible_seeds.add(verdict["seed"])

    return detection_sensitivity(len(eligible_seeds))


def run_profile(
    binary: pathlib.Path, name: str, cfg_path: pathlib.Path, args: argparse.Namespace,
    *, work: pathlib.Path | None = None,
) -> dict:
    argv = [
        str(binary), "hunt",
        "--seed", str(args.base_seed),
        "--seeds", str(args.seeds),
        "--config", str(cfg_path),
        "--tools", args.tools,
        "--yosys-mode", args.yosys_mode,
    ]
    if args.divergence:
        argv.append("--divergence")
    if args.diff_sim:
        argv.append("--diff-sim")
    if not args.minimize:
        argv.append("--no-minimize")
    else:
        argv += ["--budget", str(args.budget)]
    if args.out:
        argv += ["--out", str(pathlib.Path(args.out) / name)]

    started = time.monotonic()
    try:
        if work is None:
            r = subprocess.run(
                argv, capture_output=True, text=True, cwd=ROOT,
                timeout=args.timeout if args.timeout else None,
            )
        else:
            r = run_replay_tool(argv, work, args.timeout or 180, cwd=ROOT)
        rc, stdout, stderr = r.returncode, r.stdout, r.stderr
        timed_out = False
    except subprocess.TimeoutExpired:
        rc, stdout, stderr, timed_out = None, "", "", True
    elapsed = time.monotonic() - started

    report = None
    if stdout.strip():
        try:
            report = json.loads(stdout)
        except json.JSONDecodeError:
            report = None
    if not isinstance(report, dict):
        report = None
    if work is not None and report is not None:
        rows = report.get("verdicts")
        if (report.get("base_seed") != args.base_seed or report.get("seeds") != 1
                or not isinstance(rows, list) or len(rows) != 1
                or not isinstance(rows[0], dict) or rows[0].get("seed") != args.base_seed):
            report = None
            stderr = "hunt returned a report for a different seed or case count"
        elif not isinstance(rows[0].get("run_id"), str) or not rows[0]["run_id"]:
            report = None
            stderr = "hunt returned a verdict without a run ID"

    result = {
        "profile": name,
        "argv": argv,
        "seconds": round(elapsed, 1),
        "exit_code": rc,
        "timed_out": timed_out,
        "stderr_tail": stderr.strip()[-500:],
        "summary": (report or {}).get("summary"),
        "failures": (report or {}).get("failures", []),
    }
    if work is not None and report is not None:
        verdict = report["verdicts"][0]
        result["run_id"] = verdict["run_id"]
        result["skipped_tools"] = verdict.get("tools_not_run", [])
        simulation = verdict.get("diff_sim")
        result["diff_sim_ran"] = isinstance(simulation, dict) and simulation.get("ran") is True
        if isinstance(simulation, dict):
            result["diff_sim_compared_tokens"] = simulation.get("compared_tokens")
    elif rc == 0 and report is not None:
        sensitivity = zero_finding_sensitivity(report, args.diff_sim)
        if sensitivity is not None:
            result["zero_finding_sensitivity"] = sensitivity
    return result


def swarm_path(value: str) -> pathlib.Path:
    path = (ROOT / value).resolve()
    if not path.is_relative_to(ROOT / ".cache/scratch"):
        raise SweepError("swarm output directories must be under .cache/scratch")
    return path.relative_to(ROOT)


def run_swarm_case(
    binary: pathlib.Path, args: argparse.Namespace, name: str, seed: int,
    arm: str, config: dict, config_dir: pathlib.Path,
) -> dict:
    tag = f"{name}/{seed}/{arm}"
    path = config_dir / f"{tag}.json"
    work = ROOT / path.with_suffix("")
    work.mkdir(parents=True, exist_ok=True)
    (ROOT / path).write_text(json.dumps(config, indent=2) + "\n", encoding="utf-8")
    case = {"profile": tag, "seed": seed, "arm": arm, "config": path.as_posix()}
    argv = [str(binary), "--config", str(path), "--seed", str(seed), "--dump-config"]
    started = time.monotonic()
    try:
        checked = run_replay_tool(argv, work, 10, cwd=ROOT)
        if checked.returncode == 0:
            if json.loads(checked.stdout) != config:
                raise ValueError("the public config resolver changed the case")
            if not args.derive_only:
                single = argparse.Namespace(**{**vars(args), "base_seed": seed, "seeds": 1})
                run = run_profile(binary, tag, path, single, work=work)
                status = "reported" if run["exit_code"] == 0 and run["summary"] else "instrument_error"
                if status == "instrument_error":
                    run.update(summary=None, failures=[])
                return {**case, **run, "status": status}
            status = "validated"
        else:
            status = "invalid_config" if checked.returncode == 1 else "instrument_error"
        rc, stderr, timed_out = checked.returncode, checked.stderr, False
    except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
        status = "instrument_error"
        rc, stderr, timed_out = None, str(exc), isinstance(exc, subprocess.TimeoutExpired)
    return {**case, "status": status, "argv": argv, "exit_code": rc, "stderr_tail": stderr.strip()[-500:],
            "timed_out": timed_out, "seconds": round(time.monotonic() - started, 1),
            "summary": None, "failures": []}


def unanswered_tool(failure: dict) -> str | None:
    """Keep absent tool decisions distinct from legality findings."""
    verdicts = (failure.get("divergence") or {}).get("verdicts", [])
    observed = {failure["detection"], *(row["verdict"] for row in verdicts)}
    return next((name for name in ("timeout", "interrupted", "not_started") if name in observed), None)


def swarm_outcome(run: dict, diff_sim: bool) -> str:
    if run["status"] != "reported":
        return run["status"]
    summary, failures = run["summary"], run["failures"]
    if (not isinstance(summary, dict) or not isinstance(failures, list)
            or not isinstance(run.get("skipped_tools"), list)):
        return "instrument_error"
    counts = tuple(summary.get(field) for field in ("n_clean", "n_failures", "n_declined"))
    if (summary.get("n_seeds") != 1 or counts not in ((1, 0, 0), (0, 1, 0), (0, 0, 1))
            or len(failures) != counts[1]):
        return "instrument_error"
    if counts[2]:
        return "declined"
    if failures:
        failure = failures[0]
        if (not isinstance(failure, dict) or failure.get("seed") != run["seed"]
                or failure.get("run_id") != run.get("run_id")
                or not all(isinstance(failure.get(field), str) and failure[field]
                           for field in ("run_id", "failing_tool", "detection"))
                or not isinstance(failure.get("first_error"), (type(None), str))):
            return "instrument_error"
        detection = failure["detection"]
        if detection == "generator_invalid_artifact":
            return "generator_finding"
        return unanswered_tool(failure) or "downstream_finding"
    compared = run.get("diff_sim_compared_tokens")
    if run.get("skipped_tools") or (
        diff_sim and (not run.get("diff_sim_ran") or type(compared) is not int or compared <= 0)
    ):
        return "incomplete_coverage"
    return "clean"


def finding_signature(failure: dict) -> tuple[str, str, str]:
    diagnostic = (failure.get("first_error") or "").strip().partition("\n")[0]
    diagnostic = re.sub(r'(?:[^\s:()"\']*/)?(?:mod|design)_\d+_\d+\.sv(?::\d+){0,2}',
                        "generated.sv", diagnostic)
    diagnostic = re.sub(r"\b(mod|design)_\d+_\d+\b", r"\1", diagnostic)
    return failure["failing_tool"], failure["detection"], " ".join(diagnostic.split())


def swarm_findings(run: dict) -> list[tuple[str, str, str]]:
    if run["outcome"] == "downstream_finding":
        return [finding_signature(run["failures"][0])]
    if run["outcome"] not in ("timeout", "interrupted", "not_started"):
        return []
    divergence = run["failures"][0].get("divergence") or {}
    return [
        finding_signature({"failing_tool": row["tool"], "detection": "warning" if row["verdict"] == "warn" else row["verdict"],
                           "first_error": row.get("first_message")})
        for row in divergence.get("verdicts", []) if row["verdict"] in ("warn", "reject", "crash")
    ]


def compare_swarm(pairs: list[dict], runs: list[dict]) -> dict:
    arms = {}
    comparable = Counter()
    profile_attempts = Counter(pair["profile"] for pair in pairs)
    profile_complete = Counter()
    profile_findings = Counter()
    complete_labels = {
        (): "both_clean",
        ("curated",): "curated_only",
        ("subset",): "subset_only",
        ("curated", "subset"): "both_findings",
    }
    pair_counts = Counter(dict.fromkeys([*complete_labels.values(), "incomplete"], 0))
    for arm in ("curated", "subset"):
        samples = [run for run in runs if run["arm"] == arm]
        signatures = Counter(signature for run in samples for signature in swarm_findings(run))
        arms[arm] = {
            "outcomes": dict(sorted(Counter(run["outcome"] for run in samples).items())),
            "signatures": [{"tool": tool, "detection": kind, "diagnostic": line, "count": count}
                           for (tool, kind, line), count in sorted(signatures.items())],
        }
    for spec, curated, subset in zip(pairs, runs[::2], runs[1::2], strict=True):
        pair = (curated, subset)
        if any(run["outcome"] not in ("clean", "downstream_finding") or run["skipped_tools"] for run in pair):
            pair_counts["incomplete"] += 1
            continue
        found = tuple(run["arm"] for run in pair if run["outcome"] == "downstream_finding")
        comparable.update(found)
        name = spec["profile"]
        profile_complete[name] += 1
        profile_findings.update((name, arm) for arm in found)
        pair_counts[complete_labels[found]] += 1
    evaluated = len(runs) // 2 - pair_counts["incomplete"]
    for arm, result in arms.items():
        result["findings_in_comparable_pairs"] = comparable[arm]
        result["failure_rate"] = comparable[arm] / evaluated if evaluated else None
    profiles = {}
    for name, attempts in profile_attempts.items():
        complete = profile_complete[name]
        profile_arms = {}
        for arm in arms:
            count = profile_findings[name, arm]
            row = {"findings_in_comparable_pairs": count}
            if count == 0:
                row["zero_finding_sensitivity"] = detection_sensitivity(complete)
            profile_arms[arm] = row
        profiles[name] = {"requested_seeds": attempts, "comparable_seeds": complete, "arms": profile_arms}
    return {"comparable_pairs": evaluated, "pair_counts": dict(sorted(pair_counts.items())),
            "arms": arms, "profiles": profiles}


def swarm_campaign(binary: pathlib.Path, args: argparse.Namespace) -> dict:
    if binary.is_absolute() and binary.is_relative_to(ROOT):
        binary = binary.relative_to(ROOT)
    if not args.derive_only:
        missing = [name for name in args.tools.split(",") if not shutil.which(name.strip())]
        if missing:
            raise SweepError(f"swarm tools unavailable: {', '.join(missing)}")
    configs = derive_all(binary, args.profiles)
    knobs = omission_knobs(set(next(iter(configs.values()))))
    config_root = ROOT / swarm_path(args.config_dir)
    bundle_root = swarm_path(args.out) if args.out else None
    config_root.mkdir(parents=True, exist_ok=True)
    config_dir = pathlib.Path(tempfile.mkdtemp(prefix="swarm-", dir=config_root)).relative_to(ROOT)
    if bundle_root:
        args = argparse.Namespace(**{**vars(args), "out": str(bundle_root / config_dir.name)})
    pairs, runs = [], []
    progress = config_dir / "progress.jsonl"
    with (ROOT / progress).open("w", encoding="utf-8") as journal:
        for seed in range(args.base_seed, args.base_seed + args.seeds):
            for name, config in configs.items():
                curated = {**config, "seed": seed}
                subset, omitted = omit_features(curated, name, seed, knobs)
                pairs.append({"profile": name, "seed": seed, "omitted": omitted})
                for arm, effective in (("curated", curated), ("subset", subset)):
                    run = run_swarm_case(binary, args, name, seed, arm, effective, config_dir)
                    run["outcome"] = swarm_outcome(run, args.diff_sim)
                    if run["outcome"] == "instrument_error" and run["status"] == "reported":
                        run.update(status="instrument_error", summary=None, failures=[],
                                   stderr_tail="hunt returned inconsistent outcome or failure data")
                    runs.append(run)
                    print(json.dumps(run), file=journal, flush=True)
    swarm = {"omission_knobs": knobs, "pairs": pairs, "case_timeout_seconds": args.timeout or 180,
             "progress": str(progress)}
    if not args.derive_only:
        swarm["comparison"] = compare_swarm(pairs, runs)
    return {
        "base_seed": args.base_seed, "seeds": args.seeds, "tools": args.tools, "yosys_mode": args.yosys_mode,
        "axes": {"divergence": args.divergence, "diff_sim": args.diff_sim, "minimize": args.minimize},
        "profiles": args.profiles, "config_dir": str(config_dir), "firing_census": {}, "runs": runs,
        "swarm": swarm,
    }


def campaign(binary: pathlib.Path, args: argparse.Namespace) -> dict:
    if getattr(args, "swarm", False):
        return swarm_campaign(binary, args)
    names = args.profiles
    configs = derive_all(binary, names)

    cfg_dir = pathlib.Path(args.config_dir)
    cfg_dir.mkdir(parents=True, exist_ok=True)
    paths = {}
    for name, cfg in configs.items():
        p = cfg_dir / f"{name}.json"
        p.write_text(json.dumps(cfg, indent=2) + "\n")
        paths[name] = p

    census = {}
    if args.firing_seeds:
        for name in names:
            census[name] = firing_census(binary, name, paths[name], args.firing_seeds)

    runs = [] if args.derive_only else [
        run_profile(binary, name, paths[name], args) for name in names
    ]

    return {
        "base_seed": args.base_seed,
        "seeds": args.seeds,
        "tools": args.tools,
        "yosys_mode": args.yosys_mode,
        "axes": {
            "divergence": args.divergence,
            "diff_sim": args.diff_sim,
            "minimize": args.minimize,
        },
        "profiles": names,
        "config_dir": str(cfg_dir),
        "firing_census": census,
        "runs": runs,
    }


def sensitivity_description(sensitivity: dict) -> str:
    rate = sensitivity["minimum_finding_rate"]
    if rate is None:
        return "Detection sensitivity is unavailable."
    return (f"A finding rate of {rate:.2%} per seed gives a modeled "
            f"{sensitivity['detection_probability']:.0%} chance of at least one finding.")


def render(result: dict) -> str:
    lines = []
    a = result["axes"]
    lines.append(
        f"campaign: {len(result['profiles'])} profile(s) x {result['seeds']} seed(s) "
        f"from {result['base_seed']}  tools={result['tools']}  "
        f"yosys={result['yosys_mode']}  "
        f"divergence={a['divergence']} diff_sim={a['diff_sim']} minimize={a['minimize']}"
    )
    if "swarm" in result:
        swarm = result["swarm"]
        pairs = swarm["pairs"]
        changed = sum(bool(pair["omitted"]) for pair in pairs)
        lines.append(f"swarm: {len(pairs)} curated/subset pairs, {changed} with at least one active knob omitted")
        if comparison := swarm.get("comparison"):
            evaluated = comparison["comparable_pairs"]
            lines.append(f"  {evaluated} complete pairs, {len(pairs) - evaluated} incomplete")
            for arm, row in comparison["arms"].items():
                count, rate = row["findings_in_comparable_pairs"], row["failure_rate"]
                displayed = f"{count}/{evaluated} ({rate:.1%})" if rate is not None else "unavailable"
                lines.append(f"  {arm} failure rate {displayed}")
            for name, profile in comparison.get("profiles", {}).items():
                complete, attempts = profile["comparable_seeds"], profile["requested_seeds"]
                for arm, row in profile["arms"].items():
                    if sensitivity := row.get("zero_finding_sensitivity"):
                        lines.append(f"  {name} {arm} matched on {complete}/{attempts} seeds. "
                                     f"{sensitivity_description(sensitivity)}")
    if result["firing_census"]:
        lines.append("")
        lines.append(
            f"{'profile':<26} {'declared':>9} {'fired':>6} {'never-rolled':>13} "
            f"{'not-roll':>9}  verdict"
        )
        for name, c in result["firing_census"].items():
            verdict = "VACUOUS" if c["vacuous"] else ("-" if not c["declared"] else "live")
            lines.append(
                f"{name:<26} {len(c['declared']):>9} {len(c['declared_fired']):>6} "
                f"{len(c['declared_never_rolled']):>13} {len(c['not_roll_based']):>9}  {verdict}"
            )
            for knob in c["declared_never_rolled"]:
                lines.append(f"{'':<26} NEVER ROLLED (roll-capable, 0 attempts): {knob}")
            for knob in c["not_roll_based"]:
                lines.append(f"{'':<26} not roll-based (no KnobId row, silence expected): {knob}")
    if result["runs"]:
        lines.append("")
        lines.append(
            f"{'profile':<26} {'secs':>7} {'rc':>4} {'seeds':>6} {'clean':>6} "
            f"{'fail':>5} {'declined':>9}"
        )
        for r in result["runs"]:
            s = r["summary"] or {}
            lines.append(
                f"{r['profile']:<26} {r['seconds']:>7} "
                f"{'TIMEOUT' if r['timed_out'] else r['exit_code']:>4} "
                f"{s.get('n_seeds', '-'):>6} {s.get('n_clean', '-'):>6} "
                f"{s.get('n_failures', '-'):>5} {s.get('n_declined', '-'):>9}"
            )
        # A clean row can mean the simulators agreed or that one was never there.
        checked = [(r["profile"], (r["summary"] or {}).get("diff_sim")) for r in result["runs"]]
        if any(d is not None for _, d in checked):
            lines.append("")
            lines.append(f"{'profile':<26} {'diff-sim asked':>14} {'ran':>5} {'not-run':>8} {'faulted':>8} {'compared':>10} {'masked':>8}")
            for profile, d in checked:
                d = d or {}
                lines.append(
                    f"{profile:<26} {d.get('n_asked', '-'):>14} {d.get('n_ran', '-'):>5} {d.get('n_not_run', '-'):>8} {d.get('n_faulted', '-'):>8} "
                    f"{d.get('compared_tokens', '-'):>10} {d.get('masked_tokens', '-'):>8}"
                )
        for r in result["runs"]:
            missing = (r["summary"] or {}).get("tools_not_run")
            if missing:
                lines.append(f"{r['profile']}: tools that did not run, as tool:seeds: {missing}")
            if sensitivity := r.get("zero_finding_sensitivity"):
                eligible = sensitivity["eligible_seeds"]
                total = r["summary"]["n_seeds"]
                lines.append(f"{r['profile']} completed every requested check on {eligible}/{total} seeds. "
                             f"{sensitivity_description(sensitivity)}")
            if r.get("status") in ("invalid_config", "instrument_error"):
                lines.append(f"{r['profile']} {r['status']} {r['stderr_tail']}")
            if r.get("outcome") in ("timeout", "interrupted", "not_started"):
                lines.append(f"{r['profile']} {r['outcome']}")
        findings = [(r["profile"], f) for r in result["runs"]
                    if r.get("outcome", "downstream_finding") in ("downstream_finding", "generator_finding")
                    for f in r["failures"]]
        lines.append("")
        lines.append(f"findings: {len(findings)}")
        for prof, f in findings:
            lines.append(
                f"  {prof} seed={f['seed']} detection={f['detection']} "
                f"tool={f['failing_tool']} run_id={f['run_id']}"
            )
            if f.get("first_error"):
                lines.append(f"      {f['first_error'][:200]}")
    return "\n".join(lines)


# ── Self-test (rung R1: in-process rebinding + swept parameters) ────────────


def generated_seed_metrics(binary: pathlib.Path, cfg: dict, seeds: range,
                           work: pathlib.Path) -> Iterator[tuple[list[dict], list[dict]]]:
    """Read module and design metrics from one actual generation per seed."""
    def walk(node, found: list[dict]) -> None:
        if isinstance(node, dict):
            if "num_statically_folded_case_mux_blocks" in node:
                found.append(node)
            else:
                for value in node.values():
                    walk(value, found)
        elif isinstance(node, list):
            for value in node:
                walk(value, found)

    work.mkdir(parents=True, exist_ok=True)
    path = work / "profile.json"
    path.write_text(json.dumps(cfg, indent=2) + "\n")
    for seed in seeds:
        out = work / f"seed{seed}"
        shutil.rmtree(out, ignore_errors=True)
        r = subprocess.run([str(binary), "--seed", str(seed), "--config", str(path), "--out", str(out)],
                           capture_output=True, text=True, cwd=ROOT)
        if r.returncode != 0:
            raise SweepError(f"seed {seed} exited {r.returncode}: {r.stderr.strip()[:200]}")
        manifest = json.loads((out / "manifest.json").read_text())
        modules: list[dict] = []
        walk(manifest, modules)
        if not modules:
            raise SweepError(f"seed {seed}: the manifest holds no module metrics")
        designs = [item["metrics"] for item in manifest.get("designs", [])]
        shutil.rmtree(out, ignore_errors=True)
        yield modules, designs


def structured_gates(binary: pathlib.Path, cfg: dict, seeds: range, work: pathlib.Path) -> tuple[int, int]:
    """Count retained structured gates and the subset the emitter folds."""
    present = folded = 0
    for modules, _ in generated_seed_metrics(binary, cfg, seeds, work):
        for metrics in modules:
            histogram = metrics.get("gates_by_kind")
            if not isinstance(histogram, dict):
                raise SweepError("module metrics lack the retained gate histogram")
            module_present = sum(count for kind, count in histogram.items()
                                 if kind in ("case_mux", "casez_mux") or kind.startswith("for_fold_"))
            module_folded = (metrics["num_statically_folded_case_mux_blocks"]
                             + metrics["num_statically_folded_casez_mux_blocks"]
                             + metrics["num_statically_folded_for_fold_blocks"])
            if module_folded > module_present:
                raise SweepError(f"module counts {module_folded} folds across {module_present} retained gates")
            present += module_present
            folded += module_folded
    return present, folded


def self_test(binary: pathlib.Path) -> int:
    """Prove each floor FIRES and stays SILENT on the real registry.

    Rung R1 (`0047`) up to S10: every carrier is an in-process rebinding or a
    fabricated argument, so there is no file substitution that can silently fail
    to apply and no `negative_control.sh` exit 9 to hit. S11 and S12 read the real
    registry and real designs, so their controls are file substitutions.
    """
    rows: list[tuple[str, bool, str]] = []

    def row(label: str, ok: bool, detail: str = "") -> None:
        rows.append((label, ok, detail))

    # S0 — the REAL registry is silent first (the saturated-instrument trap:
    # a floor that already fires proves nothing about the mutation below).
    try:
        derive_all(binary, list(PROFILES))
        row("S0 real registry derives clean", True)
    except SweepError as e:
        row("S0 real registry derives clean", False, str(e))

    base = dump_config(binary, None)
    known = set(base)

    # S1 — an unknown knob key is a HARD failure. This is the row that matters:
    # without it a typo runs the default config under a breadth profile's name.
    saved = PROFILES["motif-max"]
    try:
        PROFILES["motif-max"] = (None, dict(saved[1], fsm_probb=1.0))
        try:
            derive_config(binary, "motif-max", known)
            row("S1 unknown knob key fires", False, "no SweepError raised")
        except SweepError as e:
            row("S1 unknown knob key fires", "does not define" in str(e), str(e)[:90])
    finally:
        PROFILES["motif-max"] = saved

    # S2 — the near miss: a knob the binary DOES define stays silent, so S1 is
    # not passing on any override at all.
    saved = PROFILES["motif-max"]
    try:
        PROFILES["motif-max"] = (None, dict(saved[1], fsm_prob=1.0))
        derive_config(binary, "motif-max", known)
        row("S2 known knob key silent", True)
    except SweepError as e:
        row("S2 known knob key silent", False, str(e))
    finally:
        PROFILES["motif-max"] = saved

    # S3 — a profile that resolves to the default config fires the distinctness
    # floor. Delete the subject (`DOCTRINE_ENFORCEMENT.md` §9): empty overrides.
    saved = PROFILES["motif-max"]
    try:
        PROFILES["motif-max"] = (None, {})
        try:
            derive_all_one(binary, "motif-max", known, base)
            row("S3 default-equivalent profile fires", False, "no SweepError raised")
        except SweepError as e:
            row("S3 default-equivalent profile fires", "DEFAULT config" in str(e), str(e)[:90])
    finally:
        PROFILES["motif-max"] = saved

    # S4 — but `default` itself is allowed to equal the default.
    try:
        derive_all_one(binary, "default", known, base)
        row("S4 control profile exempt", True)
    except SweepError as e:
        row("S4 control profile exempt", False, str(e))

    # S5 — the empty-set floor (a campaign over nothing must not read clean).
    try:
        derive_all(binary, [])
        row("S5 empty profile set fires", False, "no SweepError raised")
    except SweepError as e:
        row("S5 empty profile set fires", "empty profile set" in str(e), str(e)[:90])

    # S6 — a preset-backed profile really goes THROUGH the preset: swap the
    # preset name and the derived config must move. Proves the four curated
    # rows are derived from `config::presets()` and not silently defaulted.
    saved = PROFILES["arithmetic-heavy"]
    try:
        plain = derive_config(binary, "default", known)
        preset_cfg = derive_config(binary, "arithmetic-heavy", known)
        row("S6 preset derivation is live", preset_cfg != plain)
    finally:
        PROFILES["arithmetic-heavy"] = saved

    # S7 — the firing census reports a NEVER-ROLLED knob as such rather than
    # folding it into "did not fire". The two are different facts and only the
    # first says the pass never ran in this lane.
    census_probe = {
        "declared": ["a_prob", "b_prob"],
        "fired": {"a_prob": [3, 1]},
    }
    never = [k for k in census_probe["declared"] if k not in census_probe["fired"]]
    row("S7 never-rolled is its own class", never == ["b_prob"], f"never={never}")

    # S8 — the roll-capability oracle DISCRIMINATES. Phrased so it cannot go
    # stale: a fabricated name must be rejected and *some* declared knob in the
    # real registry must be accepted. Pinning which knob is in which class would
    # be a shadow of `KnobId` that a new row silently falsifies.
    fabricated = is_roll_capable(binary, "no_such_knob_xyz_prob")
    declared_any = sorted(set().union(*(declared_surface(n) for n in PROFILES)))
    accepted = [k for k in declared_any if is_roll_capable(binary, k)]
    row("S8 roll-capability probe discriminates",
        (not fabricated) and bool(accepted),
        f"fabricated={fabricated} accepted={len(accepted)}/{len(declared_any)}")

    # S9 — exercise both silence buckets with a declared knob the generated
    # design cannot roll. A production profile is free to exercise every knob.
    try:
        from unittest.mock import patch

        cfg_dir = ROOT / ".cache/scratch/hunt/selftest"
        cfg_dir.mkdir(parents=True, exist_ok=True)
        name, knob = "silence-control", "synthetic_silent_prob"
        cfg_path = cfg_dir / f"{name}.json"
        cfg_path.write_text(json.dumps(dump_config(binary, None), indent=2) + "\n")
        with patch.dict(PROFILES, {name: (None, {knob: 0.5})}):
            none_capable = firing_census(binary, name, cfg_path, 1, roll_capable=lambda *_: False)
            all_capable = firing_census(binary, name, cfg_path, 1, roll_capable=lambda *_: True)
        ok = (
            none_capable["not_roll_based"] == [knob]
            and none_capable["declared_never_rolled"] == []
            and all_capable["not_roll_based"] == []
            and all_capable["declared_never_rolled"] == [knob]
        )
        row("S9 silence buckets track the probe", ok,
            f"not roll-based: {none_capable['not_roll_based']}; never rolled: {all_capable['declared_never_rolled']}")
    except SweepError as e:
        row("S9 silence buckets track the probe", False, str(e))

    # S10 — the table says whether a requested simulator check ran, and only then.
    sweep = {"axes": {"divergence": False, "diff_sim": True, "minimize": False}, "profiles": ["p"], "seeds": 1, "base_seed": 0,
             "tools": "verilator", "yosys_mode": "without-abc", "firing_census": {},
             "runs": [{"profile": "p", "seconds": 1, "timed_out": False, "exit_code": 0, "failures": [],
                       "summary": {"n_seeds": 1, "n_clean": 1, "n_failures": 0, "n_declined": 0,
                                   "diff_sim": {"n_asked": 1, "n_ran": 0, "n_not_run": 1, "compared_tokens": 0, "masked_tokens": 0}}}]}
    shown = render(sweep)
    del sweep["runs"][0]["summary"]["diff_sim"]
    row("S10 the table reports a check that did not run, and is silent when none was asked",
        "not-run" in shown and "not-run" not in render(sweep))

    # S11 — which profiles refuse a constant selector, read through the binary so the preset's
    # own value counts. The list is exact: moving a profile on or off should be a decision.
    try:
        known_keys = set(dump_config(binary, None))
        refusing = {n for n in PROFILES
                    if derive_config(binary, n, known_keys)["dynamic_decision_operand_prob"] == 1.0}
        row("S11 exactly the structure profiles refuse a constant selector",
            refusing == REFUSING_PROFILES, f"refusing={sorted(refusing)}")
    except SweepError as e:
        row("S11 exactly the structure profiles refuse a constant selector", False, str(e))

    # S12 requires zero folds in the retained gates of the refusing profiles.
    # The static-fold path must stay reachable at default.
    try:
        known_keys = set(dump_config(binary, None))
        work = ROOT / ".cache/scratch/hunt/selftest/folds"
        profiles = [*sorted(REFUSING_PROFILES), "default"]
        counts = {n: structured_gates(binary, derive_config(binary, n, known_keys), range(1, 4), work / n)
                  for n in profiles}
        strict = all(counts[n][0] > 0 and counts[n][1] == 0
                     for n in REFUSING_PROFILES)
        kept = counts["default"][1] > 0
        row("S12 refusing profiles keep their selectors live, and default keeps the fold path",
            strict and kept, f"present, folded: {counts}")
    except SweepError as e:
        row("S12 refusing profiles keep their selectors live, and default keeps the fold path", False, str(e))

    # Count emitted structures alongside the dataflow denominator. A roll
    # can succeed while the selected design has no legal promotion target.
    try:
        cfg = derive_all(binary, ["motif-max"])["motif-max"]
        seeds = range(1, 41)
        required = {
            "num_memories": 1,
            "num_fsms": 1,
            "num_mealy_fsms": 1,
            "num_priority_encoder_blocks": 1,
            "num_for_fold_blocks": 1,
            "num_case_mux_blocks": 1,
            "num_casez_mux_blocks": 1,
            "num_comb_muxes_encoded": 1,
        }
        present = set()
        with_dataflow = 0
        work = ROOT / ".cache/scratch/hunt/selftest/motif-max"
        for modules, _ in generated_seed_metrics(binary, cfg, seeds, work):
            with_dataflow += sum(module["num_gates"] for module in modules) > 5
            present.update(
                name for name, minimum in required.items()
                if any(module[name] >= minimum for module in modules)
            )
        missing = sorted(required.keys() - present)
        row("S13 motif-max emits its motifs and usually has more than five gates",
            with_dataflow > len(seeds) // 2 and not missing,
            f"designs with dataflow: {with_dataflow}/{len(seeds)}; missing structures: {missing}")
    except SweepError as e:
        row("S13 motif-max emits its motifs and usually has more than five gates", False, str(e))

    # A wrapper binds its children's clock ports before promotion. Exercise a
    # standalone scalar output to give promotion a valid target.
    try:
        cfg = dict(base, min_hierarchy_depth=0, max_hierarchy_depth=0,
                   min_width=1, max_width=1, flop_prob=1.0)
        work = ROOT / ".cache/scratch/hunt/selftest/scalar-clock"
        counts = {}
        for label, probability in (("enabled", 1.0), ("disabled", 0.0)):
            (modules, _), = generated_seed_metrics(
                binary, dict(cfg, multi_clock_prob=probability), range(42, 43), work / label
            )
            if len(modules) != 1:
                raise SweepError(f"{label} clock control generated {len(modules)} modules")
            metrics = modules[0]
            counts[label] = (metrics["num_clock_domains"], metrics["num_cdc_2_flop_synchronizers"])
        row("S13b standalone scalar clock promotion emits the second domain and synchronizer",
            counts == {"enabled": (2, 1), "disabled": (0, 0)},
            f"(explicit domains, two-flop chains): {counts}")
    except SweepError as e:
        row("S13b standalone scalar clock promotion emits the second domain and synchronizer",
            False, str(e))

    try:
        cfg = derive_all(binary, ["types-max"])["types-max"]
        seeds = range(1, 41)
        work = ROOT / ".cache/scratch/hunt/selftest/types-max"
        with_dataflow = with_overrides = with_arrays = with_structs = 0
        for modules, designs in generated_seed_metrics(binary, cfg, seeds, work):
            with_dataflow += sum(module["num_gates"] for module in modules) > 5
            with_overrides += any(design["num_width_parameterized_modules"] and design["num_param_override_instances"]
                                  for design in designs)
            with_arrays += any(module["num_array_packed_aggregate_groups"] for module in modules)
            with_structs += any(module["num_packed_aggregate_groups"] > module["num_array_packed_aggregate_groups"]
                                for module in modules)
        row("S14 types-max emits real width overrides, packed arrays, and packed structs",
            with_dataflow > len(seeds) // 2 and bool(with_overrides and with_arrays and with_structs),
            f"designs with dataflow: {with_dataflow}/{len(seeds)}; overrides: {with_overrides}; "
            f"arrays: {with_arrays}; structs: {with_structs}")
    except SweepError as e:
        row("S14 types-max emits real width overrides, packed arrays, and packed structs", False, str(e))

    try:
        configs = derive_all(binary, ["all-live", "sv2023-upopts"])
        mixed = configs["all-live"]
        overlay = configs["sv2023-upopts"]
        seeds = range(1, 4)
        work = ROOT / ".cache/scratch/hunt/selftest/nested"
        with_nested = sum(any(module["num_emitted_nested_generate_loops"] for module in modules)
                          for modules, _ in generated_seed_metrics(binary, mixed, seeds, work))
        row("S15 mixed profiles emit nested loops and keep the 2023 overlay separate",
            with_nested == len(seeds) and mixed["sv_version"] == "2012" and mixed["soft_union_slice_prob"] == 0.0
            and overlay["sv_version"] == "2023" and overlay["soft_union_slice_prob"] > 0.0,
            f"designs with nested loops: {with_nested}/{len(seeds)}; language targets: "
            f"{mixed['sv_version']}, {overlay['sv_version']}")
    except SweepError as e:
        row("S15 mixed profiles emit nested loops and keep the 2023 overlay separate", False, str(e))

    try:
        cfg = derive_all(binary, ["dedup-identity"])["dedup-identity"]
        passes = ("hierarchy_module_dedup", "hierarchy_semantic_module_dedup",
                  "hierarchy_sequential_module_dedup", "bisimulation_flop_merge")
        row("S16 dedup-identity satisfies the prerequisites for its enabled passes",
            cfg["identity_mode"] == "node-id" and cfg["factorization_level"] == "e-graph"
            and all(cfg[name] for name in passes),
            f"identity_mode={cfg['identity_mode']}; factorization_level={cfg['factorization_level']}")
    except SweepError as e:
        row("S16 dedup-identity satisfies the prerequisites for its enabled passes", False, str(e))

    try:
        cfg = derive_all(binary, ["duplication"])["duplication"]
        work = ROOT / ".cache/scratch/hunt/selftest/duplication"
        repeated_operands = repeated_mux_arms = 0
        for modules, _ in generated_seed_metrics(binary, cfg, range(1, 6), work):
            repeated_operands += sum(module["num_operator_gates_with_duplicate_operands"] for module in modules)
            repeated_mux_arms += sum(module["num_muxes_degenerate"] for module in modules)
        row("S17 duplication emits repeated arithmetic operands and mux arms",
            repeated_operands > 0 and repeated_mux_arms > 0,
            f"arithmetic gates: {repeated_operands}; muxes: {repeated_mux_arms}")
    except SweepError as e:
        row("S17 duplication emits repeated arithmetic operands and mux arms", False, str(e))

    complete_simulation = {"ran": True, "compared_tokens": 8}
    complete = {"seed": 1, "ok": True, "diff_sim": complete_simulation}
    mixed_verdicts = [
        complete,
        complete,
        {"seed": 2, "ok": False, "declined": "RAM limit"},
        {"seed": 3, "ok": True, "tools_not_run": [{"tool": "yosys"}]},
        {"seed": 4, "ok": True, "diff_sim": {"ran": False}},
        {"seed": 5, "ok": True, "diff_sim": {"ran": True, "compared_tokens": 0}},
    ]
    report = {
        "summary": {"n_failures": 0, "n_seeds": len(mixed_verdicts)},
        "verdicts": mixed_verdicts,
        "failures": [],
    }
    sensitivity = zero_finding_sensitivity(report, True)
    row("S18 sensitivity counts distinct seeds with all requested checks",
        sensitivity == {"eligible_seeds": 1, "detection_probability": 0.95, "minimum_finding_rate": 0.95})

    unavailable = zero_finding_sensitivity(
        {**report, "summary": {"n_failures": 0, "n_seeds": 1}, "verdicts": [mixed_verdicts[2]]}, True,
    )
    finding = zero_finding_sensitivity({**report, "failures": [{"seed": 1}]}, True)
    row("S19 an empty sample has no rate and a finding has no zero estimate",
        unavailable == {"eligible_seeds": 0, "detection_probability": 0.95, "minimum_finding_rate": None}
        and finding is None)

    many = zero_finding_sensitivity({
        "summary": {"n_failures": 0, "n_seeds": 220},
        "verdicts": [{"seed": seed, "ok": True} for seed in range(220)],
        "failures": [],
    }, False)
    row("S20 the detection threshold gives a five-percent chance of zero observed findings",
        many is not None and many["eligible_seeds"] == 220
        and math.isclose((1 - many["minimum_finding_rate"]) ** 220, 0.05, rel_tol=1e-12))

    clean = {"outcome": "clean", "skipped_tools": []}
    incomplete = {"outcome": "declined", "skipped_tools": []}
    reject = {"outcome": "downstream_finding", "skipped_tools": [],
              "failures": [{"failing_tool": "verilator", "detection": "reject"}]}
    cases = [
        ("first", 1, clean, clean),
        ("second", 1, reject, clean),
        ("first", 2, reject, incomplete),
        ("third", 2, incomplete, incomplete),
    ]
    comparison = compare_swarm(
        [{"profile": profile, "seed": seed} for profile, seed, _, _ in cases],
        [{"arm": arm, **result}
         for _, _, curated, subset in cases
         for arm, result in (("curated", curated), ("subset", subset))],
    )
    profiles = comparison["profiles"]
    row("S21 paired sensitivity holds profiles and arms separate",
        comparison["comparable_pairs"] == 2
        and profiles["first"]["comparable_seeds"] == 1
        and profiles["first"]["requested_seeds"] == 2
        and profiles["first"]["arms"]["curated"]["zero_finding_sensitivity"]["minimum_finding_rate"] == 0.95
        and comparison["arms"]["curated"]["outcomes"]["downstream_finding"] == 2
        and profiles["second"]["arms"]["curated"] == {"findings_in_comparable_pairs": 1}
        and profiles["second"]["arms"]["subset"]["zero_finding_sensitivity"]["eligible_seeds"] == 1
        and profiles["third"]["arms"]["subset"]["zero_finding_sensitivity"]["minimum_finding_rate"] is None)

    arm = {
        "status": "reported", "summary": {"n_seeds": 1, "n_clean": 1, "n_failures": 0, "n_declined": 0},
        "failures": [], "skipped_tools": [], "diff_sim_ran": True, "diff_sim_compared_tokens": 0,
    }
    row("S22 paired simulation completion requires a comparison of defined values",
        swarm_outcome(arm, True) == "incomplete_coverage"
        and swarm_outcome({**arm, "diff_sim_compared_tokens": 8}, True) == "clean"
        and swarm_outcome(arm, False) == "clean")

    width = max(len(r[0]) for r in rows)
    failed = 0
    for label, ok, detail in rows:
        if not ok:
            failed += 1
        print(f"{label:<{width}}  {'PASS' if ok else 'FAIL'}" + (f"  {detail}" if detail and not ok else ""))
    print(f"hunt_sweep self-test: {len(rows) - failed}/{len(rows)} PASS")
    return 1 if failed else 0


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--binary", default=str(DEFAULT_BIN),
                    help="path to the anvil binary (default: target/release/anvil)")
    ap.add_argument("--profiles", default="all",
                    help="comma-separated profile names, or 'all' (default)")
    ap.add_argument("--base-seed", type=int, default=1)
    ap.add_argument("--seeds", type=int, default=16)
    ap.add_argument("--tools", default=DEFAULT_TOOLS)
    ap.add_argument("--yosys-mode", default="without-abc",
                    choices=["without-abc", "with-abc", "both"])
    ap.add_argument("--divergence", action="store_true", default=True,
                    help="classify acceptance divergence (default on; it is free — "
                         "pure classification of invocations validate already ran)")
    ap.add_argument("--no-divergence", dest="divergence", action="store_false")
    ap.add_argument("--diff-sim", action="store_true",
                    help="also run cross-simulator agreement on clean artifacts")
    ap.add_argument("--minimize", action="store_true",
                    help="auto-minimize each finding (off by default: a census "
                         "first bounds the cost, then minimize only what fired)")
    ap.add_argument("--budget", type=int, default=200)
    ap.add_argument("--timeout", type=int, default=0,
                    help="wall-clock ceiling per profile or swarm arm in seconds (0 uses the mode default)")
    ap.add_argument("--out", default="",
                    help="reproducer-bundle root (a repo-relative path)")
    ap.add_argument("--config-dir", default=".cache/scratch/hunt/cfg",
                    help="where derived per-profile configs are written")
    ap.add_argument("--firing-seeds", type=int, default=0,
                    help="run a generation-only firing census over N seeds first")
    ap.add_argument("--derive-only", action="store_true",
                    help="derive configs (and the census) but run no hunt")
    ap.add_argument("--swarm", action="store_true",
                    help="pair each profile and seed with a deterministic subset of optional features")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    binary = pathlib.Path(args.binary)
    if not binary.exists():
        print(f"hunt_sweep: no anvil binary at {binary} — `cargo build --release` first",
              file=sys.stderr)
        return 2

    if args.self_test:
        return self_test(binary)

    args.profiles = (
        list(PROFILES) if args.profiles == "all"
        else [p.strip() for p in args.profiles.split(",") if p.strip()]
    )
    unknown = [p for p in args.profiles if p not in PROFILES]
    if unknown:
        print(f"hunt_sweep: unknown profile(s): {', '.join(unknown)}", file=sys.stderr)
        return 2
    if args.seeds < 1:
        print("hunt_sweep: --seeds must be >= 1", file=sys.stderr)
        return 2
    if args.swarm and (args.firing_seeds or args.timeout < 0
                       or not 0 <= args.base_seed <= args.base_seed + args.seeds - 1 < 2**64):
        ap.error("--swarm requires a nonnegative timeout, a u64 seed range, and no --firing-seeds")

    try:
        result = campaign(binary, args)
    except SweepError as e:
        print(f"hunt_sweep: {e}", file=sys.stderr)
        return 2

    print(json.dumps(result, indent=2) if args.json else render(result))
    # The exit code is INSTRUMENT health, never the repository's verdict: a
    # campaign that finds ten downstream rejections is a successful campaign.
    # A tripped floor (exit 2) means the numbers mean nothing.
    return 2 if args.swarm and any(run["status"] == "instrument_error" for run in result["runs"]) else 0


if __name__ == "__main__":
    sys.exit(main())
