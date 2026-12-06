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
IDENTIFIER_ONLY = re.compile(r"^\s*[A-Za-z_][A-Za-z_0-9]*\s*$")
LITERAL_ONLY = re.compile(r"^\s*[0-9]+'[hbdoHBDO][0-9a-fA-FxXzZ_]+\s*$")


class ProbeError(RuntimeError):
    """A floor tripped: the experiment did not run, so no number may be published."""


def _run(cmd: list[str], **kw) -> subprocess.CompletedProcess:
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, **kw)


# A single generated module is sub-second; anything approaching this is a hang, and a
# hang is a FLOOR rather than a wait. Measured once during `POOL-INDEX-STALENESS.2`: an
# `anvil --seed 1 --count 1` sat for four minutes at zero CPU and the sweep simply
# stopped, which from outside is indistinguishable from a slow corpus. A stalled run
# publishes no number either way, so it should say so.
BINARY_TIMEOUT_S = 120


def _run_binary(args: list[str], what: str) -> subprocess.CompletedProcess:
    """Invoke the release binary under a deadline; a stall is a floor, not a wait."""
    if not BINARY.exists():
        raise ProbeError(
            f"{BINARY.relative_to(ROOT)} is absent — run `cargo build --release` first"
        )
    try:
        res = _run([str(BINARY), *args], timeout=BINARY_TIMEOUT_S)
    except subprocess.TimeoutExpired as exc:
        raise ProbeError(
            f"{what} did not finish within {BINARY_TIMEOUT_S}s — the sweep is incomplete, "
            "so no rate from it means anything"
        ) from exc
    if res.returncode != 0:
        raise ProbeError(f"{what} exited {res.returncode}: {res.stderr[-300:]}")
    return res


