#!/usr/bin/env python3
"""Which `Warning:` lines does Yosys actually say about ANVIL's RTL, and in what proportion?

`SIGNOFF-AUTOMATION-EXPANSION.4b`. `downstream::first_tool_warning` fails a Yosys run on ANY line
starting `Warning:`, because the signoff bar is boringly clean output. The hunt campaign found one
such line that is an optimization hint rather than a report about the design, Yosys's own misspelled
`candiate for shiftadd optimization`. A narrowing chosen from one observed message would be a rule
fitted to a sample of one, so this measures the message space first.

THE CORPUS IS THE KNOB SPACE, NOT THE SEED AXIS. It reuses `hunt_sweep.py`'s profiles, derived through
`anvil --dump-config`, because a seed sweep at default knobs re-measures the corner every gate already
covers. Each artifact runs the two plans `downstream.rs` runs, read out of the source so this cannot
measure a different script from the one the harness uses.

A MESSAGE IS NORMALIZED, NOT MATCHED AGAINST A LIST. Identifiers and numbers become placeholders, so a
message never seen before gets its own class and cannot be swallowed by a pattern. The report gives each
class's count, the artifacts and profiles carrying it, and one verbatim example. It classifies nothing:
which of them report a defect is the ruling's job.

A RUN THAT DID NOT FINISH IS COUNTED, NOT ASSUMED AWAY. Warnings say nothing about a stage that never ran,
and a plan whose every run fails is a broken instrument and not a clean result, so that is a floor. This
tool once read `abc -script \\` out of the source, a truncated plan, and reported zero warnings for 220 runs
that had all stopped at ABC (`SIGNOFF-AUTOMATION-EXPANSION.4j`).

NOT A GATE: it builds and shells out. Exit `0` measured, `2` a floor: no artifact reached Yosys, the plan
could not be read out of the source, or every run of a plan failed. Paths are repository-relative, and
Yosys's temporary files go under `.cache/scratch/` through `TMPDIR`, which is cleared after the run.
"""

from __future__ import annotations

import argparse
import collections
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

import hunt_sweep  # noqa: E402

SCRATCH = ROOT / ".cache" / "scratch" / "yosys-warning-census"
DOWNSTREAM = ROOT / "src" / "downstream" / "mod.rs"
BINARY = ROOT / "target" / "release" / "anvil"
DEADLINE_SECONDS = 300
# The script is a Rust string literal, so it ends at the first UNESCAPED quote. `abc -script \"...\"` has
# escaped ones inside it.
PLAN_LINE = re.compile(r'"read_verilog -sv \\"\{escaped\}\\"; (synth -noabc; (?:[^"\\]|\\.)*)"')


class Floor(Exception):
    """A condition under which the run's numbers would mean nothing."""


def plans_from_source(text: str) -> dict[str, str]:
    """The two production Yosys scripts, keyed by synthesis mode."""
    scripts = {match.group(1).replace('\\"', '"') for match in PLAN_LINE.finditer(text)}
    without = [s for s in scripts if " abc" not in s]
    with_abc = [s for s in scripts if " abc" in s]
    if len(without) != 1 or len(with_abc) != 1:
        raise Floor(f"expected one script per mode in {DOWNSTREAM.name}, read {sorted(scripts)}")
    for script in scripts:
        # Both real plans end by reporting. One that stops short was read wrongly.
        if script.count('"') % 2 or not re.search(r"\b(stat|check)$", script):
            raise Floor(f"a plan read out of {DOWNSTREAM.name} looks truncated: {script!r}")
    return {"without-abc": without[0], "with-abc": with_abc[0]}


def normalize(line: str) -> str:
    """A warning with its design-specific parts removed, so equal messages group together."""
    text = line.strip()
    text = re.sub(r"\S+\.sv:\d+(?:\.\d+-\d+\.\d+)?", "<loc>", text)
    text = re.sub(r"\$[\w$.:\\/-]+", "<cell>", text)
    text = re.sub(r"\\[\w$.\[\]:]+", "<net>", text)
    text = re.sub(r"`[^`']*'", "<name>", text)
    text = re.sub(r"\b\d+'[bdh][0-9a-fA-FxXzZ_]+", "<const>", text)
    text = re.sub(r"\b\d+\b", "<n>", text)
    return text


def warnings_in(output: str) -> list[str]:
    """Read both Yosys warning formats before classifying the messages."""
    lines = (line.strip() for line in output.splitlines())
    return [line for line in lines if line.startswith("Warning:") or ": Warning:" in line]


