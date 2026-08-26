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
"""
import glob
import os
import re
import sys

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


def composite(k: int) -> bool:
    """True iff `k` factors as `A*B` with `A, B >= 2` — the shipped candidate rule."""
    return k >= 4 and any(k % a == 0 for a in range(2, int(k**0.5) + 1))


def scan(paths):
    """(modules, replications, `.1a` shapes, composite counts) over `paths`."""
    mods = repl = nested = comp = 0
    for path in paths:
        for body in (m.group(0) for m in MOD.finditer(open(path).read())):
            mods += 1
            for _outer, k, lane in REPL.findall(body):
                repl += 1
                if composite(int(k)):
                    comp += 1
                # The lane is itself an inline replication IN THIS MODULE.
                if re.search(r"assign %s = \{\d+\{" % re.escape(lane), body):
                    nested += 1
    return mods, repl, nested, comp


def main() -> int:
    work = sys.argv[1]
    flat = sorted(glob.glob(os.path.join(work, "off*", "mod_*.sv")))
    hier = [p for p in sorted(glob.glob(os.path.join(work, "hier", "h_*.sv"))) if os.path.getsize(p)]

    control = os.path.join(work, "positive_control.sv")
    with open(control, "w") as fh:
        fh.write(CONTROL)

    fm, fr, fn, fc = scan(flat)
    hm, hr, hn, _hc = scan(hier)
    _cm, _cr, cn, _cc = scan([control])
    print(f"{fm} {fr} {fn} {hm} {hr} {hn} {cn} {fc}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
