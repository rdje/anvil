#!/usr/bin/env python3
"""Attribute Verilator's `UNUSEDSIGNAL` warnings on ANVIL's own emitted RTL.

`UNUSED-BITS-OF-SIGNAL.1`. Decision `0118` and `.0` produced a **count** — 909 warnings
over 40 default modules — and a count is not a characterisation. This instrument produces
the attribution: per **gate op**, per **consumer shape**, per **construction strategy**,
with its denominators stated, so the A/B/C ruling `.2` owes has evidence under it.

THE FIRST QUESTION IT ANSWERS is whether the *tractable* case is even the majority. The
retired branch's pass covered exactly one shape — a gate whose **sole** consumer is a
`Slice[hi:0]` — and `0118` retains that shape as what its four algebraic identities rewrite.
If it is a minority of today's population, A/B/C is not a three-way choice at all.

WHAT MAKES THE ATTRIBUTION TRUSTWORTHY IS AN ORACLE, NOT A PARSER. Every number below is
read off a line-oriented parse of the emitted SystemVerilog, which is machine-generated and
one-statement-per-line — but that is a property this instrument must not *assume*. So the
parse independently predicts which signals Verilator will warn about, in both of Verilator's
classes, and **any disagreement in either direction aborts the run** (exit 2). The
attribution is only ever published for a corpus on which the parse and Verilator name the
same set. That check is what a bare regex census would be missing.

TWO VERILATOR CLASSES, AND THE SPLIT IS THE HEADLINE. Verilator emits
`Signal is not used: 'x'` for a signal read **nowhere**, and
`Bits of signal are not used: 'x'[...]` for one read only in part. `0118` is a narrowing
record end to end; narrowing is the treatment for the **second** class only. A signal with
no reader at all is dead emission, and no width rewrite touches it. `.0`'s single figure
adds the two together.

`0118`'S FIVE CATEGORIES ARE NOT A PARTITION OF THIS POPULATION, and the census says so
rather than forcing one. They are properties of a *rewrite's reach*: cat 5 (mixed
Slice/non-Slice consumers) describes signals that are **never warned**, because one
full-width reader marks every bit used; cat 1 (multi-hop cascades) is a property of the
fixpoint rather than of any one warning; cats 2/3/4 sit on the **driver** side of a warned
signal. So the census reports what it can attribute — the op split, the consumer-shape
split, the identity availability `0118`'s own table declares, and each driver-side blocker
measured directly — and reports the cascade as a second-order opportunity count.

Deterministic for a fixed `(seed, count, strategy)`: seeded generation, a deterministic
linter, sorted output, no clock and no network. Reads the repository and writes only under
`.cache/scratch/` (decision `0031`). Requires `verilator` on PATH.

NOT A GATE. It is absent from `scripts/check_doctrines.sh` and its exit code is instrument
health: `0` a census was produced, `2` a floor tripped or it could not run. A corpus with
900 warnings exits `0`; a corpus with none exits `2`, because zero warned signals is also
the answer a broken harness gives.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from collections import defaultdict

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EMIT_SV = os.path.join(ROOT, "src", "emit", "sv.rs")
SCRATCH = os.path.join(ROOT, ".cache", "scratch", "unused_bits_census")

EXIT_OK = 0
EXIT_FLOOR = 2

# `0118`'s identity table, keyed by the emitter's own op name. Reproduced rather than
# cited for the reason `0118` itself reproduces rather than cites: its branch is deleted.
IDENTITY_EXACT = {
    "and": "(a & b)[hi:0] == a[hi:0] & b[hi:0]",
    "or": "(a | b)[hi:0] == a[hi:0] | b[hi:0]",
    "xor": "(a ^ b)[hi:0] == a[hi:0] ^ b[hi:0]",
    "not": "(~a)[hi:0] == ~(a[hi:0])",
    "add": "(a + b)[hi:0] == (a[hi:0] + b[hi:0])[hi:0]",
    "sub": "(a - b)[hi:0] == (a[hi:0] - b[hi:0])[hi:0]",
    "mul": "(a * b)[hi:0] == (a[hi:0] * b[hi:0])[hi:0]",
    "mux": "mux(s,a,b)[hi:0] == mux(s,a[hi:0],b[hi:0])",
}
IDENTITY_OUT_OF_SCOPE = {
    "shl": "shift-amount-aware rewrite, deliberately out of scope (0118 cat 4)",
    "shr": "shift-amount-aware rewrite, deliberately out of scope (0118 cat 4)",
    "concat": "structural rewrite; contributing prefix depends on operand widths (0118 cat 3)",
}

# The consumer shapes a warned signal can have. Order is report order.
SHAPES = [
    "dead_no_reader",
    "sole_slice_lsb",
    "sole_slice_offset",
    "multi_slice_lsb_union",
    "multi_slice_other",
]
SHAPE_NOTE = {
    "dead_no_reader": "read NOWHERE — narrowing does not apply; deletion does",
    "sole_slice_lsb": "one consumer, a Slice[hi:0] — THE TRACTABLE CASE",
    "sole_slice_offset": "one consumer, a Slice[hi:lo] with lo>0 — bits below lo are dead too",
    "multi_slice_lsb_union": "several select consumers whose read-bit union is [k:0]",
    "multi_slice_other": "several select consumers, union not anchored at bit 0",
}


# The last floor's structured fields, so `--self-test` can assert what a floor SAID
# rather than only that one fired. A row that cannot read the message cannot tell a
# correct floor from a floor with the wrong text in it.
_last_floor: dict[str, str] = {}


def die(message: str, **fields: str) -> None:
    _last_floor.clear()
    _last_floor.update(fields)
    sys.stderr.write(f"unused-bits-census: FLOOR: {message}\n")
    sys.exit(EXIT_FLOOR)


# ---------------------------------------------------------------------------
# Derivation from the emitter's own source — never a copied list (`0033`).
# ---------------------------------------------------------------------------

GATE_KIND_ARM = re.compile(r'=>\s*"([a-z_]+)"')
NAME_MINTER = re.compile(r'format!\("([a-z_]+?)_\{')


def derive_signal_kinds(emit_src: str | None = None) -> tuple[set[str], set[str]]:
    """`gate_kind_name`'s arms plus every `format!("x_{...}")` name minter in the emitter.

    A hardcoded prefix list goes stale the day a `GateOp` is added, and it fails
    *silently* — a new op's warnings would be attributed to nothing. These are read out of
    `src/emit/sv.rs` on every run, and an unknown prefix on a warned signal is a floor.
    """
    if emit_src is None:
        try:
            emit_src = open(EMIT_SV, encoding="utf-8").read()
        except OSError as exc:
            die(f"cannot read {os.path.relpath(EMIT_SV, ROOT)}: {exc}")
    start = emit_src.find("fn gate_kind_name")
    if start < 0:
        die("src/emit/sv.rs has no `fn gate_kind_name` — the op derivation has no source")
    end = emit_src.find("\nfn ", start + 1)
    gate_kinds = set(GATE_KIND_ARM.findall(emit_src[start : end if end > 0 else None]))
    minters = set(NAME_MINTER.findall(emit_src))
    return gate_kinds, minters


def kind_of(name: str, kinds: set[str]) -> str | None:
    """Longest `<kind>_` prefix of `name`, so `red_and_9` is `red_and` and never `and`."""
    best = None
    for kind in kinds:
        if name.startswith(kind + "_") and name[len(kind) + 1 :].replace("_", "").isdigit():
            if best is None or len(kind) > len(best):
                best = kind
    return best


# ---------------------------------------------------------------------------
# SystemVerilog parse. Line-oriented on purpose: ANVIL emits one statement per line
# and the only multi-statement line is a `for` header, whose identifiers are
# loop-locals. The oracle agreement check is what licenses that.
# ---------------------------------------------------------------------------

DECL = re.compile(
    r"^\s*(?:(input|output)\s+)?(?:wire|logic|reg)\s*"
    r"(?:\[\s*(\d+)\s*:\s*(\d+)\s*\])?\s*([A-Za-z_]\w*)\s*(?:;|,|\))"
)
ASSIGN = re.compile(r"^\s*assign\s+([A-Za-z_]\w*)((?:\[[^\]]*\])?)\s*=\s*(.*);\s*$")
PROC = re.compile(r"^\s*(?:[^:;]*:\s*)?([A-Za-z_]\w*)((?:\[[^\]]*\])?)\s*(?:<=|=)\s*(.*);\s*$")
IDENT = re.compile(r"\b([A-Za-z_]\w*)\b((?:\s*\[[^\]]*\])?)")
PART_SELECT = re.compile(r"^\[\s*(\d+)\s*:\s*(\d+)\s*\]$")
BIT_SELECT = re.compile(r"^\[\s*(\d+)\s*\]$")

SV_KEYWORDS = frozenset(
    """assign always_comb always_ff begin end case casez endcase default if else for int
    posedge negedge module endmodule input output inout logic wire reg unique priority
    parameter localparam generate endgenerate genvar function endfunction task endtask
    return automatic void signed unsigned bit byte shortint longint integer""".split()
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


class ModuleParse:
    """Declarations, per-signal driver expressions, and per-signal read shapes."""

    def __init__(self, path: str) -> None:
        self.path = path
        self.decls: dict[str, tuple[int, int, str]] = {}  # name -> (hi, width, direction)
        self.reads: dict[str, list[str]] = defaultdict(list)
        self.driver: dict[str, str] = {}
        self._parse()

    def _parse(self) -> None:
        text = strip_comments(open(self.path, encoding="utf-8").read())
        for line in text.split("\n"):
            stripped = line.strip()
            if not stripped:
                continue
            decl = DECL.match(line)
            if decl is not None and not stripped.startswith("assign"):
                direction, hi, lo, name = decl.groups()
                if name in SV_KEYWORDS:
                    continue
                hi_i = int(hi) if hi is not None else 0
                lo_i = int(lo) if lo is not None else 0
                self.decls.setdefault(name, (hi_i, hi_i - lo_i + 1, direction or "net"))
                continue
            match = ASSIGN.match(line)
            if match is None and not stripped.startswith("for "):
                match = PROC.match(line)
            if match is not None:
                target, target_sel, rhs = match.groups()
                # A signal driven from several arms of one `always_comb` keeps the first
                # arm: every arm shares the op, which is all the driver is read for.
                self.driver.setdefault(target, rhs)
                scan = rhs + " " + (target_sel or "")
            else:
                scan = line
            for occurrence in IDENT.finditer(scan):
                name = occurrence.group(1)
                if name in SV_KEYWORDS or name[0].isdigit():
                    continue
                self.reads[name].append((occurrence.group(2) or "").strip())

    def read_bits(self, name: str) -> set[int] | None:
        """Bits of `name` read somewhere, or `None` if any read is full-width/variable."""
        bits: set[int] = set()
        for sel in self.reads.get(name, []):
            if sel == "":
                return None
            part = PART_SELECT.match(sel)
            if part is not None:
                hi, lo = int(part.group(1)), int(part.group(2))
                bits |= set(range(min(hi, lo), max(hi, lo) + 1))
                continue
            bit = BIT_SELECT.match(sel)
            if bit is not None:
                bits.add(int(bit.group(1)))
                continue
            return None  # `+:` or a variable index — conservatively every bit is live
        return bits

    def predict_unused(self) -> tuple[set[str], dict[str, list[int]]]:
        """The parse's own prediction of Verilator's two classes, for the oracle check.

        AN `input` IS IN THE POPULATION AND AN `output` IS NOT, and that asymmetry is a
        HYPOTHESIS THE ORACLE RE-TESTS ON EVERY RUN rather than a rule taken on faith. An
        input's bits are read inside the module, so an unread one is unused exactly as a
        wire's is; an output is written inside and read at the boundary, so its zero
        internal reads are not disuse. Excluding inputs is what tripped this check's own
        floor on the first real corpus (`mod_7_0003.sv`, `i_4`) — the parse predicted no
        warning and verilator issued one, which is the disagreement the floor exists for.
        """
        dead: set[str] = set()
        partial: dict[str, list[int]] = {}
        for name, (_hi, width, direction) in self.decls.items():
            if direction == "output":
                continue
            bits = self.read_bits(name)
            if bits is None:
                continue
            if not bits:
                dead.add(name)
            elif len(bits) < width:
                partial[name] = sorted(set(range(width)) - bits)
        return dead, partial


# ---------------------------------------------------------------------------
# Verilator
# ---------------------------------------------------------------------------

WARN_DEAD = re.compile(r"UNUSEDSIGNAL: .*: Signal is not used: '([^']+)'")
WARN_PARTIAL = re.compile(r"UNUSEDSIGNAL: .*: Bits of signal are not used: '([^']+)'\[([^\]]*)\]")


def verilator_unused(path: str) -> tuple[set[str], dict[str, str]]:
    """The two `UNUSEDSIGNAL` classes for one file. One warning per `%Warning-` line."""
    proc = subprocess.run(
        ["verilator", "--lint-only", "-Wall", "-Wno-fatal", os.path.basename(path)],
        cwd=os.path.dirname(os.path.abspath(path)),
        capture_output=True,
        text=True,
    )
    out = proc.stdout + proc.stderr
    # `-Wno-fatal` keeps a lint warning from becoming an exit error, so any `%Error` left
    # is a genuine parse/elaboration failure and the file's attribution would be void.
    # WITHOUT it verilator prints `%Error: Exiting due to N warning(s)` on every warned
    # file, which a naive `%Error` guard reads as a broken corpus.
    if "%Error" in out:
        die(f"verilator reported an ERROR on {os.path.relpath(path, ROOT)}:\n{out[:2000]}")
    dead: set[str] = set()
    partial: dict[str, str] = {}
    for line in out.split("\n"):
        if not line.startswith("%Warning-UNUSEDSIGNAL"):
            continue
        match = WARN_DEAD.search(line)
        if match is not None:
            dead.add(match.group(1))
            continue
        match = WARN_PARTIAL.search(line)
        if match is not None:
            partial[match.group(1)] = match.group(2)
            continue
        die(f"unparsed UNUSEDSIGNAL line, so the count would be wrong: {line.strip()}")
    return dead, partial


# ---------------------------------------------------------------------------
# Classification
# ---------------------------------------------------------------------------

CONCAT_REPLICATE = re.compile(r"^\{\s*(\d+)\s*\{(.*)\}\s*\}$")
SHIFT = re.compile(r"^\s*([A-Za-z_]\w*(?:\[[^\]]*\])?)\s*(<<|>>)\s*(.+?)\s*$")


def classify_shape(parse: ModuleParse, name: str, width: int) -> tuple[str, dict]:
    """The consumer shape of one warned signal, plus the facts the shape is read from."""
    sels = parse.reads.get(name, [])
    selects = [s for s in sels if s != ""]
    if any(s == "" for s in sels):
        die(f"{name} has a full-width reader yet Verilator warned on it — the parse is wrong")
    bits = parse.read_bits(name)
    if bits is None:
        die(f"{name} has a variable-index reader yet Verilator warned on it — parse is wrong")
    facts = {
        "width": width,
        "reader_count": len(selects),
        "read_bits": sorted(bits),
        "unread_bits": sorted(set(range(width)) - bits),
        "selects": sorted(selects),
    }
    if not selects:
        return "dead_no_reader", facts
    if len(selects) == 1:
        sel = selects[0]
        part = PART_SELECT.match(sel)
        lo = int(part.group(2)) if part is not None else int(BIT_SELECT.match(sel).group(1))
        hi = int(part.group(1)) if part is not None else lo
        lo, hi = min(lo, hi), max(lo, hi)
        return ("sole_slice_lsb" if lo == 0 else "sole_slice_offset"), facts
    contiguous_from_zero = bits == set(range(len(bits)))
    return ("multi_slice_lsb_union" if contiguous_from_zero else "multi_slice_other"), facts


def driver_blockers(parse: ModuleParse, name: str, op: str | None, facts: dict) -> list[str]:
    """`0118` cats 2/3/4, measured on the DRIVER side of a warned signal.

    These do not stop the warned signal itself being narrowed. They stop the narrowing
    from *propagating* into its operands, which is what bounds a rewrite pass's reach.
    """
    blockers: list[str] = []
    rhs = parse.driver.get(name, "")
    if op == "mul":
        blockers.append("cat2_mul_cross_product_carry")
    if op == "shl" or op == "shr":
        shift = SHIFT.match(rhs)
        if shift is not None and not re.match(r"^\d+'", shift.group(3).strip()):
            blockers.append("cat4_variable_shift_amount")
    if op == "concat":
        live = facts["read_bits"]
        top = max(live) + 1 if live else 0
        if CONCAT_REPLICATE.match(rhs.strip()) is not None:
            replicate = CONCAT_REPLICATE.match(rhs.strip())
            unit = replicate.group(2).strip()
            unit_width = operand_width(parse, unit)
            if unit_width and top % unit_width != 0:
                blockers.append("cat3_concat_partial_inclusion")
        else:
            widths = concat_operand_widths(parse, rhs)
            if widths is not None:
                boundaries = set()
                acc = 0
                for w in reversed(widths):  # SV concat is MSB-first; bit 0 is the last
                    acc += w
                    boundaries.add(acc)
                if top not in boundaries:
                    blockers.append("cat3_concat_partial_inclusion")
    return blockers


def operand_width(parse: ModuleParse, expr: str) -> int | None:
    expr = expr.strip()
    literal = re.match(r"^(\d+)'", expr)
    if literal is not None:
        return int(literal.group(1))
    part = re.match(r"^([A-Za-z_]\w*)\[\s*(\d+)\s*:\s*(\d+)\s*\]$", expr)
    if part is not None:
        return abs(int(part.group(2)) - int(part.group(3))) + 1
    if re.match(r"^[A-Za-z_]\w*\[\s*\d+\s*\]$", expr):
        return 1
    bare = re.match(r"^([A-Za-z_]\w*)$", expr)
    if bare is not None and bare.group(1) in parse.decls:
        return parse.decls[bare.group(1)][1]
    return None


def concat_operand_widths(parse: ModuleParse, rhs: str) -> list[int] | None:
    rhs = rhs.strip()
    if not (rhs.startswith("{") and rhs.endswith("}")):
        return None
    inner, depth, current = [], 0, ""
    for ch in rhs[1:-1]:
        if ch in "{[":
            depth += 1
        elif ch in "}]":
            depth -= 1
        if ch == "," and depth == 0:
            inner.append(current)
            current = ""
        else:
            current += ch
    inner.append(current)
    widths = [operand_width(parse, part) for part in inner]
    return None if any(w is None for w in widths) else widths


def cascade_candidates(parse: ModuleParse, name: str, kinds: set[str]) -> int:
    """`0118` cat 1, as an OPPORTUNITY count: operands whose only reader is this signal.

    Each is a gate that becomes narrowable only *after* this one is, which is what makes
    the cascade a fixpoint rather than a single pass.
    """
    rhs = parse.driver.get(name, "")
    count = 0
    for match in IDENT.finditer(rhs):
        operand = match.group(1)
        if operand in SV_KEYWORDS or operand[0].isdigit():
            continue
        if operand not in parse.decls or kind_of(operand, kinds) is None:
            continue
        readers = [s for s in parse.reads.get(operand, [])]
        if len(readers) == 1:
            count += 1
    return count


# ---------------------------------------------------------------------------
# Corpus
# ---------------------------------------------------------------------------


def generate_corpus(seed: int, count: int, strategy: str, out_dir: str) -> None:
    if os.path.isdir(out_dir):
        shutil.rmtree(out_dir)
    os.makedirs(out_dir, exist_ok=True)
    cmd = [
        "cargo", "run", "--quiet", "--",
        "--seed", str(seed),
        "--count", str(count),
        "--construction-strategy", strategy,
        "--out", out_dir,
    ]
    proc = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    if proc.returncode != 0:
        die(f"corpus generation failed ({' '.join(cmd)}):\n{proc.stderr[-2000:]}")


def census_one_corpus(corpus: str, kinds: set[str], minters: set[str], label: str) -> dict:
    files = sorted(f for f in os.listdir(corpus) if f.endswith(".sv"))
    if not files:
        die(f"corpus {os.path.relpath(corpus, ROOT)} holds no .sv file")
    all_kinds = kinds | minters
    result = {
        "label": label,
        "files": len(files),
        "files_with_warnings": 0,
        "signals_declared": 0,
        "warnings": 0,
        "warned_dead": 0,
        "warned_partial": 0,
        "unread_bits_total": 0,
        "by_shape": defaultdict(int),
        "by_op": defaultdict(lambda: defaultdict(int)),
        "by_identity": defaultdict(int),
        "blockers": defaultdict(int),
        "cascade_operands": 0,
        "immediately_rewritable": 0,
        "tractable_examples": [],
    }
    for filename in files:
        path = os.path.join(corpus, filename)
        parse = ModuleParse(path)
        v_dead, v_partial = verilator_unused(path)
        p_dead, p_partial = parse.predict_unused()
        if v_dead != p_dead or set(v_partial) != set(p_partial):
            missed = sorted(v_dead - p_dead) + sorted(set(v_partial) - set(p_partial))
            extra = sorted(p_dead - v_dead) + sorted(set(p_partial) - set(v_partial))
            # NAME THE DIRECTION, because the two are not equally bad and a reader has
            # to know which. `missed` means the parse credited a read verilator found
            # none for, so the census would have UNDER-counted; `extra` means it invented
            # a warning. Every disagreement measured so far is missed-only (`.1`'s input
            # ports, and three of four knob presets at `.1a`) — but both directions are
            # reachable, so the message reports what actually happened rather than
            # asserting the reassuring one.
            direction = (
                "MISSED-ONLY — the parse credits a read verilator finds none for, so the "
                "census would have UNDER-counted, never invented a warning"
                if missed and not extra
                else "EXTRA-ONLY — the parse would have INVENTED warnings verilator does "
                "not issue" if extra and not missed
                else "BOTH DIRECTIONS"
            )
            die(
                "the parse and verilator disagree on "
                f"{os.path.relpath(path, ROOT)} — every attribution below would be "
                f"unfounded.\n  direction: {direction}\n"
                f"  dead   missed={sorted(v_dead - p_dead)[:8]} "
                f"extra={sorted(p_dead - v_dead)[:8]}\n"
                f"  partial missed={sorted(set(v_partial) - set(p_partial))[:8]} "
                f"extra={sorted(set(p_partial) - set(v_partial))[:8]}",
                direction=direction,
            )
        result["signals_declared"] += len(parse.decls)
        warned = sorted(v_dead | set(v_partial))
        if warned:
            result["files_with_warnings"] += 1
        result["warnings"] += len(warned)
        result["warned_dead"] += len(v_dead)
        result["warned_partial"] += len(v_partial)
        for name in warned:
            width, direction = parse.decls[name][1], parse.decls[name][2]
            # An input port carries no gate name, and narrowing it is a MODULE-INTERFACE
            # change rather than a gate rewrite — outside `0118`'s frame in both
            # directions, so it gets its own op label rather than a forced gate one.
            op = "port_input" if direction == "input" else kind_of(name, all_kinds)
            if op is None:
                die(
                    f"warned signal '{name}' in {filename} matches no name kind derived "
                    f"from src/emit/sv.rs — the derivation is stale, so the op split "
                    f"would silently under-count. Derived kinds: {sorted(all_kinds)}"
                )
            shape, facts = classify_shape(parse, name, width)
            result["by_shape"][shape] += 1
            result["by_op"][op][shape] += 1
            result["by_op"][op]["total"] += 1
            result["unread_bits_total"] += len(facts["unread_bits"])
            if shape == "dead_no_reader":
                result["by_identity"]["not_a_narrowing_case"] += 1
            elif op == "port_input":
                result["by_identity"]["input_port_width_outside_0118"] += 1
            elif op in IDENTITY_EXACT:
                result["by_identity"]["identity_exact_0118"] += 1
            elif op in IDENTITY_OUT_OF_SCOPE:
                result["by_identity"]["identity_out_of_scope_0118"] += 1
            else:
                result["by_identity"]["identity_unrecorded_by_0118"] += 1
            for blocker in driver_blockers(parse, name, op, facts):
                result["blockers"][blocker] += 1
            if shape != "dead_no_reader":
                result["cascade_operands"] += cascade_candidates(parse, name, all_kinds)
            # THE CROSS-TAB THE RULING ACTUALLY NEEDS. Identity availability is keyed by
            # op alone and consumer shape by the readers alone; neither is sufficient. A
            # warning is rewritable TODAY, by `0118`'s own table, only where both hold.
            if shape == "sole_slice_lsb" and op in IDENTITY_EXACT:
                result["immediately_rewritable"] += 1
            if shape == "sole_slice_lsb" and len(result["tractable_examples"]) < 5:
                result["tractable_examples"].append(
                    {
                        "file": filename,
                        "signal": name,
                        "op": op,
                        "width": width,
                        "consumer": facts["selects"][0],
                        "driver": parse.driver.get(name, "")[:90],
                    }
                )
    result["by_shape"] = dict(result["by_shape"])
    result["by_op"] = {k: dict(v) for k, v in sorted(result["by_op"].items())}
    result["by_identity"] = dict(result["by_identity"])
    result["blockers"] = dict(result["blockers"])
    return result


# ---------------------------------------------------------------------------
# Report
# ---------------------------------------------------------------------------


def pct(n: int, d: int) -> str:
    return f"{100.0 * n / d:5.1f} %" if d else "    — "


def report(results: list[dict], kinds: set[str], minters: set[str]) -> None:
    out = sys.stdout.write
    out("unused-bits-census: UNUSEDSIGNAL attribution over ANVIL's own emitted RTL\n")
    out(
        f"unused-bits-census: derived {len(kinds)} gate kind(s) and {len(minters)} name "
        f"minter(s) from src/emit/sv.rs\n\n"
    )
    for res in results:
        warned = res["warnings"]
        out(f"=== {res['label']}\n")
        out("  DENOMINATORS\n")
        out(f"    files linted                 {res['files']:6d}\n")
        out(f"    files with >=1 warning       {res['files_with_warnings']:6d}   "
            f"{pct(res['files_with_warnings'], res['files'])}\n")
        out(f"    signals declared             {res['signals_declared']:6d}   "
            f"(the population a warning is drawn from)\n")
        out(f"    UNUSEDSIGNAL warnings        {warned:6d}   "
            f"{pct(warned, res['signals_declared'])} of declared signals\n")
        out(f"    unread bits, summed          {res['unread_bits_total']:6d}\n")
        out("  VERILATOR'S TWO CLASSES\n")
        out(f"    Signal is not used           {res['warned_dead']:6d}   "
            f"{pct(res['warned_dead'], warned)}  narrowing does NOT apply\n")
        out(f"    Bits of signal are not used  {res['warned_partial']:6d}   "
            f"{pct(res['warned_partial'], warned)}  the narrowing population\n")
        out("  CONSUMER SHAPE\n")
        for shape in SHAPES:
            n = res["by_shape"].get(shape, 0)
            out(f"    {shape:<24s} {n:6d}   {pct(n, warned)}  {SHAPE_NOTE[shape]}\n")
        tractable = res["by_shape"].get("sole_slice_lsb", 0)
        out(f"    -> the tractable case is {pct(tractable, warned)} of all warnings and "
            f"{pct(tractable, res['warned_partial'])} of the narrowing population\n")
        rewritable = res["immediately_rewritable"]
        out(f"    -> IMMEDIATELY REWRITABLE (sole Slice[hi:0] AND an op 0118's identity\n"
            f"       table covers exactly): {rewritable:6d}   {pct(rewritable, warned)} of all "
            f"warnings\n")
        out("  BY OP  (op, total, then the shape split)\n")
        for op, split in res["by_op"].items():
            shapes = "  ".join(
                f"{s}={split[s]}" for s in SHAPES if split.get(s)
            )
            out(f"    {op:<16s} {split['total']:6d}   {shapes}\n")
        out("  0118 IDENTITY AVAILABILITY (its table, keyed by op)\n")
        for key in (
            "identity_exact_0118",
            "identity_out_of_scope_0118",
            "identity_unrecorded_by_0118",
            "input_port_width_outside_0118",
            "not_a_narrowing_case",
        ):
            n = res["by_identity"].get(key, 0)
            out(f"    {key:<28s} {n:6d}   {pct(n, warned)}\n")
        out("  DRIVER-SIDE BLOCKERS (0118 cats 2/3/4, measured — they bound PROPAGATION)\n")
        if res["blockers"]:
            for blocker, n in sorted(res["blockers"].items()):
                out(f"    {blocker:<34s} {n:6d}\n")
        else:
            out("    none observed\n")
        out(f"  CASCADE (0118 cat 1) operands whose ONLY reader is a warned signal: "
            f"{res['cascade_operands']}\n")
        if res["tractable_examples"]:
            out("  TRACTABLE EXAMPLES\n")
            for ex in res["tractable_examples"]:
                out(f"    {ex['file']} {ex['signal']} (w={ex['width']}) "
                    f"consumer {ex['signal']}{ex['consumer']}  <= {ex['driver']}\n")
        out("\n")
    out("unused-bits-census: cat 5 (mixed Slice/non-Slice consumers) is DELIBERATELY absent\n")
    out("unused-bits-census:   above: one full-width reader marks every bit used, so such a\n")
    out("unused-bits-census:   signal is never warned. It bounds the OPPORTUNITY, not this\n")
    out("unused-bits-census:   population — the census refuses to force it into a bucket.\n")


# ---------------------------------------------------------------------------
# Self-test
# ---------------------------------------------------------------------------

FIXTURE_HEADER = """module {module} (
    input  logic [3:0] i_0,
    output logic [3:0] o_0
);
"""


def _write_fixture(directory: str, name: str, body: str) -> str:
    """Write one fixture. The module name IS the basename: verilator's `DECLFILENAME`
    otherwise fires on every fixture and buries the property the row is testing."""
    os.makedirs(directory, exist_ok=True)
    path = os.path.join(directory, name)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(FIXTURE_HEADER.format(module=name[:-3]) + body + "\nendmodule\n")
    return path


def self_test() -> int:
    """Rung-R1 rows over constructed fixtures: every property must be able to FIRE."""
    rows: list[tuple[str, bool, str]] = []

    def row(name: str, ok: bool, detail: str) -> None:
        rows.append((name, ok, detail))

    kinds, minters = derive_signal_kinds()
    all_kinds = kinds | minters

    # S1 — the derivation reaches the emitter's real kinds, and rejects a fabricated one.
    real = {"and", "casez_mux", "for_fold_xor", "red_and", "slice", "concat"}
    row("S1a derivation finds real gate kinds", real <= kinds, f"missing={sorted(real - kinds)}")
    row("S1b derivation finds real name minters", {"flop", "instout"} <= minters,
        f"minters={sorted(minters)}")
    row("S1c a fabricated kind is not derived", "narrowx" not in all_kinds, "narrowx absent")

    # S2 — a stale derivation is a floor, not a silent zero.
    stub = 'fn gate_kind_name(op: GateOp) -> &str {\n    match op { And => "and", }\n}\nfn x'
    stub_kinds, _ = derive_signal_kinds(stub)
    row("S2 a shrunken gate_kind_name derives fewer kinds", stub_kinds == {"and"},
        f"derived={sorted(stub_kinds)}")

    # S3 — longest-prefix kind resolution, the `and` / `red_and` trap.
    row("S3a red_and_9 resolves to red_and", kind_of("red_and_9", all_kinds) == "red_and", "")
    row("S3b fsm_state_1 resolves to fsm_state",
        kind_of("fsm_state_1", all_kinds) == "fsm_state", "")
    row("S3c casez_mux_2 resolves to casez_mux",
        kind_of("casez_mux_2", all_kinds) == "casez_mux", "")
    row("S3d an unknown prefix resolves to None", kind_of("narrowx_1", all_kinds) is None, "")

    # S4..S8 — the shape classifier, over fixtures whose truth is constructed.
    sandbox = os.path.join(SCRATCH, "selftest")
    if os.path.isdir(sandbox):
        shutil.rmtree(sandbox)
    cases = [
        ("S4 sole Slice[hi:0] is tractable",
         "    wire [3:0] and_0;\n    wire [1:0] slice_0;\n"
         "    assign and_0 = i_0 & 4'hf;\n    assign slice_0 = and_0[1:0];\n"
         "    assign o_0 = {2'h0, slice_0};\n", "and_0", "sole_slice_lsb"),
        ("S5 sole Slice[hi:lo], lo>0, is NOT tractable",
         "    wire [3:0] and_0;\n    wire [1:0] slice_0;\n"
         "    assign and_0 = i_0 & 4'hf;\n    assign slice_0 = and_0[3:2];\n"
         "    assign o_0 = {2'h0, slice_0};\n", "and_0", "sole_slice_offset"),
        ("S6 a signal read nowhere is dead, not partial",
         "    wire [3:0] and_0;\n    assign and_0 = i_0 & 4'hf;\n"
         "    assign o_0 = i_0;\n", "and_0", "dead_no_reader"),
        ("S7 two selects unioning to [k:0] is multi_slice_lsb_union",
         "    wire [3:0] and_0;\n    wire  slice_0;\n    wire  slice_1;\n"
         "    assign and_0 = i_0 & 4'hf;\n    assign slice_0 = and_0[0];\n"
         "    assign slice_1 = and_0[1];\n    assign o_0 = {2'h0, slice_1, slice_0};\n",
         "and_0", "multi_slice_lsb_union"),
        ("S8 two selects not anchored at 0 is multi_slice_other",
         "    wire [3:0] and_0;\n    wire  slice_0;\n    wire  slice_1;\n"
         "    assign and_0 = i_0 & 4'hf;\n    assign slice_0 = and_0[1];\n"
         "    assign slice_1 = and_0[2];\n    assign o_0 = {2'h0, slice_1, slice_0};\n",
         "and_0", "multi_slice_other"),
    ]
    for label, body, signal, expected in cases:
        path = _write_fixture(sandbox, f"fx_{label.split()[0]}.sv", body)
        parse = ModuleParse(path)
        width = parse.decls[signal][1]
        shape, _facts = classify_shape(parse, signal, width)
        row(label, shape == expected, f"got={shape} want={expected}")

    # S9 — a full-width reader means no warning at all, in the parse AND in verilator.
    path = _write_fixture(
        sandbox, "fx_S9.sv",
        "    wire [3:0] and_0;\n    assign and_0 = i_0 & 4'hf;\n    assign o_0 = and_0;\n")
    parse = ModuleParse(path)
    dead, partial = parse.predict_unused()
    row("S9a a full-width reader yields no prediction", not dead and not partial,
        f"dead={sorted(dead)} partial={sorted(partial)}")
    if shutil.which("verilator"):
        v_dead, v_partial = verilator_unused(path)
        row("S9b verilator agrees on S9", not v_dead and not v_partial,
            f"dead={sorted(v_dead)} partial={sorted(v_partial)}")
    else:
        row("S9b verilator agrees on S9", False, "verilator not on PATH")

    # S10 — a variable-index read marks every bit live (the conservative leg).
    path = _write_fixture(
        sandbox, "fx_S10.sv",
        "    wire [3:0] and_0;\n    logic [1:0] acc;\n"
        "    assign and_0 = i_0 & 4'hf;\n"
        "    always_comb begin\n        acc = 2'h0;\n"
        "        for (int i = 0; i < 2; i++) begin\n"
        "            acc = acc ^ and_0[(i * 2) +: 2];\n        end\n    end\n"
        "    assign o_0 = {2'h0, acc};\n")
    parse = ModuleParse(path)
    row("S10 a `+:` read leaves no unread bits", parse.read_bits("and_0") is None,
        f"bits={parse.read_bits('and_0')}")

    # S11 — the oracle agreement check must FIRE when the parse is blinded.
    path = _write_fixture(
        sandbox, "fx_S11.sv",
        "    wire [3:0] and_0;\n    wire [1:0] slice_0;\n"
        "    assign and_0 = i_0 & 4'hf;\n    assign slice_0 = and_0[1:0];\n"
        "    assign o_0 = {2'h0, slice_0};\n")
    parse = ModuleParse(path)
    blinded = ModuleParse(path)
    blinded.reads["and_0"] = [""]  # pretend a full-width reader exists
    b_dead, b_partial = blinded.predict_unused()
    p_dead, p_partial = parse.predict_unused()
    row("S11 blinding the parse changes its prediction",
        (b_dead, set(b_partial)) != (p_dead, set(p_partial)),
        f"true={sorted(p_partial)} blinded={sorted(b_partial)}")

    # S14/S15 — the input/output asymmetry, which this instrument shipped WRONG and its
    # own oracle floor caught on the first real corpus. Both halves are asserted against
    # verilator, so neither can silently regress into the other.
    path = _write_fixture(
        sandbox, "fx_S14.sv",
        "    wire [1:0] slice_0;\n    assign slice_0 = i_0[1:0];\n"
        "    assign o_0 = {2'h0, slice_0};\n")
    parse = ModuleParse(path)
    dead, partial = parse.predict_unused()
    row("S14a a partly-read INPUT port is predicted unused", "i_0" in partial,
        f"partial={sorted(partial)}")
    row("S15a a written-only OUTPUT port is NOT predicted unused", "o_0" not in dead,
        f"dead={sorted(dead)}")
    if shutil.which("verilator"):
        v_dead, v_partial = verilator_unused(path)
        row("S14b verilator warns on the input port", "i_0" in v_partial,
            f"partial={sorted(v_partial)}")
        row("S15b verilator does NOT warn on the output port", "o_0" not in v_dead,
            f"dead={sorted(v_dead)}")
    else:
        row("S14b verilator warns on the input port", False, "verilator not on PATH")
        row("S15b verilator does NOT warn on the output port", False, "verilator not on PATH")

    # S16/S17 — the floor NAMES ITS DIRECTION, and both directions are reachable.
    # `.1a` measured missed-only on every disagreement seen; a row that only checked
    # the missed case would let the other message rot unexercised.
    blind = os.path.join(sandbox, "blind")
    _write_fixture(
        blind, "fx_blind.sv",
        "    wire [3:0] and_0;\n    wire [1:0] slice_0;\n"
        "    assign and_0 = i_0 & 4'hf;\n    assign slice_0 = and_0[1:0];\n"
        "    assign o_0 = {2'h0, slice_0};\n")
    real_parse = ModuleParse
    for label, blinder, want in (
        ("S16 a missed-only disagreement is named UNDER-counting",
         lambda pr: pr.reads.__setitem__("and_0", [""]), "MISSED-ONLY"),
        ("S17 an extra-only disagreement is named INVENTING",
         lambda pr: pr.reads.__setitem__("slice_0", []), "EXTRA-ONLY"),
    ):
        class _Blinded(real_parse):  # noqa: N801 - local shim, one row's scope
            def __init__(self, path, _b=blinder):
                super().__init__(path)
                _b(self)
        globals()["ModuleParse"] = _Blinded
        try:
            census_one_corpus(blind, kinds, minters, "blind")
            got = "(no floor fired)"
        except SystemExit:
            got = _last_floor.get("direction", "(no direction reported)")
        finally:
            globals()["ModuleParse"] = real_parse
        row(label, got.startswith(want), f"got={got!r} want prefix {want!r}")

    # S12 — the empty-corpus floor. An empty comparison must not report a clean census.
    empty = os.path.join(sandbox, "empty")
    os.makedirs(empty, exist_ok=True)
    code = subprocess.run(
        [sys.executable, os.path.abspath(__file__), "--corpus", empty],
        cwd=ROOT, capture_output=True, text=True,
    )
    row("S12 an empty corpus is a floor (exit 2)", code.returncode == EXIT_FLOOR,
        f"exit={code.returncode}")

    # S13 — a corpus with zero warned signals is a floor, not a clean bill of health.
    quiet = os.path.join(sandbox, "quiet")
    _write_fixture(quiet, "fx_quiet.sv", "    assign o_0 = i_0;\n")
    code = subprocess.run(
        [sys.executable, os.path.abspath(__file__), "--corpus", quiet],
        cwd=ROOT, capture_output=True, text=True,
    )
    row("S13 zero warned signals is a floor (exit 2)", code.returncode == EXIT_FLOOR,
        f"exit={code.returncode}")

    width = max(len(name) for name, _, _ in rows)
    failed = 0
    for name, ok, detail in rows:
        verdict = "ok  " if ok else "FAIL"
        failed += 0 if ok else 1
        sys.stdout.write(f"  {verdict}  {name:<{width}s}  {detail}\n")
    sys.stdout.write(
        f"unused-bits-census: --self-test {len(rows) - failed}/{len(rows)} rows ok\n")
    return EXIT_OK if failed == 0 else 1


# ---------------------------------------------------------------------------


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--seed", type=int, default=7, help="generator seed (default: 7)")
    ap.add_argument("--count", type=int, default=40, help="modules per corpus (default: 40)")
    ap.add_argument(
        "--strategies",
        default="interleaved",
        help="comma-separated construction strategies, or `all` (default: interleaved)",
    )
    ap.add_argument("--corpus", help="lint an EXISTING directory of .sv instead of generating")
    ap.add_argument("--json", action="store_true", help="emit the census as JSON")
    ap.add_argument("--self-test", action="store_true", help="run the constructed-fixture rows")
    args = ap.parse_args()

    if args.self_test:
        return self_test()

    if not shutil.which("verilator"):
        die("verilator is not on PATH — the census has no oracle")

    kinds, minters = derive_signal_kinds()
    if len(kinds) < 20:
        die(f"only {len(kinds)} gate kind(s) derived from src/emit/sv.rs — the derivation "
            "matched almost nothing, so every op attribution would be a floor away from wrong")
    if not minters:
        die("no name minters derived from src/emit/sv.rs")

    results: list[dict] = []
    if args.corpus:
        corpus = args.corpus if os.path.isabs(args.corpus) else os.path.join(ROOT, args.corpus)
        if not os.path.isdir(corpus):
            die(f"--corpus {args.corpus} is not a directory")
        results.append(census_one_corpus(corpus, kinds, minters, f"corpus {args.corpus}"))
    else:
        strategies = (
            ["sequential", "shuffled", "interleaved", "graph-first"]
            if args.strategies == "all"
            else [s.strip() for s in args.strategies.split(",") if s.strip()]
        )
        if not strategies:
            die("--strategies resolved to an empty list")
        for strategy in strategies:
            out_dir = os.path.join(SCRATCH, f"{strategy}_s{args.seed}_n{args.count}")
            generate_corpus(args.seed, args.count, strategy, out_dir)
            results.append(
                census_one_corpus(
                    out_dir, kinds, minters,
                    f"{strategy}  seed={args.seed}  count={args.count}",
                )
            )

    total_warned = sum(r["warnings"] for r in results)
    if total_warned == 0:
        die("zero warned signals across every corpus — that is also what a broken harness "
            "reports, so it is a floor rather than a clean bill of health")

    if args.json:
        print(json.dumps(
            {"kinds": sorted(kinds), "minters": sorted(minters), "corpora": results},
            indent=2, sort_keys=True))
    else:
        report(results, kinds, minters)
    return EXIT_OK


if __name__ == "__main__":
    sys.exit(main())
