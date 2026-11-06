#!/usr/bin/env python3
"""How much of "zero orphan gates" is construction, and how much is the sweep after it.

`RULE-18-COMPACTION.1`. `orphans=0` is read after `compact_node_ids`, a reachability sweep, so it
cannot say what construction produced. `finalize_generated_module` reports the stage counts on its
`module finalized` trace line, and this adds them up over a corpus.

THE BINARY'S LOG IS THE PRODUCER, read rather than recomputed, so this instrument holds no second
copy of what an orphan is. It reports two measures because they answer different questions:

  one-hop orphans   `count_orphan_gates`: a gate no node, flop input, output drive or instance
                    input holds. Rule 18's own predicate.
  gates removed     what the sweep deleted. A dead flop's input cone counts here and not above,
                    because `flop.d` holds it, so this is usually the larger number.

The two are not nested. Nothing here says which gates were dead for which reason; that takes
attribution, which is `RULE-18-COMPACTION.2`'s job.

Raising a knob draws from the random stream, so two runs with different `--pass-arg` values are
different designs. Compare rates, never counts.

`--attribute` SAYS WHY, BY MECHANISM. It builds a patched copy in a throwaway worktree, so the live
tree is never touched, where every site that declines to use a gate it was handed records that
gate's id. Entering finalization, each orphan takes the label of the FIRST mechanism that declined
it, and a gate no mechanism declined stays `unexplained`, because forcing it into a bucket would
hide the one case worth finding. A rollback reusing an id clears its label. The labels are a first
cause, so a gate declined by one site and read elsewhere until later still carries that site. Every
patch anchor must match exactly once or the run stops at exit 2: a probe that silently failed to
apply would report zero orphans explained.

`--without-sweep` ASKS WHETHER THE SWEEP IS A VALIDITY REPAIR. It builds a copy with
`compact_node_ids` off and has Verilator and Yosys read each module. It stops at exit 2 if no orphan
survives, because that would mean the sweep was never removed and the answer is about nothing.

NOT A GATE: it builds a binary and shells out. Exit `0` measured, `2` refused or a floor tripped.
A zero is a result only with a live denominator, so an empty corpus or a line missing a field is a
floor. Deterministic for fixed arguments. Paths are repository-relative.
"""

from __future__ import annotations

import argparse
import collections
import json
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BINARY = os.path.join(ROOT, "target", "release", "anvil")
DEADLINE_SECONDS = 300
MARKER = "module finalized"
FIELDS = ("nodes", "flops", "orphans", "compacted", "orphans_at_entry", "orphans_before_compact",
          "gates_at_entry", "gates_before_compact", "gates_after_compact", "flops_before_compact")
FIELD = re.compile(r"\b([a-z_]+)=(\d+)\b")


ATTRIBUTE_ROOT = os.path.join(ROOT, ".cache", "scratch", "orphan-sweep-attribute")
WORKTREE = os.path.join(ATTRIBUTE_ROOT, "worktree")
ATTRIBUTE_TARGET = os.path.join(ATTRIBUTE_ROOT, "target")
ORPHAN_LINE = re.compile(r"^ORPHANWHY (\S+) op=(\w+)")