def tally(records: list[tuple[str, str, str, str]]) -> dict[str, dict]:
    """Group `(profile, artifact, plan, warning)` rows by normalized message."""
    classes: dict[str, dict] = {}
    for profile, artifact, plan, line in records:
        entry = classes.setdefault(normalize(line), {
            "count": 0, "artifacts": set(), "profiles": set(), "plans": set(), "example": line})
        entry["count"] += 1
        entry["artifacts"].add(artifact)
        entry["profiles"].add(profile)
        entry["plans"].add(plan)
    return classes


def assess_runs(by_plan: dict[str, dict[str, int]]) -> None:
    """A plan whose every run failed measured nothing about anything after the failure."""
    for plan, counts in by_plan.items():
        if counts["runs"] and counts["failed"] == counts["runs"]:
            raise Floor(f"every one of {counts['runs']} `{plan}` runs exited non-zero, so its warning "
                        "count means nothing: the plan is broken")


def profile_coverage(
    completed: dict[tuple[str, str], set[int]], warnings: list[tuple[str, str, str, str]],
) -> dict:
    warned = {(profile, plan) for profile, _, plan, _ in warnings}
    profiles = collections.defaultdict(dict)
    for (profile, plan), seeds in completed.items():
        counts = {"completed_seeds": len(seeds)}
        if (profile, plan) not in warned:
            counts["zero_warning_sensitivity"] = hunt_sweep.detection_sensitivity(len(seeds))
        profiles[profile][plan] = counts
    return dict(profiles)


def run_yosys(script: str, design: pathlib.Path) -> tuple[str, int]:
    env = {**os.environ, "TMPDIR": str(SCRATCH / "tmp")}
    try:
        proc = subprocess.run(["yosys", "-p", f'read_verilog -sv "{design}"; {script}'], cwd=ROOT,
                              capture_output=True, text=True, timeout=DEADLINE_SECONDS, env=env)
    except subprocess.TimeoutExpired as exc:
        raise Floor(f"yosys passed the {DEADLINE_SECONDS} s deadline on {design.name}") from exc
    return proc.stdout + "\n" + proc.stderr, proc.returncode


def build() -> None:
    proc = subprocess.run(["cargo", "build", "--release", "--bin", "anvil", "--quiet"], cwd=ROOT,
                          capture_output=True, text=True, timeout=1800)
    if proc.returncode:
        raise Floor(f"the build failed: {proc.stderr[-400:]}")


def census(profiles: list[str], seeds: int) -> tuple[dict, dict]:
    if shutil.which("yosys") is None:
        raise Floor("yosys is not installed")
    plans = plans_from_source(DOWNSTREAM.read_text(encoding="utf-8"))
    build()
    (SCRATCH / "tmp").mkdir(parents=True, exist_ok=True)
    configs = hunt_sweep.derive_all(BINARY, profiles)
    records: list[tuple[str, str, str, str]] = []
    artifacts = runs = 0
    by_plan = {mode: {"runs": 0, "failed": 0} for mode in plans}
    completed = {(profile, mode): set() for profile in configs for mode in plans}
    failures: list[str] = []
    for profile in profiles:
        config_path = SCRATCH / f"{profile}.json"
        config_path.write_text(json.dumps(configs[profile]), encoding="utf-8")
        for seed in range(seeds):
            out_dir = SCRATCH / profile / str(seed)
            shutil.rmtree(out_dir, ignore_errors=True)
            out_dir.mkdir(parents=True)
            generated = subprocess.run(
                [str(BINARY), "--seed", str(seed), "--config", str(config_path), "--out", str(out_dir)],
                cwd=ROOT, capture_output=True, text=True, timeout=DEADLINE_SECONDS)
            if generated.returncode:
                raise Floor(f"{profile} seed {seed} exited {generated.returncode}: "
                            f"{generated.stderr[-300:]}")
            designs = sorted(out_dir.glob("*.sv"))
            if not designs:
                raise Floor(f"{profile} seed {seed} wrote no .sv file")
            artifacts += 1
            # A multi-module artifact is read as one design, as the design plan does.
            joined = out_dir / "joined.sv"
            joined.write_text("\n".join(d.read_text(encoding="utf-8") for d in designs),
                              encoding="utf-8")
            label = f"{profile}/{seed}"
            for mode, script in plans.items():
                runs += 1
                by_plan[mode]["runs"] += 1
                output, status = run_yosys(script, joined)
                if status:
                    by_plan[mode]["failed"] += 1
                    failures.append(f"{label} {mode} exit {status}")
                else:
                    completed[profile, mode].add(seed)
                for line in warnings_in(output):
                    records.append((profile, label, mode, line))
            shutil.rmtree(out_dir, ignore_errors=True)
    shutil.rmtree(SCRATCH / "tmp", ignore_errors=True)
    if artifacts == 0 or runs == 0:
        raise Floor("no artifact reached Yosys")
    assess_runs(by_plan)
    return tally(records), {"profiles": len(profiles), "seeds_per_profile": seeds,
                            "artifacts": artifacts, "yosys_runs": runs, "warning_lines": len(records),
                            "by_plan": by_plan, "failed_runs": failures,
                            "by_profile": profile_coverage(completed, records)}


