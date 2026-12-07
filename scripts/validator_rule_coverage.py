#!/usr/bin/env python3
"""Inventory the IR validator's rejection sites for isolated test coverage checks."""

import argparse
import json
import os
import re
import subprocess
from collections import Counter, defaultdict
from pathlib import Path
from tempfile import mkdtemp

from seed_window_partition import mask_non_code

ROOT = Path(__file__).resolve().parents[1]
VALIDATOR = ROOT / "src/ir/validate.rs"
SCRATCH = ROOT / ".cache" / "scratch"
SELECTED = "ANVIL_VALIDATOR_TEST_GUARD"
REGISTER_TEST = "ir::validate::validator_coverage_control::register"
COVERED_SITE = "validate/FlopIdMismatch/1"
COVERED_TEST = "ir::validate::tests::rejects_flop_id_mismatch"
CASEZ_SITE = "check_gate_shape/GateArity/2"
CASEZ_TEST = "ir::validate::tests::accepts_casez_mux_with_constant_patterns"
EVENT = re.compile(r"(?m)^ANVIL-VALIDATOR\|(reached|skipped)\|([^|\n]+)\|([^\n]+)$")
TEST_MODULE = re.compile(r"(?m)^#\[cfg\(test\)\]\nmod tests\s*\{")
FUNCTION = re.compile(r"(?m)^[ \t]*(?:pub )?fn\s+(\w+)\s*\(")
REJECTION = re.compile(r"(?P<early>\breturn\s+)?\b(?P<call>Err|ok_or|ok_or_else)\s*\(")
ERROR_NAME = re.compile(r"\s*(?:\|\|\s*)?(?:(?:ValidateError|DesignValidateError)::)?(\w+)")


def block_ranges(source: str) -> dict[int, int]:
    opened = []
    ranges = {}
    for token in re.finditer(r"[{}]", source):
        if token[0] == "{":
            opened.append(token.start())
        else:
            if not opened:
                raise ValueError("unexpected closing brace in validator functions")
            ranges[opened.pop()] = token.start()
    if opened:
        raise ValueError("unclosed brace in validator functions")
    return ranges


def rejection_end(source: str, opening: int) -> int:
    depth = 1
    for offset, char in enumerate(source[opening:], opening):
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
            if depth == 0:
                return offset + 1
    raise ValueError("unclosed rejection construction")


def inventory(source: str) -> list[dict]:
    code = mask_non_code(source)
    test_modules = list(TEST_MODULE.finditer(code))
    if len(test_modules) != 1:
        raise ValueError("expected one validator test module")
    code = code[:test_modules[0].start()]
    blocks = block_ranges(code)
    functions = {}
    for declaration in FUNCTION.finditer(code):
        body = code.find("{", declaration.end())
        if body not in blocks:
            raise ValueError(f"{declaration[1]} has no validator body")
        functions[body] = declaration[1]
    if not {"validate", "validate_design"}.issubset(functions.values()):
        raise ValueError("expected both public validator entry points")

    sites = []
    counts = Counter()
    for rejection in REJECTION.finditer(code):
        start = rejection.start()
        end = rejection_end(code, rejection.end())
        scopes = [left for left, right in blocks.items() if left < start < right]
        enclosing = [left for left in scopes if left in functions]
        if not enclosing:
            raise ValueError("rejection outside a validator function")
        function = functions[max(enclosing)]
        error = ERROR_NAME.match(code, rejection.end())
        if error is None:
            raise ValueError(f"{function}: expected a named error construction")
        label = error[1]
        counts[function, label] += 1
        body = max(scopes)
        following = code[end:blocks[body]].strip()
        if rejection["call"] != "Err":
            disposition = "required-result"
        elif not rejection["early"]:
            disposition = "tail-expression"
        elif re.search(r"\belse\s*$", code[:body]):
            disposition = "else-branch"
        elif code[body + 1:start].strip() or following not in (";", ""):
            disposition = "compound-block"
        elif not following:
            disposition = "tail-return"
        else:
            disposition = "guard-return"
        sites.append({
            "id": f"{function}/{label}/{counts[function, label]}",
            "function": function,
            "error": label,
            "line": code.count("\n", 0, start) + 1,
            "disposition": disposition,
            "start": start,
            "end": end,
        })
    if not sites:
        raise ValueError("found no validator rejection sites")
    return sites