# Each patch is (file, anchor, replacement). The anchor must match exactly once.
_RECORDER = '''
pub static DECLINED: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<NodeId, &'static str>>,
> = std::sync::LazyLock::new(Default::default);
pub fn declined(id: NodeId, why: &'static str) {
    DECLINED.lock().unwrap().entry(id).or_insert(why);
}
'''
PATCHES = [
    ("src/ir/intern.rs",
     "            if let Some((flat_id, is_new)) = self.flatten_associative(op, &mut operands, width)",
     "            let before = operands.clone();\n"
     "            let flat = self.flatten_associative(op, &mut operands, width);\n"
     "            for b in &before { if flat.is_some() || !operands.contains(b) {"
     " declined(*b, \"associative-flatten\"); } }\n"
     "            if let Some((flat_id, is_new)) = flat"),
    ("src/ir/intern.rs",
     "            if let Some((folded_id, is_new)) = self.fold_constants(op, &mut operands, width)",
     "            let before = operands.clone();\n"
     "            let fold = self.fold_constants(op, &mut operands, width);\n"
     "            for b in &before { if fold.is_some() || !operands.contains(b) {"
     " declined(*b, \"constant-fold\"); } }\n"
     "            if let Some((folded_id, is_new)) = fold"),
    ("src/ir/intern.rs",
     "            if let Some((rewritten_id, is_new)) = self.apply_peephole(op, &operands, width)",
     "            let peep = self.apply_peephole(op, &operands, width);\n"
     "            if peep.is_some() { for b in &operands { declined(*b, \"peephole\"); } }\n"
     "            if let Some((rewritten_id, is_new)) = peep"),
    ("src/gen/cone/primitives.rs",
     "    if let Some(value) = obvious_unsigned_compare_result(m, op, lhs, rhs) {\n"
     "        return make_constant(m, pool, 1, value);\n"
     "    }\n"
     "    let deps = DepSet::union(&[&node_deps(m, lhs), &node_deps(m, rhs)]);\n"
     "    let (node_id, is_new) = m.intern_gate(op, vec![lhs, rhs], 1, deps.clone());",
     "    if let Some(value) = obvious_unsigned_compare_result(m, op, lhs, rhs) {\n"
     "        crate::ir::intern::declined(lhs, \"proved-comparison\");\n"
     "        crate::ir::intern::declined(rhs, \"proved-comparison\");\n"
     "        return make_constant(m, pool, 1, value);\n"
     "    }\n"
     "    let deps = DepSet::union(&[&node_deps(m, lhs), &node_deps(m, rhs)]);\n"
     "    let (node_id, is_new) = m.intern_gate(op, vec![lhs, rhs], 1, deps.clone());"),
    ("src/gen/cone/primitives.rs",
     "    if a == b && m.mux_arm_duplication_rate <= 0.0 {\n        return a;\n    }",
     "    if a == b && m.mux_arm_duplication_rate <= 0.0 {\n"
     "        crate::ir::intern::declined(sel, \"equal-mux-arms\");\n        return a;\n    }"),
    ("src/gen/cone.rs",
     "                if violates_anti_collapse(gf.op, &operands, m) {\n"
     "                    // Fallback must have",
     "                if violates_anti_collapse(gf.op, &operands, m) {\n"
     "                    for o in &operands { crate::ir::intern::declined(*o, \"frame-fallback\"); }\n"
     "                    // Fallback must have"),
    ("src/gen/module.rs",
     "pub(super) fn finalize_generated_module(g: &mut Generator, m: &mut Module, pool: &mut SignalPool) {\n",
     "pub(super) fn finalize_generated_module(g: &mut Generator, m: &mut Module, pool: &mut SignalPool) {\n"
     "    {\n"
     "        let mut used = vec![false; m.nodes.len()];\n"
     "        for n in &m.nodes { if let crate::ir::Node::Gate { operands, .. } = n {"
     " for &o in operands { used[o as usize] = true; } } }\n"
     "        for f in &m.flops { if let Some(d) = f.d { used[d as usize] = true; } }\n"
     "        for (_, r) in &m.drives { used[*r as usize] = true; }\n"
     "        for i in &m.instances { for (_, n) in &i.inputs { used[*n as usize] = true; } }\n"
     "        let declined = crate::ir::intern::DECLINED.lock().unwrap();\n"
     "        for (i, n) in m.nodes.iter().enumerate() {\n"
     "            if let (crate::ir::Node::Gate { op, .. }, false) = (n, used[i]) {\n"
     "                let why = declined.get(&(i as crate::ir::NodeId)).copied()"
     ".unwrap_or(\"unexplained\");\n"
     "                eprintln!(\"ORPHANWHY {why} op={op:?}\");\n"
     "            }\n"
     "        }\n"
     "    }\n"),
]
SWEEP_FILE = "src/gen/module.rs"
SWEEP_CALL = "    let compacted = crate::ir::compact::compact_node_ids(m);\n"
SWEEP_OFF = "    let compacted = 0u32;\n"
# Rollback hands an id to a different gate, so a fresh gate clears any label on its id.
CLEAR_ANCHOR = "self.nodes.push(Node::Gate {"
CLEAR_LINE = "DECLINED.lock().unwrap().remove(&(self.nodes.len() as NodeId));\n"
CLEAR_MINIMUM = 2


class Floor(Exception):
    """A condition under which the run's numbers would mean nothing."""


