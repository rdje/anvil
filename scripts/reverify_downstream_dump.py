#!/usr/bin/env python3
"""Run a dump hook and lint what it wrote — the leg two fact cards described and neither could run.

WHY THIS EXISTS. `docs/knowledge/bisimulation-flop-merge.md` and
`docs/knowledge/sequential-module-dedup.md` each claim their dumped SystemVerilog is clean
under Verilator, Yosys in **both** modes and Icarus. Neither field could ever be pasted
(`REVERIFY-EXECUTABILITY.4c2`): the prose sat in the region the shell executes, and the lint
was written as an *instruction* rather than a command — necessarily, because the dump
directory carries the writing process's PID, so no author could hardcode the path. The hook
prints it; this captures the printed line and lints it.

ONE PRODUCER FOR BOTH, because they are the same shape — set an env var, run one `cargo
test`, read the path the test prints, lint it. Two hand-written copies would be the shadow
[`0033`](../docs/decisions/0033-shadow-enumeration-classification.md) classifies, and the
defect `DUMP-HOOK-SANDBOX-PARITY` exists for is precisely a convention applied to one of a
pair and not the other.

`-Wno-DECLFILENAME` IS REQUIRED AND IS NOT A DEFECT, for both hooks: each dump uses a fixed
filename that cannot match the generated module name, so bare `-Wall` reports `DECLFILENAME`
and exits nonzero. `bisimulation-flop-merge` said so; `sequential-module-dedup` did not, and
its published lint therefore **failed** — measured at `REVERIFY-EXECUTABILITY.4c2`.

FOUR OUTCOMES, NEVER TWO, so *the artifact was rejected* and *the instrument could not look*
stay apart:

  * `0` — every tool accepted the dump.
  * `1` — a tool REJECTED it. That is a generator bug, per `README.md`.
  * `2` — could not run: a missing tool, a `cargo test` that failed, or a hook that printed
    no path. Never a silent skip: a lint that quietly does not happen reports as clean.
  * `9` — NO-RUN: no hook named, so no experiment was requested (`0047`'s verdict, and the
    same refusal `scripts/reverify_run.py` makes so a bare invocation in a surface-health
    sweep does not read as a broken instrument).

Usage:
    python3 scripts/reverify_downstream_dump.py --hook bisim
    python3 scripts/reverify_downstream_dump.py --hook seq
    python3 scripts/reverify_downstream_dump.py --self-test
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))

EXIT_CLEAN, EXIT_REJECTED, EXIT_CANNOT_RUN, EXIT_NO_RUN = 0, 1, 2, 9


class CannotRun(RuntimeError):
    """The hook or one of its required checks could not complete."""


# Each hook: the env var that arms it, the `cargo test --lib` filter, and the card it backs.
HOOKS = {
    "bisim": {
        "env": "ANVIL_DUMP_BISIM_SV",
        "test": "merge_bisimilar_flops_merges_mutual_swap_registers",
        "card": "docs/knowledge/bisimulation-flop-merge.md",
    },
    "seq": {
        "env": "ANVIL_DUMP_SEQ_MODULE_SV",
        "test": "sequential_dedup_merged_design_is_downstream_clean",
        "card": "docs/knowledge/sequential-module-dedup.md",
    },
}

# One entry per downstream invocation. Yosys appears TWICE on purpose: `synth` runs ABC and
# `synth -noabc` does not, and the cards claim BOTH modes — collapsing them to one would
# quietly drop half the claim.
def tool_commands(filename: str) -> list[tuple[str, str, list[str]]]:
    return [
        ("verilator", "verilator",
         ["verilator", "--lint-only", "-Wall", "-Wno-DECLFILENAME", filename]),
        ("yosys-noabc", "yosys",
         ["yosys", "-p", f"read_verilog -sv {filename}; synth -noabc"]),
        ("yosys-with-abc", "yosys",
         ["yosys", "-p", f"read_verilog -sv {filename}; synth"]),
        ("iverilog", "iverilog",
         ["iverilog", "-g2012", "-o", os.devnull, filename]),
    ]


PRINTED_PATH = re.compile(r"^(?P<env>ANVIL_DUMP_[A-Z_]+): wrote (?P<path>.+)$", re.M)


def run_hook(hook: str) -> Path:
    """Arm the hook, run its one test, and return the path the test PRINTED.

    The path is read from the hook's own output rather than reconstructed: the sandbox
    directory carries the writing process's PID (`CI-GATE-HEALTH.10`), so a caller cannot
    build it, and a reconstruction that guessed would lint a *stale* file from an earlier
    run — which is the failure mode that looks most like success.
    """
    spec = HOOKS[hook]
    env = dict(os.environ, **{spec["env"]: "1"})
    proc = subprocess.run(
        ["cargo", "test", "--lib", spec["test"], "--", "--nocapture"],
        cwd=ROOT, env=env, capture_output=True, text=True,
    )
    if proc.returncode != 0:
        raise CannotRun(f"`cargo test --lib {spec['test']}` exited {proc.returncode}.\n"
                        f"{proc.stderr.strip()[-800:]}")
    hits = [m for m in PRINTED_PATH.finditer(proc.stderr + proc.stdout)
            if m.group("env") == spec["env"]]
    if not hits:
        raise CannotRun(f"the test ran but {spec['env']} printed no path.")
    path = Path(ROOT, hits[-1].group("path"))
    if not path.is_file() or path.stat().st_size == 0:
        raise CannotRun(f"{path} is missing or empty.")
    return path


def lint(sv: Path) -> tuple[int, list[tuple[str, str, int, str]]]:
    """Run each downstream tool on the hook's file and collect its verdict."""
    rows, bad = [], 0
    # Both hooks use fixed filenames. Set the directory separately so Yosys
    # only receives the filename in its read_verilog command.
    for label, binary, argv in tool_commands(sv.name):
        executable = shutil.which(binary)
        if executable is None:
            raise CannotRun(f"`{binary}` is missing from PATH for the {label} check.")
        argv[0] = os.path.abspath(executable)
        r = subprocess.run(argv, cwd=sv.parent, capture_output=True, text=True)
        tail = (r.stderr or r.stdout).strip().splitlines()
        rows.append((label, "accept" if r.returncode == 0 else "REJECT", r.returncode,
                     tail[-1][:160] if tail and r.returncode != 0 else ""))
        bad += r.returncode != 0
    return bad, rows


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description="run a dump hook and lint what it wrote")
    ap.add_argument("--hook", choices=sorted(HOOKS))
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args(argv)

    if args.self_test:
        return self_test()
    if not args.hook:
        print("downstream-dump: NO-RUN: name a hook with --hook "
              f"{{{','.join(sorted(HOOKS))}}}. Refusing is not the same as failing.",
              file=sys.stderr)
        return EXIT_NO_RUN

    try:
        sv = run_hook(args.hook)
        modules = len(re.findall(r"^module ", sv.read_text(encoding="utf-8"), re.M))
        print(f"dump {args.hook}: {sv} ({sv.stat().st_size} B, {modules} module(s))")
        bad, rows = lint(sv)
    except (CannotRun, OSError) as exc:
        print(f"downstream-dump: CANNOT RUN: {exc}", file=sys.stderr)
        return EXIT_CANNOT_RUN
    for label, verdict, code, detail in rows:
        print(f"  {verdict:6s} {label:15s} exit={code} {detail}")
    print(f"downstream-dump: {len(rows)} tool invocation(s); {bad} rejection(s)")
    return EXIT_CLEAN if bad == 0 else EXIT_REJECTED