def test_source(source: str, guards: list[dict]) -> str:
    """Prepare a scratch-only copy with its production branches intact."""
    for site in reversed(guards):
        begin, end = site["start"], site["end"]
        original = source[begin:end]
        if not original.startswith("return") or site["disposition"] != "guard-return":
            raise ValueError(f"{site['id']}: cannot instrument this return")
        key = json.dumps(site["id"])
        replacement = (
            f"{{ #[cfg(not(test))] {{ {original}; }} "
            f"#[cfg(test)] {{ if !validator_coverage_control::skip({key}) {{ {original}; }} }} }}"
        )
        source = source[:begin] + replacement + source[end:]
    ids = ", ".join(json.dumps(site["id"]) for site in guards)
    if not guards:
        raise ValueError("no test guards registered")
    return source + f'''

#[cfg(test)]
mod validator_coverage_control {{
    const GUARDS: &[&str] = &[{ids}];
    static SELECTED: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();

    fn selected() -> Option<&'static str> {{
        SELECTED.get_or_init(|| std::env::var("{SELECTED}").ok()).as_deref()
    }}

    pub(super) fn skip(guard: &str) -> bool {{
        let skip = selected() == Some(guard);
        let thread = std::thread::current();
        let test = thread.name().unwrap_or("<unnamed>");
        let event = if skip {{ "skipped" }} else {{ "reached" }};
        eprintln!("\nANVIL-VALIDATOR|{{event}}|{{guard}}|{{test}}");
        skip
    }}

    #[test]
    fn register() {{
        if let Some(guard) = selected() {{
            assert!(GUARDS.contains(&guard), "unregistered validator guard {{guard}}");
        }}
        eprintln!("\nANVIL-VALIDATOR|registered|{{}}|{{}}",
            GUARDS.len(), selected().unwrap_or("-"));
    }}
}}
'''


def build_controls(run: Path, env: dict) -> tuple[Path, set[str]]:
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    print(f"Validator control records for {revision}: {run.relative_to(ROOT)}", flush=True)
    archive = run / "source.tar"
    subprocess.run(["git", "archive", revision, "-o", str(archive)], cwd=ROOT, check=True)
    subprocess.run(["tar", "-xf", str(archive)], cwd=run, check=True)
    archive.unlink()
    file = run / VALIDATOR.relative_to(ROOT)
    source = file.read_text(encoding="utf-8")
    guards = [site for site in inventory(source) if site["disposition"] == "guard-return"]
    keys = {site["id"] for site in guards}
    if len(keys) != len(guards) or not {COVERED_SITE, CASEZ_SITE} <= keys:
        raise ValueError("expected unique guards including both calibration sites")
    file.write_text(test_source(source, guards), encoding="utf-8")

    compiler_log = run / "build.jsonl"
    with compiler_log.open("w") as log:
        subprocess.run(
            ["cargo", "test", "--lib", "--locked", "--release", "--no-run",
             "--message-format=json"],
            cwd=run, env=env, stdout=log, check=True, timeout=600,
        )
    with compiler_log.open() as log:
        binaries = [
            Path(artifact["executable"])
            for artifact in map(json.loads, log)
            if artifact.get("executable") and artifact["profile"]["test"]
        ]
    if len(binaries) != 1:
        raise ValueError("expected exactly one compiled library test executable")
    return binaries[0], keys


def run_tests(run: Path, binary: Path, env: dict, log_name: str,
              selected: str | None = None, tests: tuple[str, ...] = ()) -> subprocess.CompletedProcess:
    settings = env if selected is None else {**env, SELECTED: selected}
    command = [str(binary), "--nocapture", "--format", "terse"]
    if tests:
        command.extend(["--exact", *tests])
    result = subprocess.run(
        command, cwd=run, env=settings, text=True, stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT, timeout=45 if tests else 180,
    )
    (run / f"{log_name}.txt").write_text(result.stdout, encoding="utf-8")
    return result


def assert_registered(result: subprocess.CompletedProcess, count: int, selected: str) -> None:
    registered = re.findall(r"(?m)^ANVIL-VALIDATOR\|registered\|(\d+)\|([^\n]+)$", result.stdout)
    if registered != [(str(count), selected)]:
        raise ValueError(f"{selected}: expected one registration record for {count} guards")


def control_environment(run: Path) -> dict:
    temp = run / ".cache" / "scratch" / "process-tmp"
    temp.mkdir(parents=True, exist_ok=True)
    env = {
        **os.environ,
        "TMPDIR": str(temp),
        "CARGO_HOME": str(SCRATCH / "cargo-home"),
        "CARGO_TARGET_DIR": str(run / "target"),
        "CARGO_BUILD_JOBS": "1",
        "CARGO_NET_OFFLINE": "true",
        "RUST_TEST_THREADS": "1",
        "RAYON_NUM_THREADS": "1",
    }
    env.pop(SELECTED, None)
    env.pop("ANVIL_SANDBOX_ROOT", None)
    return env