def parse_finalized_lines(text: str) -> list[dict[str, int]]:
    """One dict per `module finalized` line. A line missing a field is a floor, never a zero."""
    rows = []
    for line in text.splitlines():
        if MARKER not in line:
            continue
        found = {k: int(v) for k, v in FIELD.findall(line)}
        missing = [f for f in FIELDS if f not in found]
        if missing:
            raise Floor(f"a finalized line carries no {missing}: {line[:160]}")
        rows.append({f: found[f] for f in FIELDS})
    return rows


def summarize(rows: list[dict[str, int]]) -> dict[str, float]:
    """Totals plus the module-count partitions. Floors on anything that cannot be a measurement."""
    if not rows:
        raise Floor("no module was measured")
    total = {f: sum(r[f] for r in rows) for f in FIELDS}
    if total["gates_at_entry"] == 0 or total["gates_before_compact"] == 0:
        raise Floor("no gates were counted, so every share below would be vacuous")
    removed = total["gates_before_compact"] - total["gates_after_compact"]
    if removed < 0:
        raise Floor(f"the sweep added {-removed} gates, which it cannot do")
    if removed > total["compacted"]:
        raise Floor(f"{removed} gates removed but only {total['compacted']} nodes compacted")
    return {
        **total,
        "modules": len(rows),
        "gates_removed": removed,
        "non_gates_removed": total["compacted"] - removed,
        "flops_after_compact": total["flops"],
        "flops_removed": total["flops_before_compact"] - total["flops"],
        "modules_with_orphans_at_entry": sum(r["orphans_at_entry"] > 0 for r in rows),
        "modules_with_gates_removed": sum(
            r["gates_before_compact"] > r["gates_after_compact"] for r in rows),
        "modules_with_orphans_after": sum(r["orphans"] > 0 for r in rows),
        "worst_orphans_at_entry": max(r["orphans_at_entry"] for r in rows),
    }


def pct(part: float, whole: float) -> str:
    return f"{100 * part / whole:.1f} %" if whole else "n/a"


def report(s: dict[str, float], title: str) -> None:
    print(f"orphan-sweep-census: {title}")
    print(f"  modules measured                     {s['modules']}")
    print("\n  ONE-HOP ORPHANS (Rule 18's own predicate)")
    print(f"    entering finalization              {s['orphans_at_entry']:>7} of "
          f"{s['gates_at_entry']} gates  {pct(s['orphans_at_entry'], s['gates_at_entry'])}"
          f"   in {s['modules_with_orphans_at_entry']} of {s['modules']} modules"
          f"   worst module {s['worst_orphans_at_entry']}")
    print(f"    just before the sweep              {s['orphans_before_compact']:>7} of "
          f"{s['gates_before_compact']} gates  "
          f"{pct(s['orphans_before_compact'], s['gates_before_compact'])}")
    print(f"    after the sweep                    {s['orphans']:>7}"
          f"   in {s['modules_with_orphans_after']} of {s['modules']} modules")
    print("\n  WHAT THE SWEEP REMOVED")
    print(f"    gates                              {s['gates_removed']:>7} of "
          f"{s['gates_before_compact']}  {pct(s['gates_removed'], s['gates_before_compact'])}"
          f"   in {s['modules_with_gates_removed']} of {s['modules']} modules")
    print(f"    other nodes                        {s['non_gates_removed']:>7}")
    print(f"    flops                              {s['flops_removed']:>7} of "
          f"{s['flops_before_compact']}  {pct(s['flops_removed'], s['flops_before_compact'])}")
    print(f"\n  gates left in the finished modules   {s['gates_after_compact']:>7}")


def build() -> None:
    proc = subprocess.run(["cargo", "build", "--release", "--bin", "anvil", "--quiet"], cwd=ROOT,
                          capture_output=True, text=True, timeout=1800)
    if proc.returncode:
        raise Floor(f"the build failed: {proc.stderr[-400:]}")


def run_seed(seed: int, extra: list[str], binary: str = BINARY) -> str:
    try:
        proc = subprocess.run([binary, "--seed", str(seed), "--trace", "medium", *extra], cwd=ROOT,
                              capture_output=True, text=True, timeout=DEADLINE_SECONDS)
    except subprocess.TimeoutExpired as exc:
        raise Floor(f"seed {seed} passed the {DEADLINE_SECONDS} s deadline") from exc
    if proc.returncode:
        raise Floor(f"seed {seed} exited {proc.returncode}: {proc.stderr[-300:]}")
    return proc.stderr