def emit(seed: int, extra: list[str] | None = None) -> str:
    return _run_binary(
        ["--seed", str(seed), "--count", "1", *(extra or [])], f"anvil at seed {seed}"
    ).stdout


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

    # Every plain assign, so a literal behind names is found too. `assign o_0 = case_mux_0;` with
    # `assign case_mux_0 = 28'hbbd81a3;` is the same defect, and reading only the output's own line
    # counted it as clean: 0 found where this reads 3 of 512 ports over 200 seeds (TRUST-HARDENING.36).
    every_drive: dict[str, str] = {}
    for line in sv.splitlines():
        hit = ASSIGN.match(line)
        if hit:
            every_drive[hit.group(1)] = hit.group(2)
    drivers = {o: every_drive[o] for o in outputs if o in every_drive}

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

    def final_driver(output: str) -> str:
        """Follow plain names to what finally drives this output. Chains are short, and the bound is a backstop."""
        at = drivers[output]
        for _ in range(64):
            if not IDENTIFIER_ONLY.match(at) or at not in every_drive:
                break
            at = every_drive[at]
        return at

    constant = sorted(o for o in outputs if LITERAL_ONLY.match(final_driver(o)))
    return {
        "seed": seed,
        "outputs": len(outputs),
        "constant_driven": constant,
        "drivers": {o: final_driver(o) for o in constant},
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


# The landed admissibility predicate, verbatim — `cone::is_dep_bearing_source`'s whole
# body. It is ONE site because `POOL-INDEX-STALENESS.3` factored it out of both picker
# tiers and all eleven `hierarchy.rs` pre-check guards, which is what lets a single
# substitution take the entire fix out.
NODE_TRUTH_CLAUSE = (
    "!e.deps.is_empty() && !matches!(m.nodes[e.node as usize], Node::Constant { .. })"
)


def _without_node_truth_expr() -> str:
    """Mutation: take the NODE out of the admissibility test, leaving only the record.

    **The arm inverted when the fix landed, and that is the point.** Until
    `POOL-INDEX-STALENESS.3` this mutation *added* the node check, as an attribution
    experiment: the hits vanishing under it is what identified the stale pool entry as
    the cause. Applying a landed repair is not an experiment, so the mutation now
    **removes** it — `DOCTRINE_ENFORCEMENT.md` §9's *delete the subject and re-run it*,
    which is the only form that can still fail.

    `{ let _ = m; true }` rather than a bare deletion: the mutated tree must build
    **cleanly**, or an unused-parameter warning is the loudest thing in the transcript
    and the reader has to decide whether it mattered.

    The mutation is reverted before any verdict is reported — `negative_control.sh` owns
    the backup and the verified restore.
    """
    return (
        rf"s/\Q{NODE_TRUTH_CLAUSE}\E"
        r"/!e.deps.is_empty() \&\& { let _ = m; true }/g"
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
CALL_SITE = "        let mut replacement = cone::pick_terminal_dep_bearing(g, m, pool, *width, None);"
CALL_PROBE_TAG = "POOL_STALE_PROBE"


# Where `finalize_generated_module` INVOKES the repair — the point at which the pool has
# been through every cleanup pass and is about to be read. Distinct from `CALL_SITE`,
# which is the pick inside the repair itself.
REPAIR_INVOCATION = "    let repaired_constant_drives = repair_constant_output_roots(g, m, pool);"


def _call_rate_probe() -> str:
    """Tag the initial pick before any fallback reassigns it."""
    return (
        CALL_SITE.strip()
        + r'\n        eprintln!("'
        + CALL_PROBE_TAG
        + r' {}", matches!(m.nodes[replacement as usize], Node::Constant { .. }));'
    )


def _call_rate_expr() -> str:
    """Insert a counting line at the repair's call site, tagged and reverted.

    The **census owns the mutation**, which is the whole point: the first version of this
    number came from an `eprintln!` added by hand and then `git checkout`-ed away, leaving
    a published figure with no producer — the failure `0122` §(D) records. Applied and
    restored through `negative_control.sh`, so the number is re-runnable by anyone.
    """
    return rf"s/\Q{CALL_SITE.strip()}\E/{_call_rate_probe()}/g"


def call_rate(seeds: range) -> dict:
    """How many of the repair's initial picks are a `Node::Constant`.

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
            out = _run_binary(["--seed", str(seed), "--count", "1"],
                              f"the probed anvil at seed {seed}")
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


PTDB_SIG = "pub(crate) fn pick_terminal_dep_bearing("
PTDB_TAG = "PTDB_PROBE"
POOL_PRE_TAG = "POOL_PRE"
POOL_POST_TAG = "POOL_POST"
FINALIZE_HEAD = "    summarize_flop_mux_metadata(m);"

# The contamination predicate, as one Rust expression, used at both pool probe points.
_CONTAMINATED = (
    "pool.iter().filter(|e| !e.deps.is_empty() "
    "&& matches!(m.nodes[e.node as usize], Node::Constant { .. })).count()"
)


def _guarantee_expr() -> str:
    """Wrap `pick_terminal_dep_bearing` so EVERY return path reports its variant.

    The subject is the guarantee itself — *"structurally cannot return a
    `Node::Constant`"* — rather than one caller's exposure, so the probe goes on the
    helper and covers the tier-1 pool pick and the width-adapter fallback alike. The
    original body becomes the inner function verbatim; only the entry point is new,
    which is why the anchor is the signature's first line and nothing else moves.
    """
    inner = (
        PTDB_SIG
        + r"\n    g: &mut Generator,"
        + r"\n    m: &mut Module,"
        + r"\n    pool: &mut SignalPool,"
        + r"\n    width: u32,"
        + r"\n    exclude: Option<NodeId>,"
        + r"\n) -> NodeId {"
        + r"\n    let picked = pick_terminal_dep_bearing_probe_inner(g, m, pool, width, exclude);"
        + r'\n    eprintln!("' + PTDB_TAG
        + r' {}", matches!(m.nodes[picked as usize], Node::Constant { .. }));'
        + r"\n    picked"
        + r"\n}"
        + r"\n"
        + r"\nfn pick_terminal_dep_bearing_probe_inner("
    )
    return rf"s/\Q{PTDB_SIG}\E/{inner}/g"


def _module_probe_expr() -> str:
    """Three probes in ONE expression, because one file gets one backup slot.

    `negative_control.sh` keeps a single backup per subject and refuses a second
    `apply` over it, which is the right contract — so the three module-side probes are
    chained with perl's `+`, and the count it asserts is their sum. Any one of them
    failing to match therefore still trips the exit-9 *the experiment did not run*
    class only if ALL three miss; the per-probe floor is the tag counts below, each of
    which is checked for silence separately.

    * `POOL_PRE`  — the pool as CONSTRUCTION left it, before any cleanup pass.
    * `POOL_POST` — the same pool where the default-on repair reads it.
    * the repair's own call-site tag, shared verbatim with `--call-rate`.
    """
    pre = (
        FINALIZE_HEAD
        + r'\n    eprintln!("' + POOL_PRE_TAG + r' {} {}", '
        + _CONTAMINATED + r", pool.len());"
    )
    post = (
        r'    eprintln!("' + POOL_POST_TAG + r' {} {}", '
        + _CONTAMINATED + r", pool.len());"
        + r"\n" + REPAIR_INVOCATION
    )
    return (
        rf"s/\Q{FINALIZE_HEAD}\E/{pre}/g"
        rf" + s/\Q{REPAIR_INVOCATION}\E/{post}/g"
        rf" + s/\Q{CALL_SITE}\E/{_call_rate_probe()}/g"
    )


INTERN_RS = "src/ir/intern.rs"
INTERN_TAG = "INTERN_RET"

# The three points at which `Module::intern_gate` SHORT-CIRCUITS: it may return the id of
# a node it did not create, and that node can be a `Node::Constant` while the caller is
# holding a non-empty `DepSet` computed from the operands it asked for. Derived from the
# source by `--self-test` row S14, not remembered: a fourth short-circuit added later
# would make an attribution over these three incomplete without saying so.
INTERN_SHORT_CIRCUITS = (
    ("flatten_associative", "flat_id"),
    ("fold_constants", "folded_id"),
    ("apply_peephole", "rewritten_id"),
)


def _intern_return_line(var: str) -> str:
    """The verbatim `return` line of one short-circuit — the anchor and the floor."""
    return f"                return ({var}, is_new);"


def _intern_probe_expr() -> str:
    """Report, at each short-circuit, whether it hands back a CONSTANT under non-empty deps.

    That triple — `is_new`, `deps` non-empty, the returned node is a `Node::Constant` — is
    exactly a contaminated pool record at construction, because every `pool.add` in the
    generator is guarded by `if is_new` and passes the `deps` it computed for the gate it
    ASKED for. It is an upper bound, not the count: not every `intern_gate` caller adds to
    the pool. An upper bound is what an attribution needs here — a candidate that cannot
    reach the measured population is cleared by arithmetic alone.
    """
    parts = []
    for callee, var in INTERN_SHORT_CIRCUITS:
        line = _intern_return_line(var)
        probe = (
            r'                eprintln!("' + INTERN_TAG + " " + callee
            + r' {} {} {}", is_new, !deps.is_empty(), '
            + rf"matches!(self.nodes[{var} as usize], Node::Constant {{ .. }}));"
            + r"\n" + line
        )
        parts.append(rf"s/\Q{line}\E/{probe}/")
    return " + ".join(parts)


def attribute_construction(seeds: range) -> dict:
    """WHO contaminates the pool during construction, before any cleanup pass runs?

    `POOL-INDEX-STALENESS.1` recorded, as the fact `.2` should start from, that *"during
    construction no node has been rewritten in place, so a `Constant` is already excluded
    by the pool's own empty-`DepSet` record"* — and told `.2` to measure it. It is
    **false**, and `--guarantee-exposure` measures by how much. This mode names the writer.

    The candidate is not an in-place rewrite at all, which is why `.0`'s and `.1`'s writer
    set — derived from `compact.rs` — could not contain it: `Module::intern_gate` can
    return the id of a node it did **not** create, through associative flattening,
    constant folding or a peephole rewrite. The caller cannot tell, so it runs its
    `if is_new { pool.add(id, width, deps) }` with the `DepSet` of the gate it asked for
    while the id names a `Node::Constant`.

    Each short-circuit is counted separately, so *"disabling either changes nothing"*
    never has to be interpreted (`0122` §(D)).
    """
    res = _run([str(NEGATIVE_CONTROL), "apply", INTERN_RS, _intern_probe_expr()])
    if res.returncode != 0:
        raise ProbeError(
            f"apply failed on {INTERN_RS} (exit {res.returncode}) — the construction "
            f"attribution did not run: {res.stderr.strip()[:300]}"
        )
    try:
        build = _run(["cargo", "build", "--release"])
        if build.returncode != 0:
            raise ProbeError(f"the probed tree does not build: {build.stderr.strip()[-400:]}")
        seen = {callee: 0 for callee, _ in INTERN_SHORT_CIRCUITS}
        contaminating = {callee: 0 for callee, _ in INTERN_SHORT_CIRCUITS}
        for seed in seeds:
            out = _run_binary(["--seed", str(seed), "--count", "1"],
                              f"the probed anvil at seed {seed}")
            for line in out.stderr.splitlines():
                if not line.startswith(INTERN_TAG):
                    continue
                _, callee, is_new, has_deps, is_const = line.split()
                seen[callee] = seen.get(callee, 0) + 1
                if is_new == "true" and has_deps == "true" and is_const == "true":
                    contaminating[callee] = contaminating.get(callee, 0) + 1
        if sum(seen.values()) == 0:
            raise ProbeError(
                "no short-circuit fired across the whole sweep — the probe did not land, "
                "and a silent probe is not a clean result"
            )
        return {"short_circuits_taken": seen, "contaminating_returns": contaminating,
                "modules": len(list(seeds))}
    finally:
        restore = _run([str(NEGATIVE_CONTROL), "restore", INTERN_RS])
        if restore.returncode != 0:
            print(f"constant-output-root: RESTORE FAILED for {INTERN_RS}: "
                  f"{restore.stderr.strip()[:300]}", file=sys.stderr)
        rebuild = _run(["cargo", "build", "--release"])
        if rebuild.returncode != 0:
            print("constant-output-root: rebuild after restore FAILED — "
                  f"{BINARY.relative_to(ROOT)} is now the MUTATED binary", file=sys.stderr)


def guarantee_exposure(seeds: range) -> dict:
    """Is the dep-bearing guarantee intact DURING construction, or only broken after it?

    `POOL-INDEX-STALENESS.1` left `.2` one fact to start from and told it to measure
    rather than assume it: *"during construction no node has been rewritten in place, so
    a `Constant` is already excluded by the pool's own empty-`DepSet` record."*

    **That is a claim about the INDEX, so the index is what is read** — not one caller's
    luck. A call-site probe alone cannot answer it: a helper nothing calls on this corpus
    reports a comfortable zero whatever the pool contains, and the pool is what the
    guarantee rests on. So two things are measured on one build and one sweep:

    * the **pool**, at the two points that matter — as construction left it, and where
      the default-on repair reads it. A `Node::Constant` entry whose recorded `DepSet` is
      non-empty is a contaminated record, whoever wrote it.
    * the **helper**, at every call from anywhere, with the one post-construction caller
      tagged at its own call site so the counts nest and subtract honestly.
    """
    res = _run([str(NEGATIVE_CONTROL), "apply", TERMINALS_RS, _guarantee_expr()])
    if res.returncode != 0:
        raise ProbeError(
            f"apply failed on {TERMINALS_RS} (exit {res.returncode}) — the guarantee "
            f"experiment did not run: {res.stderr.strip()[:300]}"
        )
    applied = [TERMINALS_RS]
    try:
        res = _run([str(NEGATIVE_CONTROL), "apply", MODULE_RS, _module_probe_expr()])
        if res.returncode != 0:
            raise ProbeError(
                f"apply failed on {MODULE_RS} (exit {res.returncode}) — the guarantee "
                f"experiment did not run: {res.stderr.strip()[:300]}"
            )
        applied.append(MODULE_RS)
        build = _run(["cargo", "build", "--release"])
        if build.returncode != 0:
            raise ProbeError(f"the probed tree does not build: {build.stderr.strip()[-400:]}")

        calls = const_returns = repair_calls = repair_const = 0
        pre_dirty = pre_entries = post_dirty = post_entries = 0
        pre_lines = post_lines = 0
        modules_dirty_pre = modules_dirty_post = 0
        for seed in seeds:
            out = _run_binary(["--seed", str(seed), "--count", "1"],
                              f"the probed anvil at seed {seed}")
            for line in out.stderr.splitlines():
                if line.startswith(PTDB_TAG):
                    calls += 1
                    const_returns += line.endswith("true")
                elif line.startswith(CALL_PROBE_TAG):
                    repair_calls += 1
                    repair_const += line.endswith("true")
                elif line.startswith(POOL_PRE_TAG):
                    _, dirty, total = line.split()
                    pre_lines += 1
                    pre_dirty += int(dirty)
                    pre_entries += int(total)
                    modules_dirty_pre += int(dirty) > 0
                elif line.startswith(POOL_POST_TAG):
                    _, dirty, total = line.split()
                    post_lines += 1
                    post_dirty += int(dirty)
                    post_entries += int(total)
                    modules_dirty_post += int(dirty) > 0
        n = len(list(seeds))
        for tag, seen in ((POOL_PRE_TAG, pre_lines), (POOL_POST_TAG, post_lines)):
            if seen == 0:
                raise ProbeError(
                    f"the {tag} probe printed nothing across the whole sweep — a silent "
                    "probe and a clean pool are the same output and opposite facts"
                )
        if repair_calls == 0:
            raise ProbeError(
                "the repair probe printed nothing — the post-construction caller cannot "
                "be subtracted out, so no construction-time figure may be published"
            )
        if repair_const > const_returns:
            raise ProbeError(
                f"the repair reported {repair_const} constant(s) but the helper only "
                f"{const_returns} — the two probes are not nested, so the subtraction "
                "is meaningless"
            )
        if pre_entries == 0 or post_entries == 0:
            raise ProbeError(
                "the pool is empty at a probe point — the denominator is missing, so a "
                "zero numerator says nothing"
            )
        return {
            "modules": n,
            "calls": calls,
            "constant_returns": const_returns,
            "repair_calls": repair_calls,
            "repair_constant_returns": repair_const,
            "construction_calls": calls - repair_calls,
            "construction_constant_returns": const_returns - repair_const,
            "pool_pre_contaminated": pre_dirty,
            "pool_pre_entries": pre_entries,
            "pool_pre_modules": modules_dirty_pre,
            "pool_post_contaminated": post_dirty,
            "pool_post_entries": post_entries,
            "pool_post_modules": modules_dirty_post,
        }
    finally:
        for subject in reversed(applied):
            restore = _run([str(NEGATIVE_CONTROL), "restore", subject])
            if restore.returncode != 0:
                print(f"constant-output-root: RESTORE FAILED for {subject}: "
                      f"{restore.stderr.strip()[:300]}", file=sys.stderr)
        rebuild = _run(["cargo", "build", "--release"])
        if rebuild.returncode != 0:
            print("constant-output-root: rebuild after restore FAILED — "
                  f"{BINARY.relative_to(ROOT)} is now the MUTATED binary", file=sys.stderr)


# The RESULT-SIDE FLOOR, `0125` option (vi), as a verbatim mutation target. Removing
# it is half of "remove the treatment", because the ruling adopted (i) WITH (vi) and
# not (i) alone.
RESULT_FLOOR = "            !matches!(m.nodes[replacement as usize], Node::Constant { .. }),"


def _without_result_floor_expr() -> str:
    """Mutation: neuter the repair's result-side assertion, leaving its shape intact."""
    return rf"s/\Q{RESULT_FLOOR}\E/            true,/g"


def floor_fires(seeds: range) -> dict:
    """Does the result-side floor actually FIRE when the predicate is re-broken?

    This is the negative control on option (vi) rather than on option (i), and it has
    to be a separate arm because the two treatments interfere: with the predicate
    removed and the floor live, the generator **aborts** instead of emitting a
    constant-driven port, so there is no artifact rate left to count. That
    interference is the floor working, and measuring it is cheaper than arguing it.

    It also settles the `debug_assert!` question by observation rather than by
    reasoning: this arm builds `--release`, which is where a `debug_assert!` compiles
    away, and the abort still happens.

    A sweep that finishes WITHOUT an abort is a finding, not a pass — it would mean
    the floor cannot see the very defect it was placed for.
    """
    res = _run([str(NEGATIVE_CONTROL), "apply", TERMINALS_RS, _without_node_truth_expr()])
    if res.returncode != 0:
        raise ProbeError(
            f"apply failed on {TERMINALS_RS} (exit {res.returncode}) — the floor "
            f"experiment did not run: {res.stderr.strip()[:300]}"
        )
    try:
        build = _run(["cargo", "build", "--release"])
        if build.returncode != 0:
            raise ProbeError(f"the mutated tree does not build: {build.stderr.strip()[-400:]}")
        for seed in seeds:
            out = _run([str(BINARY), "--seed", str(seed), "--count", "1"],
                       timeout=BINARY_TIMEOUT_S)
            if out.returncode != 0:
                if "repair_constant_output_roots" not in out.stderr:
                    raise ProbeError(
                        f"anvil exited {out.returncode} at seed {seed} for a reason that "
                        f"is not the floor: {out.stderr.strip()[-300:]}"
                    )
                return {"fired": True, "seed": seed,
                        "scanned": seed - seeds.start + 1,
                        "release_build": True}
        raise ProbeError(
            f"the floor did NOT fire in {len(list(seeds))} seed(s) with the predicate "
            "removed — it cannot see the defect it was placed for, which is a finding "
            "about the floor and not a clean bill of health"
        )
    finally:
        restore = _run([str(NEGATIVE_CONTROL), "restore", TERMINALS_RS])
        if restore.returncode != 0:
            print(f"constant-output-root: RESTORE FAILED for {TERMINALS_RS}: "
                  f"{restore.stderr.strip()[:300]}", file=sys.stderr)
        rebuild = _run(["cargo", "build", "--release"])
        if rebuild.returncode != 0:
            print("constant-output-root: rebuild after restore FAILED — "
                  f"{BINARY.relative_to(ROOT)} is now the MUTATED binary", file=sys.stderr)


# --- the TIER SPLIT, and the reconciliation that makes it trustworthy ------------
#
# `--guarantee-exposure` answers *"does the picker return a Constant?"* over the whole
# function. It cannot say WHICH TIER returned it, and tier 2 is the one whose exclusion
# is not structural: it interns through `make_width_adapter`, and `intern_gate`'s
# AST-cap dedup can hand back a node `fold_proven_gates` rewrote in place.
#
# TWO ANCHORS THAT MUST EACH MATCH EXACTLY ONCE. `pick_terminal`'s tier-3 adapter call
# line is BYTE-IDENTICAL to `pick_terminal_dep_bearing`'s tier-2 one, indentation
# included, so a `/g` on the bare line instruments the general picker too and inflates
# the tier-2 count by two orders of magnitude. `negative_control.sh` refuses a
# substitution matching NOTHING; it does not refuse one matching TWICE. The tier-2
# anchor therefore carries its following `panic!`.
TIER1_ANCHOR = (
    "        not_excluded(&e) && is_dep_bearing_source(m, e)\n"
    "    }) {\n        return node;\n    }"
)
TIER2_ANCHOR = (
    "    if let Some((src_node, src_width, src_deps)) = source {\n"
    "        let adapted = make_width_adapter(m, pool, src_node, src_width, src_deps, width);"
)
TIER_TAG = "PTDB_TIER"

# The lanes. The flat one is this census's own corpus; `deep-hierarchy` is the lane
# `0125`'s honest limits recorded as UNMEASURED, and it is where tier 2 actually lives.
TIER_LANES = (("flat / default knobs", (), 200), ("deep-hierarchy", ("--profile", "deep-hierarchy"), 120))


def _tier_expr() -> str:
    t1 = (
        '        not_excluded(\\&e) \\&\\& is_dep_bearing_source(m, e)\\n'
        '    }) {\\n'
        '        eprintln!("' + TIER_TAG + ' 1 {}", matches!(m.nodes[node as usize], Node::Constant { .. }));\\n'
        '        return node;\\n    }'
    )
    t2 = (
        '    if let Some((src_node, src_width, src_deps)) = source {\\n'
        '        let adapted = make_width_adapter(m, pool, src_node, src_width, src_deps, width);\\n'
        '        eprintln!("' + TIER_TAG + ' 2 {}", matches!(m.nodes[adapted as usize], Node::Constant { .. }));'
    )
    return rf"s/\Q{TIER1_ANCHOR}\E/{t1}/g + s/\Q{TIER2_ANCHOR}\E/{t2}/g"


def tier_split() -> dict:
    """WHICH TIER returns what, reconciled against the caller's own count.

    **The reconciliation is the point.** A first run of this probe reported `tier 1 = 0`
    and would have been published; it was caught only because `21 + 7` had to equal the
    28 calls the repair's own probe counts. So the floor is not *"did the probe print
    something"* — that passed — it is *"do the two independent instruments agree on the
    denominator"*, which is `CLAIM_VERIFICATION.md`'s re-derive leg made mechanical.
    """
    src = (ROOT / TERMINALS_RS).read_text(encoding="utf-8")
    for name, anchor in (("tier 1", TIER1_ANCHOR), ("tier 2", TIER2_ANCHOR)):
        if src.count(anchor) != 1:
            raise ProbeError(
                f"the {name} anchor matches {src.count(anchor)} time(s), not 1 — a /g "
                "would instrument the wrong function and publish an inflated count"
            )
    applied: list[str] = []
    for subject, expr in ((TERMINALS_RS, _tier_expr()), (MODULE_RS, _call_rate_expr())):
        res = _run([str(NEGATIVE_CONTROL), "apply", subject, expr])
        if res.returncode != 0:
            for done in reversed(applied):
                _run([str(NEGATIVE_CONTROL), "restore", done])
            raise ProbeError(
                f"apply failed on {subject} (exit {res.returncode}) — the tier split did "
                f"not run: {res.stderr.strip()[:300]}"
            )
        applied.append(subject)
    try:
        mutated = (ROOT / TERMINALS_RS).read_text(encoding="utf-8")
        for tier in ("1", "2"):
            if mutated.count(f"{TIER_TAG} {tier} ") != 1:
                raise ProbeError(f"the tier-{tier} probe did not land in the mutated source")
        build = _run(["cargo", "build", "--release"])
        if build.returncode != 0:
            raise ProbeError(f"the probed tree does not build: {build.stderr.strip()[-400:]}")
        out: dict[str, dict] = {}
        for label, extra, n in TIER_LANES:
            t = {"tier1": 0, "tier2": 0, "tier1_const": 0, "tier2_const": 0, "repair_calls": 0}
            for seed in range(1, n + 1):
                res = _run_binary(["--seed", str(seed), "--count", "1", *extra],
                                  f"the probed anvil at seed {seed} ({label})")
                for line in res.stderr.splitlines():
                    if line.startswith(TIER_TAG):
                        _, tier, is_const = line.split()
                        t[f"tier{tier}"] += 1
                        t[f"tier{tier}_const"] += is_const == "true"
                    elif line.startswith(CALL_PROBE_TAG):
                        t["repair_calls"] += 1
            total = t["tier1"] + t["tier2"]
            if total == 0:
                raise ProbeError(f"{label}: the picker was never called — the probe did not land")
            # THE RECONCILIATION. Every picker call exits through one of the two tiers or
            # panics, so the tiers must ACCOUNT FOR every call the repair makes. On the
            # flat lane `.2` measured every call as the repair's, so equality is required;
            # elsewhere the construction-time callers make it a lower bound.
            if t["repair_calls"] > total:
                raise ProbeError(
                    f"{label}: the repair made {t['repair_calls']} call(s) but the tiers "
                    f"account for {total} — the split is missing returns, so no tier "
                    "figure may be published"
                )
            if not extra and t["repair_calls"] != total:
                raise ProbeError(
                    f"{label}: {t['repair_calls']} repair call(s) against {total} tier "
                    "return(s); on this lane every call is the repair's, so they must be "
                    "equal (this is the check that caught a published tier 1 = 0)"
                )
            t["seeds"] = n
            out[label] = t
        return out
    finally:
        for subject in reversed(applied):
            restore = _run([str(NEGATIVE_CONTROL), "restore", subject])
            if restore.returncode != 0:
                print(f"constant-output-root: RESTORE FAILED for {subject}: "
                      f"{restore.stderr.strip()[:300]}", file=sys.stderr)
        rebuild = _run(["cargo", "build", "--release"])
        if rebuild.returncode != 0:
            print("constant-output-root: rebuild after restore FAILED — "
                  f"{BINARY.relative_to(ROOT)} is now the MUTATED binary", file=sys.stderr)


def attribute(seeds: range) -> dict:
    """Re-measure with the whole treatment taken back out.

    The negative control on the landed fix: if the constant-driven ports do not come
    back, the repair is not what is holding them at zero and the baseline is being
    credited to the wrong mechanism.

    **TWO subjects, not one, and that is forced rather than thorough.** `0125` adopted
    option (i) *with* option (vi) as its floor, so "the treatment" is both. With only
    the predicate removed the floor fires and the generator aborts — measured, and
    reported by `floor_fires()` above — which leaves no artifact to count. Reverts
    both, then rebuilds.
    """
    applied: list[str] = []
    for subject, expr in ((TERMINALS_RS, _without_node_truth_expr()),
                          (MODULE_RS, _without_result_floor_expr())):
        res = _run([str(NEGATIVE_CONTROL), "apply", subject, expr])
        if res.returncode != 0:
            for done in reversed(applied):
                _run([str(NEGATIVE_CONTROL), "restore", done])
            raise ProbeError(
                f"apply failed on {subject} (exit {res.returncode}) — the attribution "
                f"experiment did not run, so nothing is attributed: "
                f"{res.stderr.strip()[:300]}"
            )
        applied.append(subject)
    try:
        build = _run(["cargo", "build", "--release"])
        if build.returncode != 0:
            raise ProbeError(
                f"the mutated tree does not build (exit {build.returncode}): "
                f"{build.stderr.strip()[-400:]}"
            )
        return sweep(seeds)
    finally:
        for subject in reversed(applied):
            restore = _run([str(NEGATIVE_CONTROL), "restore", subject])
            if restore.returncode != 0:
                print(f"constant-output-root: RESTORE FAILED for {subject}: "
                      f"{restore.stderr.strip()[:300]}", file=sys.stderr)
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

    # S7 — the mutation target exists verbatim AND exactly once, so `apply` can
    # neither silently no-op (the exit-9 class `negative_control.sh` exists for) nor
    # take out more than the one predicate it is aimed at.
    src = (ROOT / TERMINALS_RS).read_text(encoding="utf-8")
    row("S7 the negative-control mutation has exactly one verbatim target",
        src.count(NODE_TRUTH_CLAUSE) == 1, f"{src.count(NODE_TRUTH_CLAUSE)} occurrence(s)")

    # S15 — ONE PREDICATE, NOT TWO. `0125` ruled that every pre-check guarding a
    # `pick_terminal_dep_bearing` call must ask the same question the picker asks; a
    # guard left on the raw record could pass where the narrowed picker finds nothing,
    # turning a silent defect into the picker's panic. A surviving `deps.is_empty()`
    # guard in the hierarchy builder is exactly that divergence, so it fails HERE
    # rather than in a rare abort.
    hierarchy = (ROOT / "src" / "gen" / "hierarchy.rs").read_text(encoding="utf-8")
    stragglers = hierarchy.count("deps.is_empty()")
    row("S15 no hierarchy guard still tests the pool record instead of the node",
        stragglers == 0 and hierarchy.count("cone::pool_has_dep_bearing_source(") == 8,
        f"{stragglers} raw guard(s), "
        f"{hierarchy.count('cone::pool_has_dep_bearing_source(')} shared guard(s)")

    # S8 — the repair this census is about is still called, and still default-on.
    module_rs = (ROOT / "src" / "gen" / "module.rs").read_text(encoding="utf-8")
    row("S8 repair_constant_output_roots is still called by finalize",
        "repair_constant_output_roots(g, m, pool)" in module_rs)
    calls = module_rs.count(CALL_SITE.strip())
    row("S8b the call-rate probe has exactly one initial picker target",
        calls == 1, f"{calls} matching lines")

    # S17 — the floor's own mutation target is verbatim and unique, so the two-subject
    # attribution cannot half-apply and report a number from a tree that still has half
    # the treatment in it.
    row("S17 the result-floor mutation has exactly one verbatim target",
        module_rs.count(RESULT_FLOOR) == 1, f"{module_rs.count(RESULT_FLOOR)} occurrence(s)")

    # S16 — the RESULT-SIDE FLOOR (`0125` option (vi)) is present, and it is a hard
    # `assert!` rather than a `debug_assert!`: every run this census makes is
    # `--release`, where a `debug_assert!` compiles away — so the floor would be
    # absent in exactly the regime the defect was measured in.
    floor = "!matches!(m.nodes[replacement as usize], Node::Constant { .. })"
    row("S16 the repair asserts its own result, in release builds",
        floor in module_rs and f"debug_assert!(\n            {floor}" not in module_rs,
        "present" if floor in module_rs else "ABSENT")

    # S9 — the writer set is DERIVED from the source: every production in-place node
    # rewrite must be a named candidate, or the attribution is over the wrong set.
    compact = (ROOT / COMPACT_RS).read_text(encoding="utf-8")
    in_place = compact.count("m.nodes[node_id as usize] = Node::Constant")
    row("S9 every in-place constant rewrite in compact.rs has a named candidate",
        in_place == len(CONSTANT_IZERS),
        f"{in_place} rewrite(s), {len(CONSTANT_IZERS)} candidate(s)")
    row("S10 each candidate has a verbatim disable target",
        all(f"pub fn {c}(m: &mut Module) -> u32 {{" in compact for c in CONSTANT_IZERS))

    # S11 — the guarantee probe's anchor is verbatim AND unique: a wrapper inserted at
    # the wrong signature would measure the post-construction sibling instead, which
    # reads the node by construction and would report a comfortable zero.
    row("S11 the guarantee probe has exactly one verbatim target",
        src.count(PTDB_SIG) == 1, f"{src.count(PTDB_SIG)} occurrence(s)")

    # S12 — the two pool probe points exist verbatim and are DISTINCT: reading the pool
    # twice at the same place would report the cleanup passes' own writes as
    # construction's, which is the exact confusion this mode exists to resolve.
    row("S12 both pool probe points are verbatim and distinct",
        module_rs.count(FINALIZE_HEAD) == 1
        and module_rs.count(REPAIR_INVOCATION) == 1
        and FINALIZE_HEAD != REPAIR_INVOCATION,
        f"{module_rs.count(FINALIZE_HEAD)} / {module_rs.count(REPAIR_INVOCATION)}")

    # S14 — the short-circuit set is DERIVED from intern.rs: every `return (x, is_new);`
    # inside `intern_gate` must be a named candidate, so an attribution over a stale set
    # fails here rather than in the report.
    intern = (ROOT / INTERN_RS).read_text(encoding="utf-8")
    head = intern[intern.index("pub fn intern_gate("):]
    body = head[: head.index("\n    pub fn ")] if "\n    pub fn " in head else head
    early = [l for l in body.splitlines() if l.startswith("                return (")]
    # A short-circuit returning a LITERAL `false` for `is_new` can never reach a
    # `pool.add`, because every one in the generator is guarded by `if is_new` — so the
    # dedup-reuse path is excluded BY ITS RETURN VALUE rather than by being overlooked.
    reachable = [l for l in early if not l.endswith(", false);")]
    row("S14 every intern_gate short-circuit that can reach a pool.add is a named candidate",
        len(reachable) == len(INTERN_SHORT_CIRCUITS)
        and all(_intern_return_line(v) in intern for _, v in INTERN_SHORT_CIRCUITS),
        f"{len(early)} short-circuit return(s), {len(reachable)} that can be is_new, "
        f"{len(INTERN_SHORT_CIRCUITS)} candidate(s)")

    # S13 — the pre-cleanup probe really is BEFORE the first in-place constant rewrite.
    # A probe that drifted below `fold_proven_gates` would attribute that pass's writes
    # to construction, and the number would look the same either way.
    row("S13 the pre-cleanup probe precedes the first in-place rewrite",
        module_rs.index(FINALIZE_HEAD) < module_rs.index("fold_proven_gates(m)")
        < module_rs.index(REPAIR_INVOCATION))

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
                    help="re-measure with the whole treatment taken back out — the "
                         "negative control on the landed fix (reverted after)")
    ap.add_argument("--tier-split", action="store_true",
                    help="which TIER of the picker returns what, reconciled against the "
                         "caller's own count, over both lanes (probe, reverted after)")
    ap.add_argument("--floor-fires", action="store_true",
                    help="does the repair's result-side assertion fire when the "
                         "predicate alone is re-broken? (reverted after)")
    ap.add_argument("--attribute-writers", action="store_true",
                    help="leave-one-active over the in-place constant-izers (reverted after)")
    ap.add_argument("--call-rate", action="store_true",
                    help="per-call exposure at the repair's call site (probe, reverted after)")
    ap.add_argument("--attribute-construction", action="store_true",
                    help="which intern_gate short-circuit contaminates the pool during "
                         "CONSTRUCTION (probe, reverted after)")
    ap.add_argument("--guarantee-exposure", action="store_true",
                    help="does pick_terminal_dep_bearing return a Constant during "
                         "CONSTRUCTION too? (probe, reverted after)")
    ap.add_argument("--json", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    try:
        seeds = range(args.seed_start, args.seed_start + args.seeds)
        out = {"baseline": sweep(seeds)}
        if args.tier_split:
            out["tier_split"] = tier_split()
        if args.floor_fires:
            out["floor_fires"] = floor_fires(seeds)
        if args.attribute:
            out["without_node_truth"] = attribute(seeds)
        if args.attribute_writers:
            out.update(attribute_writers(seeds))
        if args.call_rate:
            out["call_rate"] = call_rate(seeds)
        if args.guarantee_exposure:
            out["guarantee_exposure"] = guarantee_exposure(seeds)
        if args.attribute_construction:
            out["attribute_construction"] = attribute_construction(seeds)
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
            print(f"call rate: {c['stale']} of {c['calls']} initial repair picks were "
                  f"Node::Constant, across {c['modules_calling']} of "
                  f"{c['modules']} module(s) where the repair fired at all")
        if "guarantee_exposure" in out:
            e = out["guarantee_exposure"]
            print(f"\nthe INDEX, over {e['modules']} module(s) — a pool entry that is a "
                  f"Node::Constant with a non-empty DepSet:")
            print(f"    as CONSTRUCTION left it:  {e['pool_pre_contaminated']} of "
                  f"{e['pool_pre_entries']} entries, in {e['pool_pre_modules']} module(s)")
            print(f"    where the REPAIR reads it: {e['pool_post_contaminated']} of "
                  f"{e['pool_post_entries']} entries, in {e['pool_post_modules']} module(s)")
            print("the READER — pick_terminal_dep_bearing returning a Node::Constant:")
            print(f"    all call sites:                {e['constant_returns']} of "
                  f"{e['calls']}")
            print(f"    post-construction (the repair): {e['repair_constant_returns']} "
                  f"of {e['repair_calls']}")
            print(f"    construction:                   "
                  f"{e['construction_constant_returns']} of {e['construction_calls']}")
        if "attribute_construction" in out:
            a = out["attribute_construction"]
            print(f"\nconstruction-time writer, over {a['modules']} module(s) — an "
                  f"intern_gate short-circuit returning a Node::Constant under non-empty "
                  f"deps with is_new:")
            for callee, _ in INTERN_SHORT_CIRCUITS:
                print(f"    {callee:<22} {a['contaminating_returns'].get(callee, 0)} of "
                      f"{a['short_circuits_taken'].get(callee, 0)} short-circuit(s) taken")
            print("    (an UPPER BOUND on pool contamination: not every intern_gate "
                  "caller adds to the pool)")
        if "tier_split" in out:
            print("\ntier split — which tier returns, and does either return a Constant:")
            for label, t in out["tier_split"].items():
                print(f"    {label} ({t['seeds']} seeds): tier 1 {t['tier1']} "
                      f"({t['tier1_const']} const) + tier 2 {t['tier2']} "
                      f"({t['tier2_const']} const) = {t['tier1'] + t['tier2']}, "
                      f"repair calls {t['repair_calls']}")
            print("    (the tiers must ACCOUNT FOR every repair call, or nothing is "
                  "published — the floor that caught a wrong tier 1 = 0)")
        if "floor_fires" in out:
            f = out["floor_fires"]
            print(f"\nresult-side floor (0125 option (vi)), predicate removed and floor "
                  f"LEFT IN: fired at seed {f['seed']} after {f['scanned']} seed(s), in "
                  f"a --release build — so a debug_assert! would have been silent here.")
        if "without_node_truth" in out:
            render("with the whole treatment taken OUT",
                   out["without_node_truth"])
            base = out["baseline"]["constant_driven_ports"]
            treated = out["without_node_truth"]["constant_driven_ports"]
            print(f"\nconstant-driven output ports: {base} (landed) -> {treated} "
                  f"(treatment removed)")
            print("Reported as the measured pair, never as a verdict. The arm INVERTED "
                  "at POOL-INDEX-STALENESS.3: applying a landed repair proves nothing, "
                  "so the mutation now REMOVES it (`DOCTRINE_ENFORCEMENT.md` §9).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
