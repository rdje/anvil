#!/usr/bin/env python3
"""Leg 1 of scripts/reverify_0105.sh — the `.1a` candidate population, MODULE-SCOPED.

Split out of the shell driver because the predicate is per-module and the shell
version was per-FILE, which is not the same thing on a hierarchical emission and
produced two cross-module false positives (decision 0105's Correction 1).

Emits one line: `<flat_modules> <flat_repl> <flat_nested> <hier_modules>
<hier_repl> <hier_nested> <control_nested> <flat_composite>`. `control_nested`
is a POSITIVE CONTROL over a synthetic module that does carry the shape; a zero
there means the predicate is inert and the corpus finding is worthless.
`flat_composite` is leg 2's numerator, derived here so both legs read ONE
module-scoped walk instead of two extractors that could disagree.

Pass the parent driver's corpus directory for the census. With no directory,
run the control over a matching module and a cross-module near miss.
"""
import argparse
import glob
import os
import re
from pathlib import Path

REPL = re.compile(r"assign ([a-z0-9_]+) = \{(\d+)\{([a-z0-9_]+)\}\};")
MOD = re.compile(r"^module\s+(\w+)\s*\(.*?^endmodule", re.S | re.M)

CONTROL = """module positive_control (input logic [1:0] x, output logic [23:0] y);
    wire [7:0] concat_inner;
    wire [23:0] concat_outer;
    assign concat_inner = {4{x}};
    assign concat_outer = {3{concat_inner}};
    assign y = concat_outer;
endmodule
"""

CROSS_MODULE = """module first(input logic x, output logic [3:0] concat_inner);
    assign concat_inner = {4{x}};
endmodule
module second(input logic [3:0] concat_inner, output logic [11:0] concat_outer);
    assign concat_outer = {3{concat_inner}};
endmodule
"""


def composite(k: int) -> bool:
    """True iff `k` factors as `A*B` with `A, B >= 2` — the shipped candidate rule."""
    return k >= 4 and any(k % a == 0 for a in range(2, int(k**0.5) + 1))


def scan(sources):
    """Count modules, replications, nested shapes, and composites in the sources."""
    mods = repl = nested = comp = 0
    for source in sources:
        for body in (m.group(0) for m in MOD.finditer(source)):
            mods += 1
            for _outer, k, lane in REPL.findall(body):
                repl += 1
                if composite(int(k)):
                    comp += 1
                # The lane is itself an inline replication IN THIS MODULE.
                if re.search(r"assign %s = \{\d+\{" % re.escape(lane), body):
                    nested += 1
    return mods, repl, nested, comp


def self_test() -> int:
    cases = (
        ("nested replication in one module", CONTROL, (1, 2, 1, 1)),
        ("the same name in two modules", CROSS_MODULE, (2, 2, 0, 1)),
    )
    failed = 0
    for name, source, expected in cases:
        observed = scan([source])
        if observed != expected:
            print(f"FAIL {name}: expected {expected}, got {observed}")
            failed += 1
        else:
            print(f"PASS {name}")
    print(f"replication census control: {len(cases)} rows, {failed} failed")
    return int(failed != 0)


def main() -> int:
    parser = argparse.ArgumentParser(description="Count module-scoped replication shapes.")
    parser.add_argument("work", nargs="?", help="corpus directory from reverify_0105.sh")
    work = parser.parse_args().work
    if work is None:
        return self_test()

    flat = sorted(glob.glob(os.path.join(work, "off*", "mod_*.sv")))
    hier = [p for p in sorted(glob.glob(os.path.join(work, "hier", "h_*.sv"))) if os.path.getsize(p)]

    fm, fr, fn, fc = scan(Path(path).read_text(encoding="utf-8") for path in flat)
    hm, hr, hn, _hc = scan(Path(path).read_text(encoding="utf-8") for path in hier)
    _cm, _cr, cn, _cc = scan([CONTROL])
    print(f"{fm} {fr} {fn} {hm} {hr} {hn} {cn} {fc}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