def apply_patches(root: str) -> None:
    """Apply every probe patch under `root`. An anchor that moved stops the run."""
    for rel, anchor, replacement in PATCHES:
        path = os.path.join(root, rel)
        with open(path, encoding="utf-8") as fh:
            text = fh.read()
        if text.count(anchor) != 1:
            raise Floor(f"probe anchor matched {text.count(anchor)} times in {rel}, wanted 1: "
                        f"{anchor[:70]!r}")
        with open(path, "w", encoding="utf-8") as fh:
            fh.write(text.replace(anchor, replacement))
    path = os.path.join(root, "src/ir/intern.rs")
    with open(path, encoding="utf-8") as fh:
        text = fh.read()
    if text.count(CLEAR_ANCHOR) < CLEAR_MINIMUM:
        raise Floor(f"found {text.count(CLEAR_ANCHOR)} gate pushes in intern.rs, wanted at least "
                    f"{CLEAR_MINIMUM}")
    text = re.sub(r"^( *)" + re.escape(CLEAR_ANCHOR),
                  lambda m: m.group(1) + CLEAR_LINE + m.group(1) + CLEAR_ANCHOR,
                  text, flags=re.M)
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(text + _RECORDER)


def tally_orphan_lines(text: str, why: collections.Counter, ops: dict) -> None:
    for line in text.splitlines():
        match = ORPHAN_LINE.match(line)
        if match:
            why[match.group(1)] += 1
            ops[match.group(1)][match.group(2)] += 1


def remove_worktree() -> None:
    subprocess.run(["git", "worktree", "remove", "--force", WORKTREE], cwd=ROOT,
                   capture_output=True)
    shutil.rmtree(WORKTREE, ignore_errors=True)
    subprocess.run(["git", "worktree", "prune"], cwd=ROOT, capture_output=True)


def build_patched(patch) -> str:
    """Build a patched copy in a fresh worktree and return its binary. The caller removes it."""
    os.makedirs(ATTRIBUTE_ROOT, exist_ok=True)
    remove_worktree()
    added = subprocess.run(["git", "worktree", "add", "--detach", WORKTREE, "HEAD"], cwd=ROOT,
                           capture_output=True, text=True)
    if added.returncode:
        raise Floor(f"could not add the worktree: {added.stderr[-300:]}")
    patch(WORKTREE)
    built = subprocess.run(["cargo", "build", "--quiet", "--bin", "anvil"], cwd=WORKTREE,
                           capture_output=True, text=True, timeout=1800,
                           env={**os.environ, "CARGO_TARGET_DIR": ATTRIBUTE_TARGET})
    if built.returncode:
        raise Floor(f"the probe did not build: {built.stderr[-500:]}")
    return os.path.join(ATTRIBUTE_TARGET, "debug", "anvil")


def patch_out_sweep(root: str) -> None:
    path = os.path.join(root, SWEEP_FILE)
    with open(path, encoding="utf-8") as fh:
        text = fh.read()
    if text.count(SWEEP_CALL) != 1:
        raise Floor(f"the sweep call matched {text.count(SWEEP_CALL)} times, wanted 1")
    with open(path, "w", encoding="utf-8") as fh:
        fh.write(text.replace(SWEEP_CALL, SWEEP_OFF))