def self_test() -> int:
    from contextlib import redirect_stderr, redirect_stdout
    from io import StringIO
    from unittest.mock import patch

    passed = failed = 0

    def row(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        print(f"  {'PASS' if ok else 'FAIL'}  {label:66s} {detail}")
        if ok:
            passed += 1
        else:
            failed += 1

    row("S1 both hooks are declared and name a card that exists",
        len(HOOKS) == 2 and all(os.path.isfile(os.path.join(ROOT, h["card"]))
                                for h in HOOKS.values()))

    # S2 — YOSYS RUNS TWICE. The cards claim BOTH modes; if this ever reads 3, one mode has
    # been dropped and the remaining verdict would still print a comfortable `0 rejections`.
    cmds = tool_commands("x.sv")
    row("S2 four invocations, with yosys in BOTH modes",
        len(cmds) == 4 and sum(1 for c in cmds if c[1] == "yosys") == 2,
        f"{[c[0] for c in cmds]}")

    # S3 — the DECLFILENAME suppression is present for verilator and ONLY there. It is the
    # difference between the two cards' published instructions, and the reason one failed.
    ver = next(c for c in cmds if c[0] == "verilator")
    row("S3 verilator carries -Wno-DECLFILENAME (the flag one card omitted)",
        "-Wno-DECLFILENAME" in ver[2] and "-Wall" in ver[2])

    # S4 — the printed-path parser is not constant: it reads the path out of real hook output
    # and returns None-ish on output that carries no such line.
    # The fixture path is deliberately repo-relative: an absolute boot-volume path in a
    # tracked file is a `NO-BOOT-VOLUME-REFS` breach, and this file is tracked (`0031`).
    fixture = ".cache/anvil-sandbox/anvil-bisim-dump-p1/anvil-bisim-merged.sv"
    good = f"some noise\nANVIL_DUMP_BISIM_SV: wrote {fixture}\nmore\n"
    m = [x for x in PRINTED_PATH.finditer(good) if x.group("env") == "ANVIL_DUMP_BISIM_SV"]
    row("S4 the printed-path parser reads a real hook line",
        len(m) == 1 and m[0].group("path") == fixture)
    row("S5 and matches nothing when the hook printed no path (not constant)",
        not list(PRINTED_PATH.finditer("test result: ok. 1 passed\n")))

    # S6 — a bare invocation REFUSES rather than failing, so a surface-health sweep that runs
    # every tracked script with no arguments does not report this one as broken.
    r = subprocess.run([sys.executable, os.path.abspath(__file__)],
                       capture_output=True, text=True)
    row("S6 a bare invocation is NO-RUN (exit 9), not a failure",
        r.returncode == EXIT_NO_RUN, f"exit={r.returncode}")

    args = ["--hook", "bisim"]
    stderr = StringIO()
    with patch.object(subprocess, "run", return_value=subprocess.CompletedProcess(
        args, 0, "test result: ok. 1 passed\n", "",
    )), redirect_stderr(stderr):
        code = main(args)
    row("S7 a missing dump path yields exit 2",
        code == EXIT_CANNOT_RUN and "printed no path" in stderr.getvalue())

    stderr = StringIO()
    with patch(f"{__name__}.run_hook", return_value=Path(__file__)), redirect_stdout(StringIO()):
        with patch.object(shutil, "which", return_value=None), redirect_stderr(stderr):
            code = main(args)
        missing_tool = code == EXIT_CANNOT_RUN and "missing from PATH" in stderr.getvalue()

        result = subprocess.CompletedProcess(args, 1, "", "fixture rejected")
        with patch.object(shutil, "which", return_value="verilator"), patch.object(
            subprocess, "run", return_value=result,
        ):
            code = main(args)
    row("S8 a missing tool yields exit 2", missing_tool)
    row("S9 a downstream rejection yields exit 1", code == EXIT_REJECTED)

    print(f"downstream-dump --self-test: {passed} passed, {failed} failed")
    return EXIT_CLEAN if failed == 0 else EXIT_CANNOT_RUN


if __name__ == "__main__":
    sys.exit(main())
