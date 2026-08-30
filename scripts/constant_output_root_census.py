#!/usr/bin/env python3
"""Census the artifact-level consequence of the stale signal pool: a module output
driven by a constant literal.

`POOL-INDEX-STALENESS.1`.

`gen::module::repair_constant_output_roots` exists so that *"output roots remain
functions of primary inputs and/or leaf endpoints rather than collapsing to trivial
constants after the late proof-cleanup passes"*. It is **default-on**. When it works,
no emitted output is driven by a literal.

It replaces such a root with `gen::cone::pick_terminal_dep_bearing`, whose guarantee —
*"structurally cannot return a `Node::Constant`"* — is implemented by a filter over
**`SignalPool` entries**, not over nodes. `ir::compact::fold_proven_gates` rewrites a
provably-exact gate into a `Node::Constant` **in place**, keeping the `NodeId`, so the
pool entry for that id still records the `DepSet` the node had before. After the cleanup
passes the filter is reading what the node *used to be*, and the repair can be handed the
very thing it is repairing.

WHY THIS CENSUS READS THE ARTIFACT AND NOT THE GENERATOR
--------------------------------------------------------
The defect was first observed with a temporary `eprintln!` inside the repair, which was
then reverted — leaving a published number with no producer, which is the failure
`0122` §(D) and `CLAIM_VERIFICATION.md` leg 3 both name. **The consequence is externally
visible**, so no probe is needed: an output whose drive root is a `Node::Constant` emits
as `assign o_N = <literal>;`. That is a property of the shipped artifact, re-derivable by
anyone with the binary, and it cannot go stale against a refactor of the generator's
internals.

THE FLOOR IS THE PARSE, NOT THE HIT COUNT
------------------------------------------
A regex that matched nothing would report a comfortable zero. So every declared output
port must be matched to exactly one driver; a module where the count of drivers found is
not the count of outputs declared is a **hard failure** (exit 2), whatever the hit count
says. `0` hits under a verified-complete parse is a result; `0` hits under an unverified
parse is a broken harness.

NOT A GATE. It shells out to a release binary and writes a corpus; the exit code is
instrument health, never repository compliance.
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
NEGATIVE_CONTROL = ROOT / "scripts" / "negative_control.sh"
TERMINALS_RS = "src/gen/cone/terminals.rs"

# `output logic [10:0] o_0,`  /  `output logic o_2`
OUTPUT_DECL = re.compile(r"^\s*output\s+logic\s*(?:\[[^\]]*\]\s*)?([A-Za-z_][A-Za-z_0-9]*)\s*,?\s*$")
# `assign o_2 = 8'h0;`
ASSIGN = re.compile(r"^\s*assign\s+([A-Za-z_][A-Za-z_0-9]*)\s*=\s*(.+?);\s*$")
# A sized literal and nothing else: `8'h0`, `20'd12`, `1'b1`.
LITERAL_ONLY = re.compile(r"^\s*[0-9]+'[hbdoHBDO][0-9a-fA-FxXzZ_]+\s*$")


class ProbeError(RuntimeError):
    """A floor tripped: the experiment did not run, so no number may be published."""


def _run(cmd: list[str], **kw) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, **kw)


def emit(seed: int, extra: list[str] | None = None) -> str:
    if not BINARY.exists():
        raise ProbeError(
            f"{BINARY.relative_to(ROOT)} is absent — run `cargo build --release` first"
        )
    res = _run([str(BINARY), "--seed", str(seed), "--count", "1", *(extra or [])])
    if res.returncode != 0:
        raise ProbeError(f"anvil exited {res.returncode} at seed {seed}: {res.stderr[-300:]}")
    return res.stdout


def scan_module(sv: str, seed: int) -> dict:
    """Return the output ports and which of them are driven by a bare literal.

    Floors when the drivers found do not account for every declared output — a partial
    parse reports the same zero as a clean module.
    """
    outputs: list[str] = []
    in_header = False
    for line in sv.splitlines():
        if line.startswith("module "):
            in_header = True
        if in_header and ");" in line:
            in_header = False
        if in_header:
            hit = OUTPUT_DECL.match(line)
            if hit:
                outputs.append(hit.group(1))

    drivers: dict[str, str] = {}
    for line in sv.splitlines():
        hit = ASSIGN.match(line)
        if hit and hit.group(1) in outputs:
            drivers[hit.group(1)] = hit.group(2)

    if not outputs:
        raise ProbeError(
            f"seed {seed}: no output port parsed out of the module header — the parse is "
            "broken, and a broken parse reports the same zero as a clean module"
        )
    missing = [o for o in outputs if o not in drivers]
    if missing:
        raise ProbeError(
            f"seed {seed}: {len(missing)} of {len(outputs)} declared output(s) have no "
            f"`assign` this census could find ({missing[:3]}). The parse is incomplete, so "
            "its hit count is a lower bound of unknown depth rather than a measurement"
        )

    constant = sorted(o for o in outputs if LITERAL_ONLY.match(drivers[o]))
    return {
        "seed": seed,
        "outputs": len(outputs),
        "constant_driven": constant,
        "drivers": {o: drivers[o] for o in constant},
    }


def sweep(seeds: range, extra: list[str] | None = None) -> dict:
    modules = [scan_module(emit(s, extra), s) for s in seeds]
    ports = sum(m["outputs"] for m in modules)
    hits = sum(len(m["constant_driven"]) for m in modules)
    if ports == 0:
        raise ProbeError("the corpus declares no output ports at all — nothing was measured")
    return {
        "modules": len(modules),
        "output_ports": ports,
        "constant_driven_ports": hits,
        "modules_affected": sum(1 for m in modules if m["constant_driven"]),
        "seeds_affected": [m["seed"] for m in modules if m["constant_driven"]],
        "examples": [
            {"seed": m["seed"], "port": p, "driver": m["drivers"][p]}
            for m in modules
            for p in m["constant_driven"]
        ][:10],
    }


def _node_truth_expr() -> str:
    """Mutation: make the dep-bearing pool filter read the NODE as well as the record.

    This is the candidate repair `POOL-INDEX-STALENESS.2` will rule on, used here purely
    as an **attribution** experiment: if the artifact-level hits vanish under it, the
    stale pool entry is the cause; if they survive, it is not, and `.2` would have been
    ruling on the wrong mechanism. The mutation is reverted before any verdict is
    reported — `negative_control.sh` owns the backup and the verified restore.
    """
    return (
        r"s/\Qnot_excluded(&e) && !e.deps.is_empty()\E"
        r"/not_excluded(\&e) \&\& !e.deps.is_empty()"
        r" \&\& !matches!(m.nodes[e.node as usize], Node::Constant { .. })/g"
    )


# The in-place node rewrites that can invalidate a pool record — DERIVED from the
# source rather than remembered (`--self-test` row S9). A pass that remaps operands
# does not qualify: the pool keys on `NodeId`, and a remap leaves the node it points
# at unchanged. Only a rewrite of what a node *is* can make the record describe a
# node that no longer exists in that form.
CONSTANT_IZERS = ("fold_proven_gates", "flatten_posthoc_associative_gates")
COMPACT_RS = "src/ir/compact.rs"


def _disable_expr(passes: tuple[str, ...]) -> str:
    alt = "|".join(passes)
    return (
        rf"s/pub fn ({alt})\(m: &mut Module\) -> u32 \{{"
        r"/pub fn $1(m: \&mut Module) -> u32 { if true { return 0; }/g"
    )


def _measure_under(subject: str, expr: str, seeds: range) -> dict:
    res = _run([str(NEGATIVE_CONTROL), "apply", subject, expr])
    if res.returncode != 0:
        raise ProbeError(
            f"apply failed on {subject} (exit {res.returncode}) — the experiment did not "
            f"run, so nothing is attributed: {res.stderr.strip()[:300]}"
        )
    try:
        build = _run(["cargo", "build", "--release"])
        if build.returncode != 0:
            raise ProbeError(
                f"the mutated tree does not build (exit {build.returncode}): "
                f"{build.stderr.strip()[-400:]}"
            )
        return sweep(seeds)
    finally:
        restore = _run([str(NEGATIVE_CONTROL), "restore", subject])
        if restore.returncode != 0:
            print(f"constant-output-root: RESTORE FAILED for {subject}: "
                  f"{restore.stderr.strip()[:300]}", file=sys.stderr)
        rebuild = _run(["cargo", "build", "--release"])
        if rebuild.returncode != 0:
            print("constant-output-root: rebuild after restore FAILED — "
                  f"{BINARY.relative_to(ROOT)} is now the MUTATED binary", file=sys.stderr)


def attribute_writers(seeds: range) -> dict:
    """Which in-place rewrite wrote the staleness the repair then read?

    **`leave one active`, not `disable one`** — `0122` §(D) recorded what it cost this
    repository to confuse the two, and the confusion is available here for exactly the
    same reason: with two candidates, *"disabling either changes nothing"* is consistent
    with one cause and with two.

    **Every configuration is reported as a measured pair**, never as a pass or a fail.
    Disabling a cleanup pass moves the whole corpus — the output-port denominator is
    printed beside every hit count so a shifted population cannot be read as a result.
    """
    out: dict[str, dict] = {}
    for keep in CONSTANT_IZERS:
        others = tuple(c for c in CONSTANT_IZERS if c != keep)
        out[f"only {keep} active"] = _measure_under(
            COMPACT_RS, _disable_expr(others), seeds)
    out["both disabled"] = _measure_under(COMPACT_RS, _disable_expr(CONSTANT_IZERS), seeds)
    return out


MODULE_RS = "src/gen/module.rs"
CALL_SITE = "        let replacement = cone::pick_terminal_dep_bearing(g, m, pool, *width, None);"
CALL_PROBE_TAG = "POOL_STALE_PROBE"


def _call_rate_expr() -> str:
    """Insert a counting line at the repair's call site, tagged and reverted.

    The **census owns the mutation**, which is the whole point: the first version of this
    number came from an `eprintln!` added by hand and then `git checkout`-ed away, leaving
    a published figure with no producer — the failure `0122` §(D) records. Applied and
    restored through `negative_control.sh`, so the number is re-runnable by anyone.
    """
    probe = (
        CALL_SITE.strip()
        + r'\n        eprintln!("'
        + CALL_PROBE_TAG
        + r' {}", matches!(m.nodes[replacement as usize], Node::Constant { .. }));'
    )
    return rf"s/\Q{CALL_SITE.strip()}\E/{probe}/g"


def call_rate(seeds: range) -> dict:
    """How many of the repair's calls are handed a node that is now a `Node::Constant`.

    The artifact-level census above measures the **consequence**; this measures the
    **exposure**, which is the per-call rate the leaf's acceptance asks for and which no
    external surface can show. Floors when the probe prints nothing: a silent probe and a
    zero rate are the same output and opposite facts.
    """
    res = _run([str(NEGATIVE_CONTROL), "apply", MODULE_RS, _call_rate_expr()])
    if res.returncode != 0:
        raise ProbeError(
            f"apply failed on {MODULE_RS} (exit {res.returncode}) — the call-rate "
            f"experiment did not run: {res.stderr.strip()[:300]}"
        )
    try:
        build = _run(["cargo", "build", "--release"])
        if build.returncode != 0:
            raise ProbeError(f"the probed tree does not build: {build.stderr.strip()[-400:]}")
        calls = stale = 0
        modules_calling = 0
        for seed in seeds:
            out = _run([str(BINARY), "--seed", str(seed), "--count", "1"])
            if out.returncode != 0:
                raise ProbeError(f"anvil exited {out.returncode} at seed {seed}")
            lines = [l for l in out.stderr.splitlines() if l.startswith(CALL_PROBE_TAG)]
            if lines:
                modules_calling += 1
            calls += len(lines)
            stale += sum(1 for l in lines if l.endswith("true"))
        if calls == 0:
            raise ProbeError(
                "the probe printed nothing across the whole sweep — either the repair "
                "never fires or the probe did not land, and those are the same output "
                "with opposite meanings"
            )
        return {"calls": calls, "stale": stale, "modules_calling": modules_calling,
                "modules": len(list(seeds))}
    finally:
        restore = _run([str(NEGATIVE_CONTROL), "restore", MODULE_RS])
        if restore.returncode != 0:
            print(f"constant-output-root: RESTORE FAILED for {MODULE_RS}: "
                  f"{restore.stderr.strip()[:300]}", file=sys.stderr)
        rebuild = _run(["cargo", "build", "--release"])
        if rebuild.returncode != 0:
            print("constant-output-root: rebuild after restore FAILED — "
                  f"{BINARY.relative_to(ROOT)} is now the MUTATED binary", file=sys.stderr)


def attribute(seeds: range) -> dict:
    """Re-measure with the pool filter reading the node. Reverts, then rebuilds."""
    res = _run([str(NEGATIVE_CONTROL), "apply", TERMINALS_RS, _node_truth_expr()])
    if res.returncode != 0:
        raise ProbeError(
            f"apply failed (exit {res.returncode}) — the attribution experiment did not "
            f"run, so nothing is attributed: {res.stderr.strip()[:300]}"
        )
    try:
        build = _run(["cargo", "build", "--release"])
        if build.returncode != 0:
            raise ProbeError(
                f"the mutated tree does not build (exit {build.returncode}): "
                f"{build.stderr.strip()[-400:]}"
            )
        return sweep(seeds)
    finally:
        restore = _run([str(NEGATIVE_CONTROL), "restore", TERMINALS_RS])
        if restore.returncode != 0:
            print(
                f"constant-output-root: RESTORE FAILED for {TERMINALS_RS}: "
                f"{restore.stderr.strip()[:300]}",
                file=sys.stderr,
            )
        rebuild = _run(["cargo", "build", "--release"])
        if rebuild.returncode != 0:
            print(
                "constant-output-root: rebuild after restore FAILED — "
                f"{BINARY.relative_to(ROOT)} is now the MUTATED binary",
                file=sys.stderr,
            )


def render(label: str, r: dict) -> None:
    print(
        f"{label}: {r['constant_driven_ports']} of {r['output_ports']} output port(s) "
        f"driven by a literal, in {r['modules_affected']} of {r['modules']} module(s)"
    )
    if r["seeds_affected"]:
        print(f"    seeds: {r['seeds_affected']}")
    for ex in r["examples"]:
        print(f"    seed {ex['seed']}: assign {ex['port']} = {ex['driver']};")


def self_test() -> int:
    rows: list[tuple[str, bool, str]] = []

    def row(name: str, ok: bool, note: str = "") -> None:
        rows.append((name, ok, note))

    clean = (
        "module m (\n    input logic clk,\n    output logic [3:0] o_0,\n"
        "    output logic o_1\n);\n  assign o_0 = w_1;\n  assign o_1 = 1'b1;\nendmodule\n"
    )
    got = scan_module(clean, 0)
    row("S1 a bare literal driver is a hit", got["constant_driven"] == ["o_1"],
        str(got["constant_driven"]))
    row("S2 a named driver is not a hit", "o_0" not in got["constant_driven"])
    row("S3 both outputs are accounted for", got["outputs"] == 2, str(got["outputs"]))

    # S4 — an expression that merely CONTAINS a literal is not a constant root.
    expr = clean.replace("assign o_1 = 1'b1;", "assign o_1 = w_2 + 8'h3;")
    row("S4 a literal inside an expression is not a hit",
        scan_module(expr, 0)["constant_driven"] == [])

    # S5 — the parse floor fires when a declared output has no driver found.
    partial = clean.replace("  assign o_0 = w_1;\n", "")
    try:
        scan_module(partial, 0)
        row("S5 an unaccounted output is a floor", False, "no ProbeError raised")
    except ProbeError:
        row("S5 an unaccounted output is a floor", True)

    # S6 — a header with no outputs is a floor, not a clean zero.
    try:
        scan_module("module m (\n    input logic clk\n);\nendmodule\n", 0)
        row("S6 a header with no outputs is a floor", False, "no ProbeError raised")
    except ProbeError:
        row("S6 a header with no outputs is a floor", True)

    # S7 — the mutation target exists verbatim, so `apply` cannot silently no-op
    # (the exit-9 class `negative_control.sh` exists for).
    src = (ROOT / TERMINALS_RS).read_text(encoding="utf-8")
    row("S7 the attribution mutation has a verbatim target",
        "not_excluded(&e) && !e.deps.is_empty()" in src)

    # S8 — the repair this census is about is still called, and still default-on.
    module_rs = (ROOT / "src" / "gen" / "module.rs").read_text(encoding="utf-8")
    row("S8 repair_constant_output_roots is still called by finalize",
        "repair_constant_output_roots(g, m, pool)" in module_rs)
    row("S8b the call-rate probe has a verbatim target", CALL_SITE in module_rs)

    # S9 — the writer set is DERIVED from the source: every production in-place node
    # rewrite must be a named candidate, or the attribution is over the wrong set.
    compact = (ROOT / COMPACT_RS).read_text(encoding="utf-8")
    in_place = compact.count("m.nodes[node_id as usize] = Node::Constant")
    row("S9 every in-place constant rewrite in compact.rs has a named candidate",
        in_place == len(CONSTANT_IZERS),
        f"{in_place} rewrite(s), {len(CONSTANT_IZERS)} candidate(s)")
    row("S10 each candidate has a verbatim disable target",
        all(f"pub fn {c}(m: &mut Module) -> u32 {{" in compact for c in CONSTANT_IZERS))

    failed = sum(1 for _, ok, _ in rows if not ok)
    for name, ok, note in rows:
        print(f"  [{'ok' if ok else 'FAIL'}] {name}{(' — ' + note) if note else ''}")
    print(f"constant-output-root --self-test: {len(rows) - failed}/{len(rows)} rows ok")
    return 0 if failed == 0 else 1


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--seed-start", type=int, default=1)
    ap.add_argument("--seeds", type=int, default=200, help="modules, one per seed")
    ap.add_argument("--attribute", action="store_true",
                    help="re-measure with the pool filter reading the node (reverted after)")
    ap.add_argument("--attribute-writers", action="store_true",
                    help="leave-one-active over the in-place constant-izers (reverted after)")
    ap.add_argument("--call-rate", action="store_true",
                    help="per-call exposure at the repair's call site (probe, reverted after)")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        seeds = range(args.seed_start, args.seed_start + args.seeds)
        out = {"baseline": sweep(seeds)}
        if args.attribute:
            out["node_truth_filter"] = attribute(seeds)
        if args.attribute_writers:
            out.update(attribute_writers(seeds))
        if args.call_rate:
            out["call_rate"] = call_rate(seeds)
    except ProbeError as exc:
        print(f"constant-output-root: FLOOR — {exc}", file=sys.stderr)
        return 2

    if args.json:
        print(json.dumps(out, indent=2, sort_keys=True))
    else:
        render("baseline (as shipped)", out["baseline"])
        for key, value in out.items():
            if key.startswith("only ") or key == "both disabled":
                render(key, value)
        if "call_rate" in out:
            c = out["call_rate"]
            print(f"call rate: {c['stale']} of {c['calls']} repair call(s) were handed a "
                  f"node that is now a Node::Constant, across {c['modules_calling']} of "
                  f"{c['modules']} module(s) where the repair fired at all")
        if "node_truth_filter" in out:
            render("with the pool filter reading the node", out["node_truth_filter"])
            base = out["baseline"]["constant_driven_ports"]
            treated = out["node_truth_filter"]["constant_driven_ports"]
            print(f"\nconstant-driven output ports: {base} -> {treated}")
            print("Reported as the measured pair, never as a verdict: the mutation is a "
                  "candidate repair used here only to ATTRIBUTE (`0122` §(D)).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