def without_sweep(first: int, last: int, extra: list[str], title: str, as_json: bool) -> int:
    """Is the sweep needed for validity? Generate with it off and ask the tools."""
    for tool in ("verilator", "yosys"):
        if shutil.which(tool) is None:
            raise Floor(f"{tool} is not installed, and this mode's whole question needs it")
    scratch = os.path.join(ATTRIBUTE_ROOT, "without-sweep")
    shutil.rmtree(scratch, ignore_errors=True)
    os.makedirs(scratch)
    generated = verilator_rejects = yosys_rejects = gates = orphans = 0
    try:
        binary = build_patched(patch_out_sweep)
        for seed in range(first, last + 1):
            proc = subprocess.run([binary, "--seed", str(seed), "--trace", "medium", *extra],
                                  cwd=ROOT, capture_output=True, text=True,
                                  timeout=DEADLINE_SECONDS)
            if proc.returncode:
                continue
            rows = parse_finalized_lines(proc.stderr)
            gates += sum(r["gates_after_compact"] for r in rows)
            orphans += sum(r["orphans"] for r in rows)
            generated += 1
            design = os.path.join(scratch, f"seed_{seed}.sv")
            with open(design, "w", encoding="utf-8") as fh:
                fh.write(proc.stdout)
            verilator = subprocess.run(["verilator", "--lint-only", "-Wno-fatal", "--quiet", design],
                                       capture_output=True, timeout=DEADLINE_SECONDS)
            verilator_rejects += verilator.returncode != 0
            yosys = subprocess.run(["yosys", "-q", "-p",
                                    f"read_verilog -sv {design}; hierarchy -auto-top; proc"],
                                   capture_output=True, timeout=DEADLINE_SECONDS)
            yosys_rejects += yosys.returncode != 0
    finally:
        remove_worktree()
    seeds = last - first + 1
    if generated == 0 or gates == 0:
        raise Floor("nothing was generated, so a zero below would mean nothing")
    if orphans == 0:
        raise Floor("no orphans survived with the sweep off, so the sweep was not actually removed")
    result = {"corpus": title, "seeds": seeds, "generated": generated,
              "verilator_rejects": verilator_rejects, "yosys_rejects": yosys_rejects,
              "gates": gates, "orphans_left_in": orphans}
    if as_json:
        print(json.dumps(result, indent=2))
        return 0
    print(f"orphan-sweep-census --without-sweep: {title}")
    print(f"  generated                {generated} of {seeds}")
    print(f"  verilator rejects        {verilator_rejects} of {generated}")
    print(f"  yosys rejects            {yosys_rejects} of {generated}")
    print(f"  orphans left in          {orphans} of {gates} gates")
    return 0


def attribute(first: int, last: int, extra: list[str], title: str, as_json: bool) -> int:
    """Build the probe in a throwaway worktree and report the partition."""
    try:
        binary = build_patched(apply_patches)
        why: collections.Counter = collections.Counter()
        ops: dict = collections.defaultdict(collections.Counter)
        rows: list[dict[str, int]] = []
        for seed in range(first, last + 1):
            text = run_seed(seed, extra, binary)
            tally_orphan_lines(text, why, ops)
            rows += parse_finalized_lines(text)
        summary = summarize(rows)
        total = sum(why.values())
        if total != summary["orphans_at_entry"]:
            raise Floor(f"the probe labelled {total} orphans but the trace line counts "
                        f"{summary['orphans_at_entry']}: the partition does not reconcile")
    finally:
        remove_worktree()
    if as_json:
        print(json.dumps({"corpus": title, "orphans_at_entry": total,
                          "gates_at_entry": summary["gates_at_entry"], "by_mechanism": dict(why),
                          "by_mechanism_and_op": {k: dict(v) for k, v in ops.items()}}, indent=2))
        return 0
    print(f"orphan-sweep-census --attribute: {title}")
    print(f"  orphans entering finalization {total} of {summary['gates_at_entry']} gates "
          f"({pct(total, summary['gates_at_entry'])}), first mechanism to decline each")
    for name, count in why.most_common():
        top = ", ".join(f"{op} {n}" for op, n in ops[name].most_common(4))
        print(f"  {count:>7}  {pct(count, total):>7}  {name:<22} {top}")
    return 0