def report(classes: dict, denominators: dict) -> None:
    print("yosys-warning-census:", ", ".join(f"{k}={v}" for k, v in denominators.items()
                                             if k not in ("failed_runs", "by_profile")))
    for failure in denominators["failed_runs"]:
        print(f"  did not finish: {failure}")
    for profile, plans in denominators.get("by_profile", {}).items():
        for plan, row in plans.items():
            description = (f"  {profile} {plan} completed {row['completed_seeds']}/"
                           f"{denominators['seeds_per_profile']} seeds.")
            if sensitivity := row.get("zero_warning_sensitivity"):
                rate = sensitivity["minimum_finding_rate"]
                if rate is None:
                    description += " Warning sensitivity is unavailable."
                else:
                    description += (f" A warning rate of {rate:.2%} per seed gives a modeled "
                                    f"{sensitivity['detection_probability']:.0%} chance of a warning.")
            print(description)
    print(f"  {len(classes)} distinct message class(es), most frequent first\n")
    for message, entry in sorted(classes.items(), key=lambda kv: (-kv[1]["count"], kv[0])):
        print(f"  {entry['count']:>6} lines  {len(entry['artifacts']):>4} artifacts  "
              f"{len(entry['profiles']):>2} profiles  {'+'.join(sorted(entry['plans']))}")
        print(f"         class:   {message[:150]}")
        print(f"         example: {entry['example'][:150]}")


def claim_counts(report: dict) -> tuple[int, int, int]:
    """Derive attempted, completed and warning counts from a saved JSON report."""
    totals = report["denominators"]
    plans = totals["by_plan"]
    failure_rows = totals["failed_runs"]
    if not plans:
        raise Floor("the report has no synthesis plans")
    if not isinstance(failure_rows, list) or not all(isinstance(row, str) for row in failure_rows):
        raise Floor("the report has malformed failed-run rows")
    runs = [plan["runs"] for plan in plans.values()]
    failed = [plan["failed"] for plan in plans.values()]
    warnings = [entry["count"] for entry in report["classes"].values()]
    reported = (totals["yosys_runs"], totals["warning_lines"])
    if any(type(n) is not int or n < 0 for n in [*runs, *failed, *warnings, *reported]):
        raise Floor("the report counts must be nonnegative integers")
    if any(errors > attempted for attempted, errors in zip(runs, failed, strict=True)):
        raise Floor("the report has more failures than attempts on a plan")
    attempts, incomplete, warning_lines = sum(runs), sum(failed), sum(warnings)
    if not attempts or reported != (attempts, warning_lines) or len(failure_rows) != incomplete:
        raise Floor("the report totals disagree with the plan or warning rows")
    return attempts, attempts - incomplete, warning_lines


def check_claim(path: str, expected: tuple[int, int, int]) -> int:
    """Compare proposed counts to the named report, with a digest for exact identification."""
    path = (ROOT / path).resolve()
    if not path.is_relative_to(ROOT):
        raise Floor("the saved report must be within the repository")
    contents = path.read_bytes()
    actual = claim_counts(json.loads(contents))
    print(f"Warning census report {path.relative_to(ROOT)} (SHA-256 {hashlib.sha256(contents).hexdigest()})")
    print(f"Observed {actual[0]} attempts, {actual[1]} completed runs, {actual[2]} warning lines.")
    if expected != actual:
        print(f"Claim differs: expected {expected[0]} attempts, {expected[1]} completed runs, "
              f"{expected[2]} warning lines.", file=sys.stderr)
        return 1
    return 0