def check_controls(run: Path, binary: Path, env: dict, guards: set[str]) -> None:
    baseline = run_tests(run, binary, env, "baseline")
    baseline.check_returncode()
    assert_registered(baseline, len(guards), "-")
    seen = defaultdict(set)
    for event, guard, test in EVENT.findall(baseline.stdout):
        if event != "reached" or guard not in guards:
            raise ValueError("unexpected baseline guard event")
        seen[guard].add(test)
    if COVERED_TEST not in seen[COVERED_SITE]:
        raise ValueError("the baseline did not reach the covered calibration guard")
    print(f"Baseline reached {len(seen)} of {len(guards)} registered guards.", flush=True)

    unknown = run_tests(run, binary, env, "unknown", "unknown-guard", (REGISTER_TEST,))
    if unknown.returncode == 0 or "unregistered validator guard unknown-guard" not in unknown.stdout:
        raise ValueError("the runner accepted an unregistered guard")
    covered = run_tests(run, binary, env, "covered", COVERED_SITE, (REGISTER_TEST, COVERED_TEST))
    assert_registered(covered, len(guards), COVERED_SITE)
    if (covered.returncode == 0 or f"{COVERED_TEST} --- FAILED" not in covered.stdout
            or ("skipped", COVERED_SITE, COVERED_TEST) not in EVENT.findall(covered.stdout)):
        raise ValueError("the covered control did not fail its exact witness test")
    print(f"Detected control: {COVERED_SITE}", flush=True)

    positive = run_tests(run, binary, env, "casez-positive", CASEZ_SITE, (REGISTER_TEST, CASEZ_TEST))
    positive.check_returncode()
    assert_registered(positive, len(guards), CASEZ_SITE)
    if ("2 passed; 0 failed" not in positive.stdout
            or any(event == "skipped" for event, _, _ in EVENT.findall(positive.stdout))):
        raise ValueError("the positive casez fixture did not pass independently of its guard")
    print(f"Undetected by the positive fixture: {CASEZ_SITE}", flush=True)

    casez = run_tests(run, binary, env, "casez", CASEZ_SITE)
    assert_registered(casez, len(guards), CASEZ_SITE)
    casez_witnesses = sorted({test for event, guard, test in EVENT.findall(casez.stdout)
                              if event == "skipped" and guard == CASEZ_SITE})
    if casez.returncode and (not casez_witnesses or "test result: FAILED." not in casez.stdout):
        raise ValueError("the casez run failed without a test verdict and selected guard event")
    casez_result = "failed" if casez.returncode else "passed"
    print(f"Casez control through the library suite: {casez_result}", flush=True)

    report = {
        "binary": str(binary.relative_to(run)),
        "guards": sorted(guards),
        "reached_by": {guard: sorted(tests) for guard, tests in sorted(seen.items())},
        "casez_control": {"result": casez_result, "witnesses": casez_witnesses},
    }
    (run / "controls.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")


def calibrate() -> None:
    SCRATCH.mkdir(parents=True, exist_ok=True)
    run = Path(mkdtemp(prefix="validator-rule-coverage.", dir=SCRATCH))
    env = control_environment(run)
    binary, guards = build_controls(run, env)
    check_controls(run, binary, env, guards)


def self_test() -> None:
    source = """
pub fn validate() {
    let text = "if x { return Err(NotCode); }";
    if invalid {
        return Err(ValidateError::Shape { size: measure(x) });
    }
    let Some(value) = other() else {
        return Err(ValidateError::Missing);
    };
    let other = option.ok_or_else(|| ValidateError::MissingValue)?;
    if empty {
        report(value);
        return Err(ValidateError::Shape);
    }
}
pub fn validate_design() {
    if cyclic {
        return Err(DesignValidateError::CyclicHierarchy)
    }
    Err(DesignValidateError::MissingTop)
}
#[cfg(test)]
mod tests {
    fn reject() { assert_eq!(output(), Err(NotProduction)); }
}
"""
    sites = inventory(source)
    assert [s["id"] for s in sites] == [
        "validate/Shape/1", "validate/Missing/1", "validate/MissingValue/1", "validate/Shape/2",
        "validate_design/CyclicHierarchy/1", "validate_design/MissingTop/1",
    ]
    assert [s["disposition"] for s in sites] == [
        "guard-return", "else-branch", "required-result", "compound-block",
        "tail-return", "tail-expression",
    ]
    assert source[sites[0]["start"]:sites[0]["end"]] == (
        "return Err(ValidateError::Shape { size: measure(x) })"
    )
    instrumented = test_source(source, [sites[0]])
    assert instrumented.count('validator_coverage_control::skip("validate/Shape/1")') == 1
    assert instrumented.count("return Err(ValidateError::Shape { size: measure(x) })") == 2
    assert "return Err(ValidateError::Missing);" in instrumented
    try:
        inventory(re.sub(r"\b(?:Err|ok_or_else)\(", "Other(", source))
    except ValueError as exc:
        assert str(exc) == "found no validator rejection sites"
    else:
        raise AssertionError("an empty inventory passed")
    print("Validator inventory controls passed.")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--json", action="store_true", help="print the per-site inventory")
    mode.add_argument("--self-test", action="store_true", help="check the source parser")
    mode.add_argument("--controls", action="store_true", help="calibrate the isolated library test runner")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return
    if args.controls:
        calibrate()
        return
    sites = inventory(VALIDATOR.read_text(encoding="utf-8"))
    if args.json:
        print(json.dumps(sites, indent=2))
        return
    for site in sites:
        print(f'{site["line"]:>4}  {site["disposition"]:<16}  {site["id"]}')
    print(f'{len(sites)} rejection sites')
    for disposition, count in sorted(Counter(s["disposition"] for s in sites).items()):
        print(f"  {count:>3}  {disposition}")


if __name__ == "__main__":
    main()