def self_test() -> int:
    """Rung R1: constructed lines, with no build and no binary."""
    failures = 0

    def check(label: str, ok: bool) -> None:
        nonlocal failures
        print(f"{'PASS' if ok else 'FAIL'}  {label}")
        failures += 0 if ok else 1

    def line(**over: int) -> str:
        base = {"nodes": 90, "flops": 3, "orphans": 0, "compacted": 12, "orphans_at_entry": 4,
                "orphans_before_compact": 5, "gates_at_entry": 80, "gates_before_compact": 70,
                "gates_after_compact": 60, "flops_before_compact": 4}
        base.update(over)
        return "INFO x: ✅ module finalized " + " ".join(f"{k}={v}" for k, v in base.items())

    rows = parse_finalized_lines("noise\n" + line() + "\nmore noise\n" + line(orphans_at_entry=0))
    check("S1 only finalized lines are read", len(rows) == 2)
    s = summarize(rows)
    check("S2 totals add up", s["orphans_at_entry"] == 4 and s["gates_at_entry"] == 160)
    check("S3 gates removed is before minus after", s["gates_removed"] == 20)
    check("S4 the non-gate share is what the node count leaves", s["non_gates_removed"] == 4)
    check("S5 flops removed comes from the two flop counts", s["flops_removed"] == 2)
    check("S6 a module with no entry orphans is not counted as having them",
          s["modules_with_orphans_at_entry"] == 1)

    def floors(text: str) -> bool:
        try:
            summarize(parse_finalized_lines(text))
        except Floor:
            return True
        return False

    check("S7 an empty corpus is a floor, not a zero", floors("nothing relevant\n"))
    check("S8 a line missing a field is a floor",
          floors(line().replace("gates_at_entry=80", "")))
    check("S9 no gates at all is a floor",
          floors(line(gates_at_entry=0, gates_before_compact=0, gates_after_compact=0, compacted=0)))
    check("S10 a sweep that adds gates is a floor", floors(line(gates_after_compact=99)))
    check("S11 more gates removed than nodes compacted is a floor", floors(line(compacted=1)))
    check("S12 a real line does not trip a floor", not floors(line()))
    check("S13 a field name is matched whole",
          parse_finalized_lines(line().replace(" orphans=0", " orphans=7"))[0]["orphans"] == 7)

    why: collections.Counter = collections.Counter()
    ops: dict = collections.defaultdict(collections.Counter)
    tally_orphan_lines("noise\nORPHANWHY peephole op=Not\nORPHANWHY peephole op=ForFold { kind: Xor }\n"
                       "ORPHANWHY unexplained op=Mux\n", why, ops)
    check("S14 the label tally counts each line and reads the op's first word",
          why == {"peephole": 2, "unexplained": 1} and ops["peephole"]["ForFold"] == 1)

    os.makedirs(os.path.join(ROOT, ".cache", "scratch"), exist_ok=True)
    fixture = os.path.join(ROOT, ".cache", "scratch", "orphan-sweep-selftest")
    shutil.rmtree(fixture, ignore_errors=True)
    for rel in {p[0] for p in PATCHES}:
        os.makedirs(os.path.dirname(os.path.join(fixture, rel)), exist_ok=True)
        with open(os.path.join(ROOT, rel), encoding="utf-8") as fh:
            body = fh.read()
        with open(os.path.join(fixture, rel), "w", encoding="utf-8") as fh:
            fh.write(body)
    try:
        apply_patches(fixture)
        with open(os.path.join(fixture, "src/ir/intern.rs"), encoding="utf-8") as fh:
            patched = fh.read()
        applied = "declined(*b, \"peephole\")" in patched and CLEAR_LINE in patched
    except Floor:
        applied = False
    check("S15 every probe anchor still matches the live source once", applied)

    with open(os.path.join(fixture, PATCHES[0][0]), "w", encoding="utf-8") as fh:
        fh.write("nothing to anchor on\n")
    try:
        apply_patches(fixture)
        refused = False
    except Floor:
        refused = True
    check("S16 an anchor that moved stops the run rather than reporting nothing", refused)
    shutil.rmtree(fixture, ignore_errors=True)

    with open(os.path.join(ROOT, SWEEP_FILE), encoding="utf-8") as fh:
        check("S17 the sweep call still matches the live source once",
              fh.read().count(SWEEP_CALL) == 1)

    print(f"orphan-sweep-census self-test: {17 - failures} of 17 rows passed")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("--seeds", type=int, default=40)
    parser.add_argument("--seed-start", type=int, default=1)
    parser.add_argument("--pass-arg", action="append", default=[], metavar="ARG",
                        help="forwarded to anvil, repeatable, e.g. "
                             "--pass-arg=--factorization-level --pass-arg=none")
    parser.add_argument("--attribute", action="store_true",
                        help="build a patched copy in a worktree and say which mechanism left each "
                             "orphan")
    parser.add_argument("--without-sweep", action="store_true",
                        help="build a copy with the sweep off and ask verilator and yosys whether "
                             "the output is still accepted")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()

    extra = args.pass_arg
    last = args.seed_start + args.seeds - 1
    title = f"seeds {args.seed_start}..{last}" + (f", {' '.join(extra)}" if extra else ", default knobs")
    try:
        if args.attribute:
            return attribute(args.seed_start, last, extra, title, args.json)
        if args.without_sweep:
            return without_sweep(args.seed_start, last, extra, title, args.json)
        build()
        rows: list[dict[str, int]] = []
        for seed in range(args.seed_start, last + 1):
            rows += parse_finalized_lines(run_seed(seed, extra))
        summary = summarize(rows)
    except Floor as exc:
        print(f"orphan-sweep-census: FLOOR: {exc}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps({"corpus": title, **summary}, indent=2))
    else:
        report(summary, title)
    return 0


if __name__ == "__main__":
    sys.exit(main())