def self_test() -> int:
    """Rung R1: constructed lines, with no build and no tool."""
    failures = 0

    def check(label: str, ok: bool) -> None:
        nonlocal failures
        print(f"{'PASS' if ok else 'FAIL'}  {label}")
        failures += 0 if ok else 1

    source = DOWNSTREAM.read_text(encoding="utf-8")
    plans = plans_from_source(source)
    check("S1 both plans read out of the live source", set(plans) == {"without-abc", "with-abc"})
    check("S2 the abc plan names abc and the other does not",
          " abc" in plans["with-abc"] and " abc" not in plans["without-abc"])
    try:
        plans_from_source("no plans here")
        check("S3 a source with no plan is a floor", False)
    except Floor:
        check("S3 a source with no plan is a floor", True)

    one = "Warning: Replacing memory \\mem_1 with list of registers. See x.sv:12"
    two = "Warning: Replacing memory \\mem_2 with list of registers. See y.sv:99"
    check("S4 identifiers and locations normalize to one class", normalize(one) == normalize(two))
    check("S5 different messages stay different classes",
          normalize(one) != normalize("Warning: Resizing cell port \\a.b from 3 bits to 4 bits."))
    check("S6 numbers normalize", normalize("Warning: 3 bits") == normalize("Warning: 40 bits"))

    output = "noise\nWarning: a\n x.sv:3: Warning: b\nwarning without the colon form\nERROR: c\n"
    check("S7 only the two forms the harness treats as warnings are read",
          warnings_in(output) == ["Warning: a", "x.sv:3: Warning: b"])

    rows = [("p1", "p1/0", "with-abc", one), ("p2", "p2/0", "with-abc", two),
            ("p1", "p1/0", "without-abc", one)]
    classes = tally(rows)
    entry = classes[normalize(one)]
    check("S8 a tally keeps counts, artifacts, profiles and plans apart",
          entry["count"] == 3 and len(entry["artifacts"]) == 2 and len(entry["profiles"]) == 2
          and len(entry["plans"]) == 2)
    check("S9 a class never seen before gets its own row",
          len(tally(rows + [("p1", "p1/0", "with-abc", "Warning: something new")])) == 2)

    check("S10 the corpus is hunt_sweep's profile set and it is not empty",
          len(hunt_sweep.PROFILES) > 1)

    check("S11 the abc plan keeps its quoted script and everything after it",
          '"+strash;dretime;map"' in plans["with-abc"] and plans["with-abc"].endswith("check"))
    truncated = 'x "read_verilog -sv \\"{escaped}\\"; synth -noabc; abc -script \\" y'
    try:
        plans_from_source(truncated + '\n"read_verilog -sv \\"{escaped}\\"; synth -noabc; stat"')
        check("S12 a plan that stops short is a floor", False)
    except Floor:
        check("S12 a plan that stops short is a floor", True)
    try:
        assess_runs({"with-abc": {"runs": 3, "failed": 3}})
        check("S13 a plan whose every run failed is a floor", False)
    except Floor:
        check("S13 a plan whose every run failed is a floor", True)
    try:
        assess_runs({"with-abc": {"runs": 3, "failed": 1}, "without-abc": {"runs": 0, "failed": 0}})
        check("S14 one failed run is reported and is not a floor", True)
    except Floor:
        check("S14 one failed run is reported and is not a floor", False)

    coverage = profile_coverage({
        ("p1", "with-abc"): {0},
        ("p1", "without-abc"): {0, 1},
        ("p2", "with-abc"): set(),
    }, [("p1", "p1/2", "without-abc", one)])
    check("S15 sensitivity uses completed seeds for each profile and plan",
          coverage["p1"]["with-abc"]["zero_warning_sensitivity"]["minimum_finding_rate"] == 0.95
          and coverage["p2"]["with-abc"]["zero_warning_sensitivity"]["minimum_finding_rate"] is None)
    check("S16 a warning from an incomplete run remains an observed warning",
          coverage["p1"]["without-abc"] == {"completed_seeds": 2})

    print(f"yosys-warning-census self-test: {16 - failures} of 16 rows passed")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("--seeds", type=int, default=20, help="artifacts per profile")
    parser.add_argument("--profiles", help="comma-separated subset of hunt_sweep's profiles")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--check-claim", nargs=4, metavar=("REPORT", "ATTEMPTED", "COMPLETED", "WARNINGS"),
                        help="compare stated counts with a saved JSON report without running a census")
    args = parser.parse_args()
    if args.check_claim:
        path, attempted, completed, warnings = args.check_claim
        try:
            expected = (int(attempted), int(completed), int(warnings))
            if min(expected) < 0 or expected[1] > expected[0]:
                raise Floor("the claim needs nonnegative counts and at most one completion per attempt")
            return check_claim(path, expected)
        except (Floor, OSError, ValueError, TypeError, KeyError, AttributeError) as exc:
            print(f"yosys-warning-census: FLOOR: {exc}", file=sys.stderr)
            return 2
    if args.self_test:
        return self_test()
    profiles = args.profiles.split(",") if args.profiles else list(hunt_sweep.PROFILES)
    unknown = [p for p in profiles if p not in hunt_sweep.PROFILES]
    if unknown:
        print(f"yosys-warning-census: FLOOR: unknown profile(s) {unknown}", file=sys.stderr)
        return 2
    try:
        classes, denominators = census(profiles, args.seeds)
    except Floor as exc:
        print(f"yosys-warning-census: FLOOR: {exc}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps({"denominators": denominators, "classes": {
            k: {**v, "artifacts": len(v["artifacts"]), "profiles": sorted(v["profiles"]),
                "plans": sorted(v["plans"])} for k, v in classes.items()}}, indent=2))
    else:
        report(classes, denominators)
    return 0


if __name__ == "__main__":
    sys.exit(main())
