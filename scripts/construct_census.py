#!/usr/bin/env python3
"""What SystemVerilog does ANVIL actually emit, construct by construct?

`CAPABILITY-BREADTH-EXPANSION.6a`. A census of the construct space, so that deciding what to add next
starts from a measurement rather than a list from memory. It generates a fresh corpus from the current
binary across every campaign profile and both non-DUT lanes, tokenizes it, and gives each construct a
status. `chapter` renders the census report under .cache/scratch/construct-census/.

    python3 scripts/construct_census.py selftest   # no corpus needed
    python3 scripts/construct_census.py all        # builds, generates, sweeps, scans, probes, renders
    python3 scripts/construct_census.py scan-files file.sv [other.sv ...]   # token counts for selected files
    python3 scripts/construct_census.py inventory-files file.sv > .cache/scratch/inventory.json
    python3 scripts/construct_census.py check-inventory .cache/scratch/inventory.json file.sv

The `generate` and `sweep` stages replace their own inputs to the census. The `scan`, `probe` and
`chapter` stages consume results already on disk.

Generation runs ANVIL sequentially at nice 15. The probe stage runs downstream tools.
`scan-files` reads only the named SystemVerilog sources and prints JSON.

Method. Every .sv is reduced to a token stream AFTER a comment-stripping pass (// and /* */,
string-aware). Keywords are matched as whole identifier tokens, so a wire called `and_0`,
`case_mux_3` or `for_fold_or_1` can never count as `and`, `case` or `for`. Operators come from a
maximal-munch tokenizer over the IEEE 1800 operator set. Contextual constructs (reduction vs.
binary `&`, NBA vs. less-equal `<=`, port-connection style, sensitivity shape, ...) are classified
from tokens. A zero therefore means "the tokenizer saw it nowhere", and `selftest` proves each
detector can fire, so a zero cannot be a dead regex.

Denominators are asserted in the scan: non-zero artifacts per profile, every artifact has at
least one `module`/`endmodule`, and the comment word `Generated` (present in every header) never
survives stripping.

An ARTIFACT is one `(profile, seed)` run. A hierarchical run writes several .sv files (one per
module); they count as ONE artifact, and FILES and MODULES are reported separately.
"""
from __future__ import annotations

import collections
import hashlib
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

import hunt_sweep  # noqa: E402

HERE = ROOT / ".cache" / "scratch" / "construct-census"
CHAPTER = HERE / "construct-inventory.md"
BIN = ROOT / "target/release/anvil"
CFG_DIR = HERE / "configs"
LRM_ANNEX_B = ROOT / ".cache/local-references/sv/2023/section-Annex_B-normative-keywords.md"
CORPUS = HERE / "corpus"
SWEEP = HERE / "sweep"
TABLES = HERE / "tables"
RESULTS = HERE / "results.json"

SEEDS = list(range(1, 21))  # 20 per profile
LANE_SEEDS = list(range(1, 21))
SWEEP_SEEDS = list(range(1, 7))  # 6 per (base, knob)
RUN_TIMEOUT_S = 300
CORPUS_BYTE_BUDGET = 3 * 1024**3  # stop rather than fill the volume

# IEEE 1800-2023 Table B.1, embedded so the script runs without the local LRM cache and
# cross-checked against it when present (see `keyword_parity`).
KEYWORDS = """accept_on alias always always_comb always_ff always_latch and assert assign assume
automatic before begin bind bins binsof bit break buf bufif0 bufif1 byte case casex casez cell
chandle checker class clocking cmos config const constraint context continue cover covergroup
coverpoint cross deassign default defparam design disable dist do edge else end endcase endchecker
endclass endclocking endconfig endfunction endgenerate endgroup endinterface endmodule endpackage
endprimitive endprogram endproperty endsequence endspecify endtable endtask enum event eventually
expect export extends extern final first_match for force foreach forever fork forkjoin function
generate genvar global highz0 highz1 if iff ifnone ignore_bins illegal_bins implements implies
import incdir include initial inout input inside instance int integer interconnect interface
intersect join join_any join_none large let liblist library local localparam logic longint
macromodule matches medium modport module nand negedge nettype new nexttime nmos nor
noshowcancelled not notif0 notif1 null or output package packed parameter pmos posedge primitive
priority program property protected pull0 pull1 pulldown pullup pulsestyle_ondetect
pulsestyle_onevent pure rand randc randcase randsequence rcmos real realtime ref reg reject_on
release repeat restrict return rnmos rpmos rtran rtranif0 rtranif1 s_always s_eventually s_nexttime
s_until s_until_with scalared sequence shortint shortreal showcancelled signed small soft solve
specify specparam static string strong strong0 strong1 struct super supply0 supply1 sync_accept_on
sync_reject_on table tagged task this throughout time timeprecision timeunit tran tranif0 tranif1
tri tri0 tri1 triand trior trireg type typedef union unique unique0 unsigned until until_with
untyped use uwire var vectored virtual void wait wait_order wand weak weak0 weak1 while wildcard
wire with within wor xnor xor""".split()
KEYWORD_SET = set(KEYWORDS)

# Maximal-munch order is enforced by sorting on length. Includes every IEEE 1800 operator token.
OPERATORS = sorted(
    [
        "<<<=", ">>>=", "<->", "===", "!==", "==?", "!=?", "<<<", ">>>", "<<=", ">>=", "|->", "|=>",
        "#-#", "#=#", "&&&", "->>", "**", "&&", "||", "==", "!=", "<=", ">=", "<<", ">>", "++", "--",
        "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "->", "+:", "-:", "::", "~&", "~|", "~^", "^~",
        ".*", "##", "'{", ":=", ":/", "+", "-", "*", "/", "%", "&", "|", "^", "~", "!", "<", ">", "=",
        "?", ":", ";", ",", ".", "(", ")", "[", "]", "{", "}", "#", "@", "'",
    ],
    key=len,
    reverse=True,
)
# The subset reported as "operators" (punctuation is tokenized but not worth a row).
PUNCT = set("; , . ( ) [ ] { } @ # :".split())
OPERATOR_ROWS = [o for o in sorted(OPERATORS) if o not in PUNCT]

TOKEN_RE = re.compile(
    r"""
    (?P<ws>\s+)
  | (?P<string>"(?:\\.|[^"\\])*")
  | (?P<directive>`[A-Za-z_]\w*)
  | (?P<system>\$[A-Za-z_][\w$]*|\$)
  | (?P<based>(?:\d[\d_]*\s*)?'[sS]?[bBoOdDhH]\s*[0-9a-fA-FxXzZ?_]+)
  | (?P<unbased>'[01xXzZ](?![\w]))
  | (?P<time>\d[\d_]*(?:\.\d+)?(?:fs|ps|ns|us|ms|s)\b)
  | (?P<real>\d[\d_]*\.\d[\d_]*(?:[eE][+-]?\d+)?)
  | (?P<decimal>\d[\d_]*)
  | (?P<ident>[A-Za-z_][\w$]*)
  | (?P<escaped>\\\S+)
  | (?P<op>%s)
  | (?P<other>.)
    """
    % "|".join(re.escape(o) for o in OPERATORS),
    re.X | re.S,
)


def strip_comments(src: str) -> str:
    """Remove // and /* */ comments; keep string literals intact; keep newlines."""
    out, i, n = [], 0, len(src)
    while i < n:
        c = src[i]
        if c == '"':
            j = i + 1
            while j < n and src[j] != '"':
                j += 2 if src[j] == "\\" else 1
            out.append(src[i : j + 1])
            i = j + 1
        elif src.startswith("//", i):
            j = src.find("\n", i)
            i = n if j < 0 else j
        elif src.startswith("/*", i):
            j = src.find("*/", i + 2)
            if j < 0:
                raise ValueError("unterminated block comment")
            out.append("\n" * src.count("\n", i, j))
            i = j + 2
        else:
            out.append(c)
            i += 1
    return "".join(out)


def tokenize(text: str):
    toks = []
    for m in TOKEN_RE.finditer(text):
        k = m.lastgroup
        if k != "ws":
            toks.append((k, m.group(k)))
    return toks


def match_close(toks, i, open_="(", close=")"):
    """Index of the bracket closing the one at toks[i]."""
    depth = 0
    for j in range(i, len(toks)):
        v = toks[j][1]
        if toks[j][0] == "op":
            if v == open_:
                depth += 1
            elif v == close:
                depth -= 1
                if depth == 0:
                    return j
    raise ValueError(f"unbalanced {open_} at {i}")


VALUEISH = {"ident", "based", "unbased", "decimal", "real", "time", "string", "system", "escaped"}
DECL_START = {"logic", "wire", "reg", "bit", "byte", "int", "integer", "shortint", "longint", "tri",
              "wand", "wor", "uwire", "var", "time", "typedef", "input", "output", "inout",
              "parameter", "localparam", "genvar"}
SPAN_OPEN = {"always", "always_comb", "always_ff", "always_latch", "initial", "final"}


def analyze(text: str) -> collections.Counter:
    """Return Counter of family.construct -> occurrences for comment-stripped SV text."""
    c: collections.Counter = collections.Counter()
    toks = tokenize(text)
    n = len(toks)
    vals = [t[1] for t in toks]
    kinds = [t[0] for t in toks]
    norm = " ".join(vals)

    # ---- raw token tallies ------------------------------------------------------------------
    for k, v in toks:
        if k == "ident" and v in KEYWORD_SET:
            c[f"kw.{v}"] += 1
        elif k == "op" and v not in PUNCT:
            c[f"op.{v}"] += 1
        elif k == "system":
            c[f"sys.{v}"] += 1
        elif k == "directive":
            c[f"pp.{v}"] += 1
        elif k == "string":
            c["lit.string"] += 1
        elif k == "real":
            c["lit.real"] += 1
        elif k == "time":
            c["lit.time"] += 1
        elif k == "escaped":
            c["id.escaped"] += 1
        elif k == "other":
            c[f"other.{v}"] += 1
        elif k == "based":
            m = re.match(r"(\d[\d_]*)?\s*'([sS]?)([bBoOdDhH])\s*(.*)", v, re.S)
            size, sgn, base, digits = m.groups()
            c[f"lit.based_{base.lower()}"] += 1
            if not size:
                c["lit.based_unsized"] += 1
            if sgn:
                c["lit.based_signed"] += 1
            if re.search("[xX]", digits):
                c["lit.contains_x"] += 1
            if re.search("[zZ]", digits):
                c["lit.contains_z"] += 1
            if "?" in digits:
                c["lit.contains_wildcard_q"] += 1
            if "_" in digits:
                c["lit.underscore_digit_sep"] += 1
        elif k == "unbased":
            c[f"lit.unbased_{v}"] += 1
        elif k == "decimal":
            c["lit.plain_decimal"] += 1

    # ---- statement-level classification -----------------------------------------------------
    stmt_start = 0
    paren = 0
    stmt_has_eq = False
    for i, (k, v) in enumerate(toks):
        if k == "op" and v in "([{" and len(v) == 1:
            paren += 1
        elif k == "op" and v in ")]}" and len(v) == 1:
            paren -= 1
        if (k == "op" and v == ";") or (k == "ident" and v in ("begin", "end", "else", "generate", "endgenerate", "endcase")):
            stmt_start, stmt_has_eq = i + 1, False
            continue
        if k == "op" and v == "=":
            stmt_has_eq = True
        if k == "op" and v == "<=":
            # `<=` at paren depth 0 of a statement with no `=` before it is a nonblocking assign.
            first = vals[stmt_start] if stmt_start < n else ""
            in_if = first == "if"
            # `if (x) lhs <= rhs;` has the cond closed by now, so paren is back to base.
            if not stmt_has_eq and paren == 0 and first not in ("assign", "parameter", "localparam"):
                c["stmt.nonblocking_assign"] += 1
                if in_if:
                    c["stmt.nonblocking_under_if"] += 1
            else:
                c["expr.less_equal"] += 1

    # ---- unary vs. binary ---------------------------------------------------------------------
    for i, (k, v) in enumerate(toks):
        if k == "op" and v in ("&", "|", "^", "~&", "~|", "~^", "^~", "-", "+", "~", "!", "*", "/", "%"):
            p = toks[i - 1] if i else None
            is_value_before = p is not None and (
                (p[0] in VALUEISH and not (p[0] == "ident" and p[1] in KEYWORD_SET))
                or (p[0] == "op" and p[1] in (")", "]", "}"))
            )
            if v in ("~", "!"):
                c[f"expr.unary_{v}"] += 1
            elif not is_value_before:
                if v in ("&", "|", "^", "~&", "~|", "~^", "^~"):
                    c[f"expr.reduction_{v}"] += 1
                elif v in ("-", "+"):
                    c[f"expr.unary_{v}"] += 1
            else:
                c[f"expr.binary_{v}"] += 1
    for i in range(n - 1):
        if vals[i] == "{" and vals[i + 1] in ("<<", ">>"):
            c["expr.streaming"] += 1
        if vals[i] == "'" and vals[i + 1] == "(":
            c["expr.cast_tick"] += 1
    if re.search(r"(?:^|[^\w$])\{ *(?:\d+|\w+) *\{", norm):
        c["expr.replication"] += len(re.findall(r"(?:^|[^\w$])\{ *(?:\d+|\w+) *\{", norm))
    # Concat: `{` with a comma at its own depth.
    for i, v in enumerate(vals):
        if v == "{" and kinds[i] == "op":
            depth = 0
            for j in range(i, min(n, i + 4000)):
                if vals[j] == "{":
                    depth += 1
                elif vals[j] == "}":
                    depth -= 1
                    if depth == 0:
                        break
                elif vals[j] == "," and depth == 1:
                    c["expr.concat"] += 1
                    break

    # ---- selects ------------------------------------------------------------------------------
    stmt_first = 0
    for i, (k, v) in enumerate(toks):
        if k == "op" and v == ";":
            stmt_first = i + 1
            continue
        if not (k == "op" and v == "["):
            continue
        prev_ok = i > 0 and kinds[i - 1] == "ident" and vals[i - 1] not in KEYWORD_SET
        prev_sel = i > 0 and vals[i - 1] == "]"
        if not (prev_ok or prev_sel):
            continue
        # decl context: first token of the statement is a type keyword and no `=` yet.
        head = vals[stmt_first : i]
        if head and head[0] in DECL_START and "=" not in head:
            continue
        close = match_close(toks, i, "[", "]")
        inner = toks[i + 1 : close]
        ivals = [t[1] for t in inner]
        if "+:" in ivals:
            c["select.indexed_up"] += 1
        elif "-:" in ivals:
            c["select.indexed_down"] += 1
        elif ":" in ivals:
            const = all(t[0] in ("decimal", "based") or t[1] in (":", "+", "-", "*") for t in inner)
            c["select.part_const" if const else "select.part_symbolic"] += 1
        elif len(inner) == 1 and inner[0][0] in ("decimal", "based"):
            c["select.bit_const"] += 1
        else:
            c["select.bit_or_array_dynamic"] += 1

    # ---- declarations -------------------------------------------------------------------------
    for pat, key in [
        (r"typedef struct packed", "type.typedef_struct_packed"),
        (r"typedef struct (?!packed)", "type.typedef_struct_unpacked"),
        (r"typedef union packed", "type.typedef_union_packed"),
        (r"typedef enum", "type.typedef_enum"),
        (r"union soft", "type.union_soft"),
        (r"parameter type", "param.parameter_type"),
        (r"parameter int", "param.parameter_int"),
        (r"parameter logic", "param.parameter_logic"),
        (r"parameter [A-Za-z_]\w* =", "param.parameter_untyped"),
        (r"localparam int", "param.localparam_int"),
        (r"localparam logic", "param.localparam_logic"),
        (r"localparam [A-Za-z_]\w* =", "param.localparam_untyped"),
        (r"(?<!typedef )\b(?:logic|wire|reg|bit|int)(?: \[ [^\]]* \])* \[ [^\]]* \] \[", "type.packed_multidim"),
        (r"(?:logic|wire|reg|bit|int)(?: \[ [^\]]* \])* [A-Za-z_]\w* \[ [^\]]* \] ;", "type.unpacked_array_decl"),
        (r"\[ [A-Za-z_]\w* - 1 : 0 \]", "param.symbolic_width_decl"),
        (r"(?:input|output|inout) (?:logic|wire|reg|bit|int|signed)", "port.ansi_typed"),
        (r"(?:input|output) [A-Za-z_]\w*_t ", "port.aggregate_typed"),
        (r"\bwire (?:\[ [^\]]* \] )?[A-Za-z_]\w* =", "type.net_decl_with_init"),
        (r"(?<!localparam )(?<!parameter )\blogic (?:\[ [^\]]* \] )?[A-Za-z_]\w* =", "type.var_decl_with_init"),
        (r"typedef (?:logic|bit)(?: \[ [^\]]* \]){2,} ", "type.typedef_packed_array"),
        (r"typedef (?:logic|bit)(?: \[ [^\]]* \])? [A-Za-z_]\w* ;", "type.typedef_vector_1d"),
    ]:
        hits = len(re.findall(pat, norm))
        if hits:
            c[key] += hits
    for i in range(n - 2):
        if kinds[i] == "ident" and vals[i] not in KEYWORD_SET and vals[i + 1] == "." and kinds[i + 2] == "ident":
            c["expr.member_or_hier_access"] += 1
            if not re.search(r"(_in|_out|__u)$", vals[i]):
                c["hier.reference_other"] += 1
    for i in range(n - 1):
        if vals[i] == "#" and kinds[i + 1] in ("decimal", "real", "time"):
            c["timing.delay"] += 1
    for i in range(n - 2):
        if vals[i] == "::":
            c["scope.package_qualified"] += 1

    # ---- procedural spans, generate spans ------------------------------------------------------
    i = 0
    proc = [False] * n  # token index inside procedural/function/task/generate text
    while i < n:
        v = vals[i]
        if kinds[i] == "ident" and v in ("function", "task"):
            end = "end" + v
            j = i
            while j < n and vals[j] != end:
                j += 1
            for k2 in range(i, min(j + 1, n)):
                proc[k2] = True
            i = j + 1
            continue
        if kinds[i] == "ident" and v in SPAN_OPEN:
            j = i + 1
            if j < n and vals[j] == "@":
                j += 1
                if vals[j] == "(":
                    j = match_close(toks, j) + 1
                elif vals[j] == "*":
                    j += 1
            if j < n and vals[j] == "begin":
                depth, m = 0, j
                while m < n:
                    if vals[m] == "begin":
                        depth += 1
                    elif vals[m] == "end":
                        depth -= 1
                        if depth == 0:
                            break
                    m += 1
                j = m
            else:
                while j < n and vals[j] != ";":
                    j += 1
            for k2 in range(i, min(j + 1, n)):
                proc[k2] = True
            i = j + 1
            continue
        i += 1

    in_gen = False
    gen_stack: list[str] = []
    pending_gen: str | None = None
    for i, v in enumerate(vals):
        if kinds[i] != "ident" or proc[i]:
            continue
        if v == "generate":
            in_gen, gen_stack, pending_gen = True, [], None
            c["gen.region"] += 1
        elif v in ("endgenerate", "endmodule"):
            in_gen, gen_stack, pending_gen = False, [], None
        elif v in ("for", "if", "case"):
            region = "in_region" if in_gen else "bare_no_region"
            c[f"gen.{v}_{region}"] += 1
            if v == "for" and "for" in gen_stack:
                c["gen.for_nested"] += 1
            pending_gen = v
        elif v == "begin":
            # Named blocks and nesting are independent of the region delimiters.
            gen_stack.append(pending_gen or "plain")
            pending_gen = None
            if i + 1 < n and vals[i + 1] == ":":
                c["gen.labelled_block"] += 1
        elif v == "end" and gen_stack:
            gen_stack.pop()

    # ---- procedural statements ----------------------------------------------------------------
    for pat, key in [
        (r"unique case \(", "case.unique_case"),
        (r"unique casez \(", "case.unique_casez"),
        (r"unique casex \(", "case.unique_casex"),
        (r"unique0 case[zx]? \(", "case.unique0_case"),
        (r"priority case \(", "case.priority_case"),
        (r"priority casez \(", "case.priority_casez"),
        (r"priority casex \(", "case.priority_casex"),
        (r"(?:unique|unique0|priority) if \(", "if.qualified_if"),
        (r"else if \(", "if.else_if_chain"),
        (r"case[zx]? \([^;]*?\) inside", "case.case_inside"),
        (r"[A-Za-z_0-9']+ : case \(", "case.nested_case_in_arm"),
        (r"default :", "case.default_arm"),
        (r"for \( int [A-Za-z_]\w* =", "loop.for_int_decl"),
        (r"for \( genvar ", "gen.for_inline_genvar"),
        (r"[A-Za-z_]\w* \+\+ \)", "loop.postincrement_step"),
        (r"always @ \* ", "always.plain_star"),
        (r"always @ \( \* \)", "always.plain_paren_star"),
        (r"always @ \( ", "always.plain_sensitivity"),
        (r"always_comb [A-Za-z_]\w* \(", "always.comb_single_task_call"),
        (r"always_comb begin", "always.comb_begin"),
        (r"begin : [A-Za-z_]", "stmt.named_block"),
        (r"\bfunction automatic", "sub.function_automatic"),
        (r"\bfunction (?!automatic)", "sub.function_nonautomatic"),
        (r"\bfunction automatic void|\bfunction void", "sub.function_void"),
        (r"\btask automatic", "sub.task_automatic"),
        (r"\btask (?!automatic)", "sub.task_nonautomatic"),
        (r"\( \* [A-Za-z_]", "attr.attribute_instance"),
        (r"\# \( \.", "param.override_named"),
        (r"assert (?:property|final|\# 0)?", "assertion.assert_any"),
        (r"task automatic [A-Za-z_]\w* \( output logic [^;]*? output logic ", "sub.task_multi_output"),
        (r"function automatic [^;]*; logic ", "sub.function_with_locals"),
        (r"if \( [^;]*? \) [A-Za-z_]\w*__cv =", "if.mux_if_cv"),
    ]:
        hits = len(re.findall(pat, norm))
        if hits:
            c[key] += hits

    # ---- detectors needing a module walk -------------------------------------------------------
    if re.search(r"(?:^|; )(?:int|bit|byte|shortint|longint|integer) (?:\[ [^\]]* \] )?[A-Za-z_]\w* (?:;|=)", norm) or re.search(r"(?:input|output) (?:int|bit|byte|shortint|longint|integer)\b", norm):
        c["type.int_data_signal"] += 1
    # local variable inside an always_comb, e.g. `logic [..] for_fold_src_N;`
    if re.search(r"always_comb begin logic ", norm):
        c["stmt.local_var_in_always"] += 1
    if re.search(r"\b(?:and|or|nand|nor|xor|xnor|not|buf) (?:[A-Za-z_]\w* )?\( ", norm):
        # `or` occurs inside sensitivity lists as `x or negedge`, which has no `(` right after it.
        c["hier.gate_primitive"] += 1
    if len(re.findall(r"\bmodule [A-Za-z_]", norm)) > 1:
        c["hier.multi_module_file"] += 1

    # ---- sequential detail ---------------------------------------------------------------------
    hits = len(re.findall(r"\bif \( (?![^)]*rst)[^;]*? \) (?!mem_)[A-Za-z_]\w*(?: \[ [^\]]* \])? <=", norm))
    if hits:
        c["seq.flop_under_enable"] += hits
    for m in re.finditer(r"always_ff @ \( (?:pos|neg)edge \S+ \) (begin (.*?) end|[^;]*;)", norm):
        body_ = m.group(2) if m.group(2) is not None else m.group(1)
        lhs = re.findall(r"(?:^|; |\) |else )([A-Za-z_]\w*)(?: \[ [^\]]* \])? <=", body_)
        if any(not re.match(r"(mem_|memrd_)", x) for x in lhs) and "rst" not in body_:
            c["seq.flop_no_reset"] += 1
    for clk in re.findall(r"always_ff @ \( (?:pos|neg)edge ([A-Za-z_]\w*)", norm):
        if not clk.startswith("clk"):
            c["seq.clock_not_a_clk_port"] += 1

    # ---- sequential forms ---------------------------------------------------------------------
    module_clocks = 0
    for m in re.finditer(r"(always_ff|always) @ \( ([^)]*?) \)( begin( if \( (! )?([A-Za-z_]\w*) \))?)?", norm):
        kind, sens = m.group(1), m.group(2)
        parts = re.split(r" (?:or|,) ", sens)
        edges = [p.split() for p in parts]
        if not all(len(e) == 2 and e[0] in ("posedge", "negedge", "edge") for e in edges):
            continue
        clock_edge = edges[0][0]
        key = {1: "seq.single_edge", 2: "seq.edge_plus_async", 3: "seq.edge_plus_two_async"}.get(len(edges), "seq.many_edge")
        c[key] += 1
        c[f"seq.clock_{clock_edge}"] += 1
        if len(edges) >= 2:
            c[f"seq.async_{edges[1][0]}"] += 1
        if len(edges) == 1 and m.group(4) is not None:
            ident = m.group(6) or ""
            if "rst" in ident or "reset" in ident:
                c["seq.sync_reset_shape"] += 1
    # Per-module: distinct clocks; memory; FSM encodings and Moore/Mealy.
    for mod in re.finditer(r"module ([A-Za-z_]\w*)(.*?)endmodule", norm, re.S):
        body = mod.group(2)
        c["mod.modules"] += 1
        clocks = set(re.findall(r"always_ff @ \( posedge ([A-Za-z_]\w*)", body))
        if len(clocks) >= 2:
            c["seq.multi_clock_module"] += 1
            module_clocks += 1
        for bm in re.finditer(r"always_ff @ \( posedge clk_b or negedge rst_n_b \) begin if \( ! rst_n_b \) begin (.*?) end else begin (.*?) end end", body):
            stages = len(re.findall(r"<=", bm.group(2)))
            c["seq.cdc_domain_b_block"] += 1
            c["seq.cdc_stages_2" if stages == 2 else ("seq.cdc_stages_3plus" if stages > 2 else "seq.cdc_stages_1")] += 1
        if re.search(r"<= \d+'h[1-9a-f][0-9a-f]* ;", body):
            c["seq.nonzero_reset_or_literal_nba"] += 1
        memory_ids = set(re.findall(r"\bmem_(\d+) \[ 0 :", body))
        if memory_ids:
            c["seq.memory_module"] += 1
        for mid in memory_ids:
            if re.search(rf"\bassign [^;]*\bmem_{mid} \[", body):
                c["seq.mem_async_read"] += 1
            if re.search(rf"\bmem_{mid} \[ [^\]]* \] \[ [^\]]* \] <=", body):
                c["seq.mem_partial_write"] += 1
            if len(re.findall(rf"\bmem_{mid} \[ [^\]]* \] <=", body)) > 1:
                c["seq.mem_two_write_ports"] += 1
        for mm in re.finditer(r"always_ff @ \( posedge \S+ \) begin if \( [^;]*? \) (mem_\d+) \[ (.*?) \] <= [^;]*; (memrd_\d+) <= \1 \[ (.*?) \] ;", body):
            c["seq.memory_block"] += 1
            c["seq.memory_single_port" if mm.group(2) == mm.group(4) else "seq.memory_simple_dual_port"] += 1
        # FSMs
        fsm_ids = sorted(set(re.findall(r"localparam logic (?:\[ \d+ : 0 \] )?FSM(\d+)_S0 =", body)))
        for fid in fsm_ids:
            c["fsm.fsm"] += 1
            vals_ = re.findall(rf"localparam logic (?:\[ (\d+) : 0 \] )?FSM{fid}_S(\d+) = \d+ *'h ?([0-9a-f]+)", body)
            if not vals_:
                vals_ = [(w, s, v.split("h")[-1]) for w, s, v in re.findall(rf"localparam logic (?:\[ (\d+) : 0 \] )?FSM{fid}_S(\d+) = (\S+)", body)]
            pairs = sorted((int(s), int(v, 16)) for _, s, v in vals_)
            nstates = len(pairs)
            width = int(vals_[0][0]) + 1 if vals_[0][0] else 1
            if nstates and all(v == s for s, v in pairs) and all(v == (s ^ (s >> 1)) for s, v in pairs):
                c["fsm.encoding_binary_or_gray_ambiguous"] += 1
            elif all(v == 1 << s for s, v in pairs) and width == nstates:
                c["fsm.encoding_onehot"] += 1
            elif all(v == s for s, v in pairs):
                c["fsm.encoding_binary"] += 1
            elif all(v == (s ^ (s >> 1)) for s, v in pairs):
                c["fsm.encoding_gray"] += 1
            else:
                c["fsm.encoding_other"] += 1
            # Output decode: an always_comb that assigns fsm_<id> directly.
            for blk in re.finditer(rf"always_comb begin case \( fsm_state_{fid} \)(.*?)(?= always_|$)", body):
                b = blk.group(1)
                if re.search(rf"\bfsm_{fid} =", b):
                    c["fsm.mealy" if re.search(r": case \(", b) else "fsm.moore"] += 1
                    break

        # Header form.
        header, _, body_declarations = body.partition(";")
        hdr = header.strip()
        if hdr.startswith("# ("):
            c["hdr.parameter_port_list"] += 1
            depth = 0
            for idx, ch in enumerate(hdr):
                if ch == "(":
                    depth += 1
                elif ch == ")":
                    depth -= 1
                    if depth == 0:
                        hdr = hdr[idx + 1 :].strip()
                        break
        port_declarations = hdr
        if hdr in ("", "( )"):
            c["hdr.no_port_list"] += 1
        elif re.match(r"\( (?:input|output|inout)\b", hdr):
            c["hdr.ansi_ports"] += 1
        else:
            c["hdr.non_ansi_ports"] += 1
            declarations = []
            for statement in body_declarations.split(";"):
                declaration = statement.strip()
                if not re.match(r"(?:input|output|inout)\b", declaration):
                    break
                declarations.append(declaration)
            port_declarations = "; ".join(declarations)
        if re.search(r"\b(?:input|output)\b [A-Za-z_]\w*_t\b", port_declarations):
            c["hdr.aggregate_port"] += 1

    # ---- instances ----------------------------------------------------------------------------
    i = 0
    while i < n - 2:
        prev = vals[i - 1] if i else ";"
        if (
            kinds[i] == "ident" and vals[i] not in KEYWORD_SET and prev in (";", "end", "endgenerate", "generate", ")", "begin")
            and not proc[i]
        ):
            j = i + 1
            has_param = vals[j] == "#"
            if has_param:
                po = j + 1
                if vals[po] != "(":
                    i += 1
                    continue
                pc = match_close(toks, po)
                inner = vals[po + 1 : pc]
                if not inner:
                    c["inst.param_empty"] += 1
                elif inner[0] == ".":
                    c["inst.param_named"] += 1
                else:
                    c["inst.param_positional"] += 1
                j = pc + 1
            if j < n and kinds[j] == "ident" and vals[j] not in KEYWORD_SET:
                k2 = j + 1
                if k2 < n and vals[k2] == "[":
                    c["inst.array"] += 1
                    k2 = match_close(toks, k2, "[", "]") + 1
                if k2 < n and vals[k2] == "(":
                    pc = match_close(toks, k2)
                    if pc + 1 < n and vals[pc + 1] == ";":
                        c["inst.instances"] += 1
                        inner = toks[k2 + 1 : pc]
                        if not inner:
                            c["inst.no_ports"] += 1
                        else:
                            # split on top-level commas
                            items, cur, depth = [], [], 0
                            for t in inner:
                                if t[1] in "([{" and t[0] == "op":
                                    depth += 1
                                elif t[1] in ")]}" and t[0] == "op":
                                    depth -= 1
                                if t[1] == "," and depth == 0:
                                    items.append(cur)
                                    cur = []
                                else:
                                    cur.append(t)
                            items.append(cur)
                            for it in items:
                                iv = [t[1] for t in it]
                                if iv == [".*"]:
                                    c["inst.conn_wildcard"] += 1
                                elif iv and iv[0] == ".":
                                    if len(iv) == 2:
                                        c["inst.conn_implicit_name"] += 1
                                    elif iv[2:] == ["(", ")"]:
                                        c["inst.conn_named_unconnected"] += 1
                                    else:
                                        c["inst.conn_named"] += 1
                                else:
                                    c["inst.conn_positional"] += 1
                        i = pc + 1
                        continue
        i += 1
    # Compilation-unit items (before any `module`/`package`).
    if toks:
        depth = 0
        for i, v in enumerate(vals):
            if kinds[i] != "ident":
                continue
            if v in ("module", "package", "interface", "program", "primitive", "config"):
                depth += 1
            elif v in ("endmodule", "endpackage", "endinterface", "endprogram", "endprimitive", "endconfig"):
                depth -= 1
            elif v == "typedef" and depth == 0:
                c["scope.typedef_at_compilation_unit"] += 1
    return c


# ------------------------------------------------------------------------------------------------
# Self-test: every detector must FIRE on a positive and stay silent in a comment.
# ------------------------------------------------------------------------------------------------
FIXTURE = r"""
// always_latch casex $display `define inside enum      <- none of these may count
/* always_latch casex
   $display `define inside enum */
`default_nettype none
`define W 8
`ifdef W
`endif
`include "x.svh"
`timescale 1ns/1ps
typedef enum logic [1:0] {A, B} st_t;
typedef struct packed { logic [3:0] a; logic b; } s_t;
typedef union packed { logic [3:0] a; logic [3:0] b; } u_t;
typedef logic [3:0][7:0] arr_t;
typedef logic [3:0] vec_t;
package p; localparam int K = 1; parameter type T = logic; endpackage
import p::*;
interface ifc; logic x; modport m(input x); endinterface
primitive u(o, a); output o; input a; table 0 : 1; endtable endprimitive
module m #(parameter int W = 8, parameter logic [3:0] Q = 4'hf, parameter U = 2) (
    input  logic clk, input logic rst_n, input wire signed [3:0] sa, inout wire io,
    input  s_t si, output s_t so, output logic [W-1:0] oq
);
    (* keep *) logic [3:0] plain;
    assign #1 plain = mem_0[0];
    always_ff @(posedge gclk) begin if (en) noreset_q <= sa; end
    wire [3:0] x = si.a;
    wand wa; wor wo; tri t0; supply0 s0; uwire uw;
    const int ci = 1;
    bit b2; byte by; shortint si2; int ii; longint li; integer ig; time tt; real rr; reg rg;
    logic [7:0][3:0] pm;
    logic [7:0] mem_0 [0:15];
    logic [7:0] memrd_0;
    localparam logic [1:0] FSM0_S0 = 2'h0;
    localparam logic [1:0] FSM0_S1 = 2'h1;
    localparam logic [1:0] FSM0_S2 = 2'h3;
    localparam int LI = 3;
    logic [1:0] fsm_state_0, fsm_next_0; logic fsm_0;
    union soft { logic [7:0] w; logic [3:0] n; } u1;
    assign plain = sa + sa - sa * sa / sa % sa ** sa;
    assign plain = sa << 1 >> 1 <<< 1 >>> 1;
    assign plain = sa == sa != sa < sa > sa <= sa >= sa === sa !== sa ==? sa !=? sa;
    assign plain = &sa; assign plain = |sa; assign plain = ^sa;
    assign plain = ~&sa; assign plain = ~|sa; assign plain = ~^sa; assign plain = ^~sa;
    assign plain = !sa && sa || sa;
    assign plain = ~sa & sa | sa ^ sa;
    assign plain = sa -> sa; assign plain = sa <-> sa;
    assign plain = {<<{sa}}; assign plain = {>>{sa}};
    assign plain = sa inside {1, 2};
    assign plain = sa ? sa : sa;
    assign plain = {2{sa}}; assign plain = {sa, sa};
    assign plain = sa[0]; assign plain = sa[3:0]; assign plain = sa[0 +: 2]; assign plain = sa[3 -: 2];
    assign plain = sa[ii]; assign plain = int'(sa); assign plain = $signed(sa) + $clog2(8) + $bits(sa);
    assign plain = 8'sb1; assign plain = 4'b0?x1; assign plain = 4'hzz; assign plain = 'h1;
    assign plain = '0; assign plain = '1; assign plain = 1_000; assign plain = 4'o7; assign plain = 4'd9;
    always @* plain = 1;
    always @(*) plain = 1;
    always @(posedge clk) plain = 1;
    always_latch if (clk) plain = 1;
    always_comb begin
        logic [1:0] loc2;
        plain = 0; plain += 1; plain -= 1; plain *= 1; plain /= 1; plain %= 1;
        plain &= 1; plain |= 1; plain ^= 1; plain <<= 1; plain >>= 1; plain <<<= 1; plain >>>= 1;
        unique case (sa) default: plain = 0; endcase
        unique casez (sa) default: plain = 0; endcase
        unique0 case (sa) default: plain = 0; endcase
        priority case (sa) default: plain = 0; endcase
        priority casez (sa) default: plain = 0; endcase
        casex (sa) default: plain = 0; endcase
        case (sa) inside default: plain = 0; endcase
        case (sa) 1: case (sa) default: plain = 0; endcase default: plain = 0; endcase
        unique if (sa) plain = 1; else if (sa) plain = 2; else plain = 3;
        for (int i = 0; i < 3; i++) begin plain = 1; break; end
        foreach (pm[i]) plain = 1;
        while (0) plain = 1;
        do plain = 1; while (0);
        repeat (2) plain = 1;
        forever plain = 1;
        continue; return;
    end
    always_ff @(posedge clk or negedge rst_n) begin
        if (!rst_n) plain <= 4'h0;
        else plain <= sa;
    end
    always_ff @(negedge clk) plain <= 1;
    always_ff @(posedge clk or posedge rst_n) plain <= 1;
    always_ff @(posedge clk) begin
        if (!rst_n) plain <= 1;
    end
    always_ff @(posedge clk_b or negedge rst_n_b) begin
        if (!rst_n_b) begin
            flop_1 <= 1'h0;
            flop_2 <= 1'h0;
        end else begin
            flop_1 <= flop_0;
            flop_2 <= flop_1;
        end
    end
    always_ff @(posedge clk) begin
        if (rst_n) mem_0[sa] <= sa;
        memrd_0 <= mem_0[sa];
    end
    always_ff @(posedge rst_n) begin
        if (rst_n) mem_0[plain] <= sa;
        memrd_0 <= mem_0[sa];
    end
    always_comb begin
        case (fsm_state_0)
            FSM0_S0: case (sa) default: fsm_0 = 1'h0; endcase
            default: fsm_0 = 1'h0;
        endcase
    end
    localparam logic [1:0] FSM1_S0 = 2'h0;
    always_comb begin
        case (fsm_state_1)
            FSM1_S0: fsm_1 = 1'h0;
            default: fsm_1 = 1'h0;
        endcase
    end
    logic zz__cv;
    always_comb begin
        if (sa) zz__cv = sa;
        else zz__cv = sa;
    end
    function automatic logic f(input logic a); f = a; endfunction
    function automatic logic [3:0] cf(input logic a); logic [1:0] loc; loc = a; cf = loc; endfunction
    function logic g(input logic a); g = a; endfunction
    function void h(); endfunction
    task automatic t1(output logic o0, output logic o1, input logic a); o0 = a; o1 = a; endtask
    task t2(); endtask
    genvar g1;
    generate
        for (g1 = 0; g1 < 2; g1 = g1 + 1) begin : l1
            for (genvar g2 = 0; g2 < 2; g2 = g2 + 1) begin : l2
            end
        end
        if (W > 1) begin : c1 end else begin : c2 end
        case (W) 1: begin : c3 end default: begin : c4 end endcase
    endgenerate
    if (W > 2) begin : c5 end
    for (genvar g3 = 0; g3 < 2; g3++) begin : c6 end
    child #(.N(1)) u1i (.a(x), .b(), .c, .*);
    child #(4) u2i (x, y);
    child u3i ();
    child u4i [1:0] (.a(x));
    and g0 (x, y); not g2 (x, y);
    bind m child u5i ();
    alias x = y;
    assign plain = p::K;
    initial begin end
    assert property (@(posedge clk) x |-> ##1 y);
    assume property (x); cover property (x);
    assert (x); assert final (x); assert #0 (x);
    property pp; x; endproperty sequence ss; x; endsequence
endmodule
module m2 (a, b); input a; output b; endmodule
module m3; endmodule
"""
FIXTURE_EXPECT_ZERO = ["Generated"]
FIXTURE_MUST_FIRE = """
pp.`default_nettype pp.`define pp.`ifdef pp.`endif pp.`include pp.`timescale
kw.enum kw.typedef kw.struct kw.union kw.packed kw.soft type.typedef_struct_packed type.typedef_union_packed
type.typedef_enum type.typedef_packed_array type.typedef_vector_1d type.union_soft type.packed_multidim
type.unpacked_array_decl param.parameter_type param.parameter_int param.parameter_logic param.parameter_untyped
param.localparam_int param.localparam_logic param.symbolic_width_decl port.ansi_typed port.aggregate_typed
type.net_decl_with_init kw.signed kw.const kw.bit kw.byte kw.shortint kw.int kw.longint kw.integer kw.time kw.real kw.reg
kw.wand kw.wor kw.tri kw.supply0 kw.uwire kw.inout kw.package kw.import kw.interface kw.modport kw.primitive kw.table
scope.package_qualified scope.typedef_at_compilation_unit expr.member_or_hier_access
op.+ op.- op.* op./ op.% op.** op.<< op.>> op.<<< op.>>> op.== op.!= op.< op.> op.>= op.=== op.!== op.==? op.!=?
op.&& op.|| op.-> op.<-> op.? op.++ op.+= op.-= op.*= op./= op.%= op.&= op.|= op.^= op.<<= op.>>= op.<<<= op.>>>=
op.+: op.-: op.|-> op.##
expr.less_equal stmt.nonblocking_assign stmt.nonblocking_under_if
expr.reduction_& expr.reduction_| expr.reduction_^ expr.reduction_~& expr.reduction_~| expr.reduction_~^ expr.reduction_^~
expr.unary_~ expr.unary_! expr.binary_& expr.binary_|
expr.streaming expr.cast_tick expr.replication expr.concat kw.inside
select.bit_const select.part_const select.indexed_up select.indexed_down select.bit_or_array_dynamic
sys.$signed sys.$clog2 sys.$bits
lit.based_b lit.based_h lit.based_o lit.based_d lit.based_signed lit.based_unsized lit.contains_x lit.contains_z
lit.contains_wildcard_q lit.unbased_'0 lit.unbased_'1 lit.plain_decimal
always.plain_star always.plain_paren_star always.plain_sensitivity kw.always_latch kw.always_comb kw.always_ff
always.comb_begin case.unique_case case.unique_casez case.unique0_case case.priority_case case.priority_casez kw.casex
case.case_inside case.nested_case_in_arm case.default_arm if.qualified_if if.else_if_chain
loop.for_int_decl loop.postincrement_step kw.foreach kw.while kw.do kw.repeat kw.forever kw.break kw.continue kw.return
stmt.named_block seq.single_edge seq.edge_plus_async seq.clock_posedge seq.clock_negedge seq.async_negedge seq.async_posedge
seq.sync_reset_shape seq.memory_module seq.memory_block seq.memory_single_port seq.memory_simple_dual_port seq.multi_clock_module
seq.cdc_domain_b_block seq.cdc_stages_2 fsm.fsm fsm.mealy fsm.moore if.mux_if_cv sub.function_with_locals sub.task_multi_output hdr.no_port_list hdr.non_ansi_ports sub.function_automatic sub.function_nonautomatic sub.function_void sub.task_automatic sub.task_nonautomatic
gen.region gen.for_in_region gen.for_nested gen.if_in_region gen.case_in_region gen.labelled_block gen.for_inline_genvar
gen.if_bare_no_region gen.for_bare_no_region
inst.instances inst.param_named inst.param_positional inst.conn_named inst.conn_named_unconnected inst.conn_implicit_name
inst.conn_wildcard inst.conn_positional inst.no_ports inst.array param.override_named
hdr.parameter_port_list hdr.ansi_ports mod.modules
timing.delay hier.reference_other seq.flop_under_enable seq.flop_no_reset seq.mem_async_read seq.clock_not_a_clk_port type.int_data_signal stmt.local_var_in_always hier.gate_primitive hier.multi_module_file kw.and kw.not kw.bind kw.alias kw.initial kw.assert kw.assume kw.cover kw.property kw.sequence kw.endproperty
attr.attribute_instance assertion.assert_any
""".split()


def selftest() -> int:
    stripped = strip_comments(FIXTURE)
    assert "always_latch casex" not in stripped, "comment body survived"
    c = analyze(stripped)
    # Comment payloads above appear in code only via real statements below, so re-test on a pure comment.
    only_comment = strip_comments("// always_latch casex $display `define\n/* enum inside */\nmodule m; endmodule\n")
    oc = analyze(only_comment)
    for bad in ("kw.always_latch", "kw.casex", "sys.$display", "pp.`define", "kw.enum", "kw.inside"):
        assert oc[bad] == 0, f"comment hit counted: {bad}"
    assert oc["mod.modules"] == 1, "denominator detector dead"
    # Identifiers must not count as keywords.
    idc = analyze("module m; wire and_0; wire case_mux_1; wire for_fold_or_2; wire not_3; endmodule")
    for bad in ("kw.and", "kw.case", "kw.for", "kw.not", "kw.or"):
        assert idc[bad] == 0, f"identifier counted as keyword: {bad}"
    dead = [k for k in FIXTURE_MUST_FIRE if c[k] == 0]
    if dead:
        print("SELFTEST FAIL: detectors that did not fire:", dead)
        return 1
    # The same source must fail when a recognized form has no inventory row.
    sample = analyze("module sample(input logic a); endmodule")
    port_label = "ANSI typed port"
    assert emitted_inventory(sample, F)[port_label]
    without_port = [row for row in F if row[1] != port_label]
    try:
        emitted_inventory(sample, without_port)
    except SystemExit as error:
        assert "port.ansi_typed" in str(error), error
    else:
        raise AssertionError("inventory check accepted a detected port without its row")
    # `endfunction ` / `endtask ` must not read as a non-automatic function or task.
    na = analyze("module m; function automatic logic f(input logic a); f = a; endfunction task automatic t(output logic o); o = 1; endtask wire w; endmodule")
    assert na["sub.function_nonautomatic"] == 0 and na["sub.task_nonautomatic"] == 0, dict(na)
    # Moving an aggregate port declaration into the body preserves its type.
    for form, header in (
        ("ansi_ports", "(input aggregate_t a);"),
        ("non_ansi_ports", "(a); input aggregate_t a;"),
    ):
        counts = analyze(f"typedef logic [3:0] aggregate_t; module m {header} endmodule")
        assert counts[f"hdr.{form}"] == 1 and counts["hdr.aggregate_port"] == 1, dict(counts)
    argument = analyze("module m(a); input logic a; function void f(input aggregate_t x); endfunction endmodule")
    assert argument["hdr.aggregate_port"] == 0, dict(argument)
    # Optional generate delimiters affect the region counters, not block scope.
    constructs = (
        "for (genvar i = 0; i < 2; i++) begin : outer "
        "for (genvar j = 0; j < 2; j++) begin : inner end end "
        "if (1) begin : selected end else begin : unused end "
        "case (1) 1: begin : one end default: begin : other end endcase"
    )
    procedural = "always_comb begin : procedure if (a) begin : decision q = d; end end"
    for form, begin, end, other in (
        ("in_region", "generate", "endgenerate", "bare_no_region"),
        ("bare_no_region", "", "", "in_region"),
    ):
        counts = analyze(f"module m; {begin} {constructs} {end} {procedural} endmodule")
        for kind, expected in (("for", 2), ("if", 1), ("case", 1)):
            assert counts[f"gen.{kind}_{form}"] == expected, dict(counts)
            assert counts[f"gen.{kind}_{other}"] == 0, dict(counts)
        assert counts["gen.for_nested"] == 1 and counts["gen.labelled_block"] == 6, dict(counts)
    # localparam with an initializer is not a variable initializer; memory and reset are not enables.
    lp = analyze("module m; localparam logic [1:0] A = 2'h0; always_ff @(posedge clk or negedge rst_n) begin if (!rst_n) q <= 1'h0; else q <= d; end "
                 "always_ff @(posedge clk) begin if (we) mem_0[a] <= d; memrd_0 <= mem_0[b]; end endmodule")
    assert lp["type.var_decl_with_init"] == 0, dict(lp)
    assert lp["seq.flop_under_enable"] == 0 and lp["seq.flop_no_reset"] == 0, dict(lp)
    assert lp["hier.reference_other"] == 0 and lp["timing.delay"] == 0, dict(lp)
    # `<=` must split correctly in both directions.
    d = analyze("module m; assign a = b <= c; always_ff @(posedge k) begin if (x) q <= d; r <= e; end endmodule")
    assert d["expr.less_equal"] == 1 and d["stmt.nonblocking_assign"] == 2, dict(d)
    # Mem kinds split.
    e = analyze("module m; logic [7:0] mem_0 [0:3]; always_ff @(posedge k) begin if (w) mem_0[a] <= d; memrd_0 <= mem_0[a]; end "
                "always_ff @(posedge k) begin if (w) mem_0[a] <= d; memrd_0 <= mem_0[b]; end endmodule")
    assert e["seq.memory_single_port"] == 1 and e["seq.memory_simple_dual_port"] == 1, dict(e)
    # A memory identifier is local to its module.
    single_body = "logic [15:0] mem_0 [0:3]; always_ff @(posedge k) if (w) mem_0[a] <= d;"
    separate = analyze(f"module first; {single_body} endmodule module second; {single_body} endmodule")
    assert separate["seq.memory_module"] == 2 and separate["seq.mem_two_write_ports"] == 0, dict(separate)
    explicit = analyze(
        f"module continuous_read; {single_body} assign q = mem_0[b]; endmodule "
        "module byte_write; logic [15:0] mem_0 [0:3]; "
        "always_ff @(posedge k) if (w) mem_0[a][7:0] <= d; endmodule "
        f"module full_ports; {single_body} always_ff @(posedge k) if (w) mem_0[b] <= e; endmodule"
    )
    assert [explicit[key] for key in ("seq.mem_async_read", "seq.mem_partial_write", "seq.mem_two_write_ports")] == [1, 1, 1], dict(explicit)
    # FSM encodings.
    for txt, key in [
        ("0,1,2", "fsm.encoding_binary"),
        ("0,1,3", "fsm.encoding_gray"),
    ]:
        vs = txt.split(",")
        decl = " ".join(f"localparam logic [1:0] FSM0_S{i} = 2'h{v};" for i, v in enumerate(vs))
        f = analyze(f"module m; {decl} endmodule")
        assert f[key] == 1, (key, dict(f))
    h = analyze("module m; localparam logic [2:0] FSM0_S0 = 3'h1; localparam logic [2:0] FSM0_S1 = 3'h2; localparam logic [2:0] FSM0_S2 = 3'h4; endmodule")
    assert h["fsm.encoding_onehot"] == 1, dict(h)
    if LRM_ANNEX_B.exists():
        parity = keyword_parity()
        assert parity == (0, 0), f"keyword list disagrees with LRM Annex B: {parity}"
        print(f"keyword list == LRM 2023 Annex B Table B.1 ({len(KEYWORDS)} keywords)")
    print(f"selftest OK: {len(FIXTURE_MUST_FIRE)} detectors fired on the positive fixture; comment/identifier negatives clean")
    return 0


def keyword_parity():
    txt = LRM_ANNEX_B.read_text()
    tail = txt.split("Table B.1", 2)[-1] if txt.count("Table B.1") >= 2 else txt
    words = set()
    for line in tail.splitlines():
        s = line.strip()
        if re.fullmatch(r"[a-z][a-z0-9_]*", s):
            words.add(s)
    return (len(words - KEYWORD_SET), len(KEYWORD_SET - words))


# ------------------------------------------------------------------------------------------------
# Corpus generation
# ------------------------------------------------------------------------------------------------
def run_anvil(args, outdir: pathlib.Path):
    outdir.mkdir(parents=True, exist_ok=True)
    t0 = time.time()
    p = subprocess.run(["nice", "-n", "15", str(BIN), *args, "--out", str(outdir)],
                       stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, timeout=RUN_TIMEOUT_S, cwd=ROOT)
    return p.returncode, round(time.time() - t0, 3), p.stderr.decode(errors="replace")[-400:]


def dir_bytes(d: pathlib.Path) -> int:
    return sum(f.stat().st_size for f in d.rglob("*.sv")) if d.exists() else 0


def build() -> None:
    subprocess.run(["cargo", "build", "--release", "--bin", "anvil", "--quiet"], cwd=ROOT, check=True, timeout=1800)


def generate() -> int:
    assert BIN.exists(), BIN
    shutil.rmtree(CORPUS, ignore_errors=True)
    CFG_DIR.mkdir(parents=True, exist_ok=True)
    for name, config in hunt_sweep.derive_all(BIN, list(hunt_sweep.PROFILES)).items():
        (CFG_DIR / f"{name}.json").write_text(json.dumps(config))
    cfgs = sorted(CFG_DIR.glob("*.json"))
    assert len(cfgs) == 11, f"expected 11 profile configs, found {len(cfgs)}"
    log = []
    total = 0
    for cfg in cfgs:
        prof = cfg.stem
        for seed in SEEDS:
            d = CORPUS / "dut" / prof / f"seed_{seed:03d}"
            if not any(d.glob("*.sv")):
                rc, dt, err = run_anvil(["--seed", str(seed), "--config", str(cfg)], d)
            else:
                rc, dt, err = 0, None, ""
            total += dir_bytes(d)
            log.append({"lane": "dut", "profile": prof, "seed": seed, "rc": rc, "t": dt, "stderr": err if rc else ""})
            if total > CORPUS_BYTE_BUDGET:
                raise SystemExit(f"corpus byte budget exceeded at {prof}/{seed}")
    for lane, extra_variants in (
        ("microdesign", {"default": [], "n12": ["--lane-n-params", "12"]}),
        ("frontend", {"default": [], "n12c5": ["--lane-n-params", "12", "--lane-n-children", "5"]}),
    ):
        for vname, extra in extra_variants.items():
            for seed in LANE_SEEDS:
                d = CORPUS / lane / vname / f"seed_{seed:03d}"
                if not any(d.glob("*.sv")):
                    rc, dt, err = run_anvil(["--artifact", lane, "--seed", str(seed), *extra], d)
                else:
                    rc, dt, err = 0, None, ""
                log.append({"lane": lane, "profile": vname, "seed": seed, "rc": rc, "t": dt, "stderr": err if rc else ""})
    (HERE / "generate_log.json").write_text(json.dumps(log, indent=0))
    bad = [r for r in log if r["rc"] != 0]
    print(f"runs={len(log)} failed={len(bad)} sv_bytes={total}")
    for r in bad:
        print("FAILED", r)
    return 0


# Each sweep row sets ONE knob group on top of a base. Bases: flat default, and a small hierarchy.
HIER_BASE = {"min_hierarchy_depth": 1, "max_hierarchy_depth": 2, "min_child_instances_per_module": 2,
             "max_child_instances_per_module": 2, "flop_prob": 0.3}
SWEEP_ROWS = {
    "base": {},
    "flop_prob=0": {"flop_prob": 0.0},
    "flop_prob=1": {"flop_prob": 1.0},
    "comb_mux_prob=1": {"comb_mux_prob": 1.0},
    "priority_encoder_prob=1": {"priority_encoder_prob": 1.0},
    "case_mux_prob=1": {"case_mux_prob": 1.0},
    "casez_mux_prob=1": {"casez_mux_prob": 1.0},
    "for_fold_prob=1": {"for_fold_prob": 1.0},
    "width_parameterization_prob=1": {"width_parameterization_prob": 1.0},
    "aggregate_prob=1": {"aggregate_prob": 1.0},
    "aggregate_array_prob=1": {"aggregate_array_prob": 1.0},
    "aggregate_prob+array=1": {"aggregate_prob": 1.0, "aggregate_array_prob": 1.0},
    "soft_union_slice_prob=1,sv2023": {"soft_union_slice_prob": 1.0, "sv_version": "2023"},
    "soft_union_slice_prob=1,sv2012": {"soft_union_slice_prob": 1.0, "sv_version": "2012"},
    "sv_version=2017": {"sv_version": "2017"},
    "function_emit_prob=1": {"function_emit_prob": 1.0},
    "generate_loop_emit_prob=1": {"generate_loop_emit_prob": 1.0},
    "nested_generate_loop_emit_prob=1": {"nested_generate_loop_emit_prob": 1.0},
    "task_emit_prob=1": {"task_emit_prob": 1.0},
    "cone_function_emit_prob=1": {"cone_function_emit_prob": 1.0},
    "multi_output_task_emit_prob=1": {"multi_output_task_emit_prob": 1.0},
    "mux_if_emit_prob=1": {"mux_if_emit_prob": 1.0, "comb_mux_prob": 0.5},
    "case_mux_if_emit_prob=1": {"case_mux_if_emit_prob": 1.0, "case_mux_prob": 0.5},
    "casez_mux_if_emit_prob=1": {"casez_mux_if_emit_prob": 1.0, "casez_mux_prob": 0.5},
    "unique_case_prob=1": {"unique_case_prob": 1.0, "case_mux_prob": 0.5, "casez_mux_prob": 0.5},
    "priority_case_prob=1": {"priority_case_prob": 1.0, "case_mux_prob": 0.5, "casez_mux_prob": 0.5},
    "memory_prob=1": {"memory_prob": 1.0},
    "fsm_prob=1": {"fsm_prob": 1.0},
    "fsm_prob=1,mealy=1": {"fsm_prob": 1.0, "fsm_mealy_prob": 1.0},
    "multi_clock_prob=1": {"multi_clock_prob": 1.0},
    "multi_clock_prob=1,cdc_stages=4": {"multi_clock_prob": 1.0, "cdc_synchronizer_stages": 4},
    "use_async_reset=false": {"use_async_reset": False},
    "dynamic_decision_operand_prob=1": {"dynamic_decision_operand_prob": 1.0},
    "slice_read_source_prob=1": {"slice_read_source_prob": 1.0},
    "aggregate=1,width8": {"aggregate_prob": 1.0, "min_width": 8, "max_width": 8},
    "aggregate=1,array=1,width8": {"aggregate_prob": 1.0, "aggregate_array_prob": 1.0, "min_width": 8, "max_width": 8},
    "aggregate=1,array=1,width1": {"aggregate_prob": 1.0, "aggregate_array_prob": 1.0, "min_width": 1, "max_width": 1},
    "aggregate_array_prob=1,width8": {"aggregate_array_prob": 1.0, "min_width": 8, "max_width": 8},
    "width_param=1,aggregate=1": {"width_parameterization_prob": 1.0, "aggregate_prob": 1.0},
    "multi_clock=1,flop=1,width1": {"multi_clock_prob": 1.0, "flop_prob": 1.0, "min_width": 1, "max_width": 1},
    "multi_clock=1,flop=1,width1,cdc=4": {"multi_clock_prob": 1.0, "flop_prob": 1.0, "min_width": 1, "max_width": 1, "cdc_synchronizer_stages": 4},
    "library_prob=0": {"library_prob": 0.0},
    "library_prob=1": {"library_prob": 1.0},
    "hierarchy_child_source_mode=on-demand": {"hierarchy_child_source_mode": "on-demand"},
    "hierarchy_parent_cone_instance_prob=1": {"hierarchy_parent_cone_instance_prob": 1.0},
    "hierarchy_registered_sibling_route_prob=1": {"hierarchy_registered_sibling_route_prob": 1.0},
    "hierarchy_registered_child_input_cone_prob=1": {"hierarchy_registered_child_input_cone_prob": 1.0},
    "hierarchy_parent_flop_prob=1": {"hierarchy_parent_flop_prob": 1.0},
    "construction_strategy=sequential": {"construction_strategy": "sequential"},
    "construction_strategy=shuffled": {"construction_strategy": "shuffled"},
    "identity_mode=relaxed": {"identity_mode": "relaxed"},
    "factorization_level=none": {"factorization_level": "none"},
    "bisimulation+all_module_dedup": {"bisimulation_flop_merge": True, "hierarchy_module_dedup": True, "hierarchy_semantic_module_dedup": True, "hierarchy_sequential_module_dedup": True},
}


def sweep() -> int:
    shutil.rmtree(SWEEP, ignore_errors=True)
    base_cfg = json.loads((CFG_DIR / "default.json").read_text())
    (SWEEP / "cfg").mkdir(parents=True, exist_ok=True)
    log = []
    for base_name, base_over in (("flat", {}), ("hier", HIER_BASE)):
        for row, over in SWEEP_ROWS.items():
            cfg = dict(base_cfg)
            cfg.update(base_over)
            unknown = set(over) - set(cfg)
            assert not unknown, f"sweep row {row} sets a key the dumped config lacks: {unknown}"
            cfg.update(over)
            slug = re.sub(r"[^A-Za-z0-9_.-]+", "_", f"{base_name}__{row}")
            cf = SWEEP / "cfg" / f"{slug}.json"
            cf.write_text(json.dumps(cfg))
            for seed in SWEEP_SEEDS:
                d = SWEEP / "out" / slug / f"seed_{seed:03d}"
                if not any(d.glob("*.sv")):
                    rc, dt, err = run_anvil(["--seed", str(seed), "--config", str(cf)], d)
                else:
                    rc, dt, err = 0, None, ""
                log.append({"base": base_name, "row": row, "seed": seed, "rc": rc, "t": dt, "stderr": err if rc else "", "slug": slug})
    (HERE / "sweep_log.json").write_text(json.dumps(log, indent=0))
    bad = [r for r in log if r["rc"] != 0]
    print(f"sweep runs={len(log)} failed={len(bad)}")
    for r in bad[:20]:
        print("FAILED", r["slug"], r["seed"], r["rc"], r["stderr"][:200])
    return 0


# ------------------------------------------------------------------------------------------------
# Source-side reading (a): what can the emitter write, derived mechanically from string literals.
# ------------------------------------------------------------------------------------------------
def rust_string_literals(path: pathlib.Path):
    src = path.read_text()
    src = src.split("#[cfg(test)]", 1)[0]
    # strip rust comments (string-aware)
    out, i, n = [], 0, len(src)
    lits = []
    while i < n:
        ch = src[i]
        if src.startswith("//", i):
            j = src.find("\n", i)
            i = n if j < 0 else j
        elif src.startswith("/*", i):
            i = src.find("*/", i) + 2
        elif ch == '"':
            j, buf = i + 1, []
            while src[j] != '"':
                if src[j] == "\\":
                    buf.append({"n": "\n", "t": "\t", '"': '"', "\\": "\\"}.get(src[j + 1], src[j + 1]))
                    j += 2
                else:
                    buf.append(src[j])
                    j += 1
            lits.append("".join(buf))
            i = j + 1
        elif ch == "'" and i + 2 < n and (src[i + 2] == "'" or (src[i + 1] == "\\" and src[i + 3] == "'")):
            i += 3 if src[i + 2] == "'" else 4
        else:
            i += 1
    return lits


def source_vocab(paths):
    """SV tokens that appear in the Rust string literals of `paths` (format placeholders removed)."""
    kw, ops, sysf, pp = collections.Counter(), collections.Counter(), collections.Counter(), collections.Counter()
    for p in paths:
        for lit in rust_string_literals(p):
            t = lit.replace("{{", "\x01").replace("}}", "\x02")
            t = re.sub(r"\{[^{}]*\}", " PLACEHOLDER ", t)
            t = t.replace("\x01", "{").replace("\x02", "}")
            for k, v in tokenize(t):
                if k == "ident" and v in KEYWORD_SET:
                    kw[v] += 1
                elif k == "op" and v not in PUNCT:
                    ops[v] += 1
                elif k == "system":
                    sysf[v] += 1
                elif k == "directive":
                    pp[v] += 1
    return kw, ops, sysf, pp


GATE_OPS_RE = re.compile(r"pub enum GateOp \{(.*?)\n\}", re.S)


def gate_kinds_from_emitter():
    """(GateOp variant -> wire-name prefix), read off the emitter's gate_kind_name()."""
    src = (ROOT / "src/emit/sv.rs").read_text()
    m = re.search(r"fn gate_kind_name\(op: GateOp\).*?\n\}\n", src, re.S)
    assert m, "gate_kind_name not found"
    pairs = re.findall(r'^\s*((?:ForFoldKind::)?[A-Za-z]+)(?: \{[^}]*\})? => "([a-z_]+)"', m.group(0), re.M)
    assert len(pairs) >= 20, pairs
    return pairs


def gate_variants_from_ir():
    src = (ROOT / "src/ir/types.rs").read_text()
    m = GATE_OPS_RE.search(src)
    assert m, "GateOp enum not found"
    body = re.sub(r"//.*", "", m.group(1))
    body = re.sub(r"\{[^}]*\}", "", body)
    return re.findall(r"^\s*([A-Z][A-Za-z]+)\s*,?", body, re.M)


# ------------------------------------------------------------------------------------------------
# Scan
# ------------------------------------------------------------------------------------------------
def scan_files(paths: list[str]) -> int:
    if not paths:
        raise SystemExit("scan-files expects at least one SystemVerilog source")
    occurrences = scan_source_files(paths)
    print(json.dumps({"files": len(paths), "occurrences": occurrences}, sort_keys=True))
    return 0


def scan_source_files(paths: list[str]) -> collections.Counter:
    occurrences = collections.Counter()
    for path in paths:
        source = pathlib.Path(path).read_text()
        occurrences.update(analyze(strip_comments(source)))
    return occurrences


def scan_artifact(d: pathlib.Path):
    """Analyze one artifact dir: returns (Counter over the whole design, file count, stripped bytes, raw bytes)."""
    tot: collections.Counter = collections.Counter()
    files = sorted(d.glob("*.sv"))
    if len(files) > 1:
        tot["hier.multi_file_design"] += 1
    raw = stripped_bytes = 0
    for f in files:
        src = f.read_text()
        raw += len(src)
        nonheader = [l for l in re.findall(r"//[^\n]*|/\*.*?\*/", src, re.S) if not l.startswith("// Generated by anvil")]
        if nonheader:
            tot["attr.comment_other_than_header"] += len(nonheader)
        stripped = strip_comments(src)
        assert "Generated" not in stripped, f"comment survived stripping in {f}"
        stripped_bytes += len(stripped)
        c = analyze(stripped)
        assert c["kw.module"] >= 1 and c["kw.endmodule"] == c["kw.module"], f"module/endmodule mismatch in {f}"
        tot.update(c)
        for name in re.findall(r"\b([a-z][a-z_]*?)_\d+\b", stripped):
            tot[f"wire.{name}"] += 1
    return tot, len(files), stripped_bytes, raw


def scan_group(root: pathlib.Path):
    """root/<profile>/seed_*/ -> dict of per-profile stats."""
    per: dict[str, dict] = {}
    for pdir in sorted(p for p in root.iterdir() if p.is_dir()):
        arts = sorted(pdir.glob("seed_*"))
        presence: collections.Counter = collections.Counter()
        occurrences: collections.Counter = collections.Counter()
        files = stripped = raw = 0
        keysets = []
        sizes = []
        for a in arts:
            if not any(a.glob("*.sv")):
                continue
            c, nf, sb, rb = scan_artifact(a)
            files += nf
            stripped += sb
            raw += rb
            occurrences.update(c)
            keysets.append(set(c))
            sizes.append(sb)
            for k in c:
                presence[k] += 1
        per[pdir.name] = {
            "artifacts": sum(1 for a in arts if any(a.glob("*.sv"))),
            "files": files,
            "stripped_bytes": stripped,
            "raw_bytes": raw,
            "presence": dict(presence),
            "occurrences": dict(occurrences),
            "keysets": keysets,
            "sizes": sizes,
        }
    return per


# Reading (a): constructs read off src/emit/sv.rs, with the site and the gating knob that the source
# shows. `corpus_id` is what must fire in the corpus for the reading to be confirmed. Line numbers
# re-resolved at scan time by the anchor text so they cannot go stale silently.
EMITTER_CLAIMS = [
    # (claim, corpus_id, anchor substring in src/emit/sv.rs, gate per source)
    ("module header without params", "kw.module", 'writeln!(out, "module {} (", m.name)', "always"),
    ("`#(parameter int W=..)` width parameter", "param.parameter_int", 'WidthParameterType::Int => "int "', "width_parameterization_prob and width_parameter_type int"),
    ("ANSI `input logic [..]` port", "port.ansi_typed", 'input  logic {} {}', "always"),
    ("aggregate-typed port", "hdr.aggregate_port", 'input  {} {}', "aggregate_prob / aggregate_array_prob"),
    ("`typedef struct packed`", "type.typedef_struct_packed", 'typedef struct packed {{', "aggregate_prob"),
    ("`typedef logic [N][W]` packed array", "type.typedef_packed_array", 'typedef logic [{}:0]{} {};', "aggregate_array_prob"),
    ("aggregate field access `.f`", "expr.member_or_hier_access", 'format!(".{field}")', "aggregate_prob"),
    ("boundary alias `wire [..] x = port.f`", "type.net_decl_with_init", 'wire {} {} = {}{};', "aggregate_prob / aggregate_array_prob"),
    ("unpacked-depth memory array", "type.unpacked_array_decl", 'logic {} mem_{} [0:{}];', "memory_prob"),
    ("`union soft` overlay", "type.union_soft", 'union soft {{ logic {} w; logic {} n; }} {}__u;', "soft_union_slice_prob AND sv_version=2023"),
    ("`function automatic` (single gate)", "sub.function_automatic", '__f"', "function_emit_prob"),
    ("`function automatic` (multi-gate cone)", "sub.function_automatic", '__cf"', "cone_function_emit_prob"),
    ("`task automatic` single output", "sub.task_automatic", 'task automatic {}({});', "task_emit_prob"),
    ("`task automatic` multi output", "sub.task_multi_output", '__mt"', "multi_output_task_emit_prob"),
    ("`genvar` + `generate for` single level", "gen.for_in_region", 'begin : {label}', "generate_loop_emit_prob"),
    ("nested `generate for` two level", "gen.for_nested", 'begin : {outer_label}', "nested_generate_loop_emit_prob"),
    ("`always_comb` if/else from 2:1 mux", "if.mux_if_cv", 'if ({sel}) {cv} = {a};', "mux_if_emit_prob"),
    ("`if`/`else if` chain from CaseMux/CasezMux", "if.else_if_chain", '"else if"', "case_mux_if_emit_prob / casez_mux_if_emit_prob"),
    ("`always_comb case`", "kw.case", '{case_qualifier}case ({sel})', "case_mux_prob"),
    ("`always_comb casez` with `?` pattern", "kw.casez", '{case_qualifier}casez ({sel})', "casez_mux_prob"),
    ("`?` in casez literal", "lit.contains_wildcard_q", "'?'", "casez_mux_prob"),
    ("`for (int i...)` over packed chunks with `+:`", "loop.for_int_decl", 'for (int i = 0; i < {trip_count}; i++) begin', "for_fold_prob"),
    ("`i++`", "loop.postincrement_step", 'i++', "for_fold_prob"),
    ("indexed part-select `[(i*W) +: W]`", "select.indexed_up", '+: {chunk_width}]', "for_fold_prob (also generate-loop lanes)"),
    ("named-port instance", "inst.conn_named", '.{}({})', "hierarchy knobs"),
    ("unconnected named output `.o()`", "inst.conn_named_unconnected", '.{}()', "hierarchy knobs"),
    ("`#(.W(n))` parameter override", "param.override_named", '{} #({}) {} (', "width_parameterization + hierarchy"),
    ("`always_ff @(posedge c or negedge r)`", "seq.edge_plus_async", 'always_ff @(posedge {} or negedge {}) begin', "flop_prob (always async-low)"),
    ("`always_ff @(posedge c)` memory", "seq.single_edge", 'always_ff @(posedge {}) begin', "memory_prob"),
    ("memory write `if (we) mem[a] <= d`", "seq.memory_block", 'if ({}) mem_{}[{}] <= {};', "memory_prob"),
    ("`localparam logic` FSM state", "param.localparam_logic", 'localparam logic {} {} = {};', "fsm_prob"),
    ("nested `case` Moore/Mealy FSM", "case.nested_case_in_arm", '{}: case ({})', "fsm_prob"),
    ("Mealy output decode", "fsm.mealy", 'if let Some(mealy) = fsm.mealy_outputs.as_ref()', "fsm_mealy_prob"),
    ("Moore output decode", "fsm.moore", 'fsm.outputs[s as usize]', "fsm_prob"),
    ("reduction `&(x)`", "expr.reduction_&", 'RedAnd => format!("&({})", a(0))', "gate_reduce_weight"),
    ("reduction `|(x)`", "expr.reduction_|", 'RedOr => format!("|({})", a(0))', "gate_reduce_weight"),
    ("reduction `^(x)`", "expr.reduction_^", 'RedXor => format!("^({})", a(0))', "gate_reduce_weight"),
    ("replication `{N{x}}`", "expr.replication", '{{{}{{{}}}}}', "one-hot mux / gate_struct_weight"),
    ("concat `{a, b}`", "expr.concat", 'format!("{{{}}}", parts.join(", "))', "gate_struct_weight"),
    ("bit select `x[i]`", "select.bit_const", 'format!("{src}[{hi}]")', "gate_struct_weight"),
    ("part select `x[h:l]`", "select.part_const", 'format!("{src}[{hi}:{lo}]")', "gate_struct_weight"),
    ("ternary", "op.?", 'Mux => format!("({}) ? ({}) : ({})", a(0), a(1), a(2))', "comb_mux_prob"),
    ("`<<`", "op.<<", 'Shl => format!("{} << {}", a(0), a(1))', "gate_shift_weight"),
    ("`>>`", "op.>>", 'Shr => format!("{} >> {}", a(0), a(1))', "gate_shift_weight"),
    ("`*`", "op.*", 'Mul => joined(" * ")', "gate_arith_weight"),
    ("`-`", "op.-", 'Sub => format!("{} - {}", a(0), a(1))', "gate_arith_weight"),
    ("`+`", "op.+", 'Add => joined(" + ")', "gate_arith_weight"),
    ("`==`", "op.==", 'Eq => format!("{} == {}", a(0), a(1))', "gate_compare_weight"),
    ("`!=`", "op.!=", 'Neq => format!("{} != {}", a(0), a(1))', "gate_compare_weight"),
    ("`<`", "op.<", 'Lt => format!("{} < {}", a(0), a(1))', "gate_compare_weight"),
    ("`>`", "op.>", 'Gt => format!("{} > {}", a(0), a(1))', "gate_compare_weight"),
    ("`<=` as comparison", "expr.less_equal", 'Le => format!("{} <= {}", a(0), a(1))', "gate_compare_weight"),
    ("`>=`", "op.>=", 'Ge => format!("{} >= {}", a(0), a(1))', "gate_compare_weight"),
    ("`~`", "expr.unary_~", 'Not => format!("~{}", a(0))', "gate_bitwise_weight"),
    ("`^` binary", "expr.binary_^", 'Xor => joined(" ^ ")', "gate_bitwise_weight"),
    ("`|` binary", "expr.binary_|", 'Or => joined(" | ")', "gate_bitwise_weight"),
    ("`&` binary", "expr.binary_&", 'And => joined(" & ")', "gate_bitwise_weight"),
]



# ------------------------------------------------------------------------------------------------
# Family rows (IEEE 1800 synthesizable surface). Status is DERIVED from the corpus; `gate` and `src`
# are readings of the source. detectors: any-of keys from analyze().
# ------------------------------------------------------------------------------------------------
F = []


def fam(family, label, detectors, gate="", src=""):
    F.append((family, label, detectors.split() if isinstance(detectors, str) else detectors, gate, src))


# --- data types
fam("Data types", "`logic` variable/port", "kw.logic", "always", "sv.rs:164")
fam("Data types", "`wire` net", "kw.wire", "always", "sv.rs:347-358 decl_kind")
fam("Data types", "`reg`", "kw.reg", "", "no literal in sv.rs; book/src/synthesizability.md:77 shows `reg` in the memory template (see surprises)")
fam("Data types", "`bit` (2-state)", "kw.bit", "", "no literal")
fam("Data types", "`byte`", "kw.byte", "", "no literal")
fam("Data types", "`shortint`", "kw.shortint", "", "no literal")
fam("Data types", "`int` as parameter type or loop var", "param.parameter_int param.localparam_int loop.for_int_decl", "width_parameterization_prob, for_fold_prob; lanes always", "sv.rs:139 `parameter int`, sv.rs:835 `for (int i`")
fam("Data types", "`int` as a data signal or port", "type.int_data_signal", "", "only the two sites above write `int`")
fam("Data types", "`longint`", "kw.longint", "", "no literal")
fam("Data types", "`integer`", "kw.integer", "", "no literal")
fam("Data types", "`time` / `real` / `realtime` / `shortreal`", "kw.time kw.real kw.realtime kw.shortreal", "", "non-goal: book/src/synthesizability.md:39")
fam("Data types", "`signed` / `unsigned` keyword", "kw.signed kw.unsigned", "signed_arithmetic_prob", "sv.rs inline negation declares a signed input wire")
fam("Data types", "`enum`", "kw.enum", "", "no literal; PHASE-5B-AGGREGATES decisions: enums deferred; CAPABILITY-BREADTH.1 candidate")
fam("Data types", "`typedef` (any)", "kw.typedef", "aggregate_prob / aggregate_array_prob", "sv.rs:1294,:1311")
fam("Data types", "`typedef` at compilation-unit scope", "scope.typedef_at_compilation_unit", "aggregate_prob / aggregate_array_prob", "sv.rs:121-130, emitted before `module`")
fam("Data types", "`typedef struct packed`", "type.typedef_struct_packed", "aggregate_prob", "sv.rs:1294")
fam("Data types", "`struct` unpacked", "type.typedef_struct_unpacked", "", "PHASE-5B decision: unpacked deferred")
fam("Data types", "`typedef logic [N][W]` packed array", "type.typedef_packed_array", "aggregate_array_prob", "sv.rs:1311")
fam("Data types", "`typedef logic [N:0]` packed 1-D (1-bit element)", "type.typedef_vector_1d", "aggregate_array_prob, uniform 1-bit group", "sv.rs:1311; `array_packed_single_bit_elements` test")
fam("Data types", "packed multi-dim declared outside a typedef", "type.packed_multidim", "", "packed multi-dim only via the typedef above")
fam("Data types", "struct or array typed port", "hdr.aggregate_port port.aggregate_typed", "aggregate_prob / aggregate_array_prob, top or flat only", "sv.rs:188-204; PHASE-5B: non-instantiated modules only")
fam("Data types", "`union packed`", "type.typedef_union_packed", "", "AggregateKind doc: UnionPacked stays deferred, types.rs:95-100")
fam("Data types", "`union soft` (1800-2023)", "type.union_soft", "soft_union_slice_prob AND sv_version=2023", "sv.rs:369-372")
fam("Data types", "`union tagged`", "kw.tagged", "", "no literal")
fam("Data types", "Unpacked array", "type.unpacked_array_decl", "memory_prob", "sv.rs:260 memory only")
fam("Data types", "`parameter type`", "param.parameter_type", "", "no literal")
fam("Data types", "`parameter int`", "param.parameter_int", "width_parameterization_prob with width_parameter_type int; lanes always", "sv.rs emit_module_header; microdesign and frontend lanes")
fam("Data types", "`parameter logic` / untyped `parameter`", "param.parameter_logic param.parameter_untyped", "width_parameterization_prob with width_parameter_type logic or untyped", "sv.rs emit_module_header preserves the width binding")
fam("Data types", "`localparam logic [..]`", "param.localparam_logic", "fsm_prob", "sv.rs:1020")
fam("Data types", "`localparam int`", "param.localparam_int", "output_bits_width or guarded_arithmetic_prob; other lanes", "sv.rs emit_output_forwarder and emit_power_tables; microdesign and frontend lanes")
fam("Data types", "`const` variable", "kw.const", "", "no literal")
fam("Data types", "`var` keyword", "kw.var", "", "no literal")
fam("Data types", "`string` / `chandle` / `event` / `void`", "kw.string kw.chandle kw.event kw.void", "", "no literal")
fam("Data types", "Assignment pattern `'{...}`", "op.'{", "", "no literal")
fam("Data types", "Unbased unsized `'0` / `'1` / `'x` / `'z`", "lit.unbased_'0 lit.unbased_'1 lit.unbased_'x lit.unbased_'z", "DUT output_generate_form emits zero; unbased_output_select enables both selector literals; microdesigns emit zero", "sv.rs output_selector and emit_output_assignments; microdesign/mod.rs")
fam("Data types", "Sized based literal `N'h`", "lit.based_h", "always", "sv.rs const_literal")
fam("Data types", "Sized based literal `N'd`", "lit.based_d", "case_mux arms", "sv.rs case arm label")
fam("Data types", "Binary based literal `N'b`", "lit.based_b", "casez_mux_prob", "sv.rs render_casez_pattern")
fam("Data types", "Sized based literal `N'b` with `?`", "lit.contains_wildcard_q", "casez_mux_prob", "sv.rs render_casez_pattern")
fam("Data types", "Octal literal `N'o`", "lit.based_o", "", "no literal")
fam("Data types", "Signed literal `N'sh`", "lit.based_signed", "signed_arithmetic_prob", "sv.rs signed_operand_ref")
fam("Data types", "Unsized based `'h1`", "lit.based_unsized", "", "no literal")
fam("Data types", "`x` or `z` in a literal", "lit.contains_x lit.contains_z", "", "const_literal prints hex digits of a u128, so never x/z")
fam("Data types", "`_` digit separator", "lit.underscore_digit_sep", "", "no literal")
fam("Data types", "Plain decimal literal", "lit.plain_decimal", "width param / loop / lanes", "sv.rs:139,:835; lanes")
fam("Data types", "String literal", "lit.string", "output_assignment_include or module_directives", "sv.rs include and line directives")
fam("Data types", "Time literal", "lit.time", "module_directives", "sv.rs time unit directives")
fam("Data types", "Initialized net declaration", "type.net_decl_with_init", "DUT emission", "sv.rs net declarations")
fam("Data types", "Implicit net (undeclared)", "type.implicit_net_NOT_DETECTED", "", "UNCERTAIN by scan (no detector); no emitter path writes an undeclared name")

# --- operators
for lab, det, gate, src in [
    ("`+` binary (n-ary chain)", "expr.binary_+ op.+", "gate_arith_weight; signed_arithmetic_prob", "sv.rs render_gate Add and render_signed_op Add"),
    ("`-` binary", "expr.binary_- op.-", "gate_arith_weight; signed_arithmetic_prob", "sv.rs render_gate Sub and render_signed_op Subtract"),
    ("`*`", "expr.binary_* op.*", "gate_arith_weight, coefficient_prob; signed_arithmetic_prob", "sv.rs render_gate Mul and render_signed_op Multiply"),
    ("`/`", "op./", "guarded_arithmetic_prob and microdesign constant expressions", "sv.rs render_guarded_op Divide and microdesign BinOp::Div"),
    ("`%`", "op.%", "guarded_arithmetic_prob and microdesign constant expressions", "sv.rs render_guarded_op Remainder and microdesign BinOp::Mod"),
    ("`**`", "op.**", "guarded_arithmetic_prob", "sv.rs emit_power_tables uses constant exponents 2 and 3 at elaboration"),
    ("Unary `-`", "expr.unary_-", "signed_arithmetic_prob; microdesign enum UnOp::Neg", "sv.rs signed negation"),
    ("Unary `+`", "expr.unary_+", "", "no literal"),
    ("`<<`", "op.<<", "gate_shift_weight", "sv.rs Shl"),
    ("`>>`", "op.>>", "gate_shift_weight", "sv.rs Shr"),
    ("`<<<`", "op.<<<", "signed_arithmetic_prob", "sv.rs render_signed_op ShiftLeft"),
    ("`>>>`", "op.>>>", "signed_arithmetic_prob", "sv.rs render_signed_op ShiftRight"),
    ("`==`", "op.==", "gate_compare_weight", "sv.rs Eq"),
    ("`!=`", "op.!=", "gate_compare_weight", "sv.rs Neq"),
    ("`<`", "op.<", "gate_compare_weight; signed_arithmetic_prob", "sv.rs Lt and render_signed_op LessThan"),
    ("`>`", "op.>", "gate_compare_weight", "sv.rs Gt"),
    ("`<=` as compare", "expr.less_equal", "gate_compare_weight", "sv.rs Le"),
    ("`>=`", "op.>=", "gate_compare_weight", "sv.rs Ge"),
    ("`===`", "op.===", "", "no GateOp"),
    ("`!==`", "op.!==", "", "no GateOp"),
    ("Wildcard `==?`", "op.==?", "", "no GateOp"),
    ("Wildcard `!=?`", "op.!=?", "", "no GateOp"),
    ("Reduction `&`", "expr.reduction_&", "gate_reduce_weight", "sv.rs RedAnd"),
    ("Reduction `|`", "expr.reduction_|", "gate_reduce_weight", "sv.rs RedOr"),
    ("Reduction `^`", "expr.reduction_^", "gate_reduce_weight", "sv.rs RedXor"),
    ("Reduction `~&` `~|` `~^` `^~`", "expr.reduction_~& expr.reduction_~| expr.reduction_~^ expr.reduction_^~", "", "no GateOp"),
    ("Bitwise `&`", "expr.binary_&", "gate_bitwise_weight", "sv.rs And"),
    ("Bitwise `|`", "expr.binary_|", "gate_bitwise_weight", "sv.rs Or"),
    ("Bitwise `^`", "expr.binary_^", "gate_bitwise_weight", "sv.rs Xor"),
    ("Bitwise `~`", "expr.unary_~", "gate_bitwise_weight", "sv.rs Not"),
    ("Binary `~^` / `^~`", "expr.binary_~^ expr.binary_^~", "extended_logic_prob", "LogicOp::Xnor"),
    ("Logical `&&`", "op.&&", "microdesign BinOp::LogAnd", "no GateOp"),
    ("Logical `||`", "op.||", "microdesign BinOp::LogOr", "no GateOp"),
    ("Logical `!`", "expr.unary_!", "`if (!rst)`; microdesign UnOp::LogNot", "sv.rs flop reset test only; no GateOp"),
    ("Implication `->`", "op.->", "", "no literal"),
    ("Equivalence `<->`", "op.<->", "", "no literal"),
    ("Ternary `?:`", "op.?", "comb_mux_prob, flop_mux_encoding_prob", "sv.rs Mux"),
    ("Concat `{a,b}`", "expr.concat", "gate_struct_weight, width adapters", "sv.rs Concat"),
    ("Replication `{N{x}}`", "expr.replication", "one-hot flop mux, comb mux", "sv.rs Concat all-same"),
    ("Streaming `{<<{x}}`", "expr.streaming", "", "no literal"),
    ("`inside`", "kw.inside", "", "no literal; decision 0044 lists it as an unbuilt 2012-legal construct"),
    ("`dist`", "kw.dist", "", "verification-only"),
    ("Compound assign `+=` `-=` `*=` `/=` `%=` `&=` `|=` `^=` `<<=` `>>=` `<<<=` `>>>=`", "op.+= op.-= op.*= op./= op.%= op.&= op.|= op.^= op.<<= op.>>= op.<<<= op.>>>=", "", "no literal"),
    ("`++` postfix", "op.++", "for_fold_prob, loop step only", "sv.rs `i++`"),
    ("`--`", "op.--", "", "no literal"),
    ("Indexed part-select `+:`", "select.indexed_up", "for_fold_prob; generate_loop_emit_prob", "sv.rs `+: {chunk_width}`, generate lane"),
    ("Indexed part-select `-:`", "select.indexed_down", "", "no literal"),
    ("Constant part-select `x[h:l]`", "select.part_const", "gate_struct_weight", "sv.rs Slice"),
    ("Symbolic part-select `x[W-1:0]`", "select.part_symbolic", "", "no literal"),
    ("Constant bit-select `x[i]`", "select.bit_const", "gate_struct_weight", "sv.rs Slice"),
    ("Dynamic index `x[y]`", "select.bit_or_array_dynamic", "memory_prob (`mem_N[addr]`); generate-loop `name[gi]`; for-fold index", "sv.rs memory block"),
    ("Member access `s.f`", "expr.member_or_hier_access", "aggregate_prob; soft_union overlay (`x__u.w`)", "sv.rs aggregate_field_accessor, sv.rs:627"),
    ("Cast `T'(x)` / `N'(x)`", "expr.cast_tick", "signed_arithmetic_prob and guarded_arithmetic_prob", "sv.rs render_signed_op Resize, render_guarded_op and render_power_expr"),
]:
    fam("Operators", lab, det, gate, src)

# --- procedural
for lab, det, gate, src in [
    ("`assign` continuous", "kw.assign", "always", "sv.rs gate loop"),
    ("`always_comb` begin...end", "always.comb_begin", "case/casez/for-fold, FSM, mux_if", "sv.rs"),
    ("`always_comb t(...);` single task call", "always.comb_single_task_call", "task_emit_prob, multi_output_task_emit_prob", "sv.rs render_gate_task_call"),
    ("`always_ff`", "kw.always_ff", "flop_prob, memory_prob, fsm_prob", "sv.rs"),
    ("`always_latch`", "kw.always_latch", "", "no literal; book/src/synthesizability.md:94-101 rules out latches"),
    ("`always @*` / `always @(*)`", "always.plain_star always.plain_paren_star", "", "book/src/synthesizability.md:36: none"),
    ("Plain `always @(...)`", "always.plain_sensitivity kw.always", "", "no literal"),
    ("`initial` / `final`", "kw.initial kw.final", "", "non-goal"),
    ("`if` / `else`", "kw.if", "flop reset test; mem we; mux_if; case_mux_if", "sv.rs"),
    ("`if`/`else` from a 2:1 mux", "if.mux_if_cv", "mux_if_emit_prob", "sv.rs mux_if block"),
    ("`else if` chain", "if.else_if_chain", "case_mux_if_emit_prob, casez_mux_if_emit_prob", "sv.rs"),
    ("`unique if` / `priority if` / `unique0 if`", "if.qualified_if", "if_chain_qualifier with a selected disjoint case-mux chain", "sv.rs qualified_if_chain; decision 0139"),
    ("`case`", "kw.case", "case_mux_prob, fsm_prob", "sv.rs"),
    ("`casez` with `?` patterns", "kw.casez", "casez_mux_prob", "sv.rs"),
    ("`casex`", "kw.casex", "", "no literal"),
    ("`case ... inside`", "case.case_inside", "", "no literal"),
    ("`case ... matches`", "kw.matches", "", "no literal"),
    ("Nested `case` in an arm", "case.nested_case_in_arm", "fsm_prob", "sv.rs FSM decode"),
    ("`default:` arm", "case.default_arm", "with every case/casez", "sv.rs"),
    ("`unique case`", "case.unique_case", "unique_case_prob", "ir/case_qualifier.rs; sv.rs case_qualifier prefix"),
    ("`unique casez`", "case.unique_casez", "unique_case_prob", "as above"),
    ("`priority case`", "case.priority_case", "priority_case_prob", "as above"),
    ("`priority casez`", "case.priority_casez", "priority_case_prob", "as above"),
    ("`unique0` on case", "case.unique0_case kw.unique0", "", "decision 0044: deferred, adds nothing because `default:` is always present"),
    ("`for (int i...)` in `always_comb`", "loop.for_int_decl", "for_fold_prob", "sv.rs"),
    ("`foreach`", "kw.foreach", "", "no literal"),
    ("`while` / `do...while`", "kw.while kw.do", "", "no literal"),
    ("`repeat` / `forever`", "kw.repeat kw.forever", "", "no literal"),
    ("`break` / `continue`", "kw.break kw.continue", "", "no literal"),
    ("`return`", "kw.return", "", "functions assign to their own name instead"),
    ("Blocking `=` in procedural", "op.=", "with case/casez/for-fold/function/task", "sv.rs"),
    ("Nonblocking `<=`", "stmt.nonblocking_assign", "with always_ff", "sv.rs"),
    ("Named block `begin : l`", "stmt.named_block", "generate only (DUT); frontend and microdesign generate-if", "sv.rs generate blocks"),
    ("Local variable in a procedural block", "stmt.local_var_in_always", "for_fold_prob with constant source", "sv.rs for_fold_src_N"),
    ("`force` / `release` / `deassign` / `disable` / `wait`", "kw.force kw.release kw.deassign kw.disable kw.wait", "", "non-goal"),
]:
    fam("Procedural", lab, det, gate, src)

fam("Procedural", "Postincrement loop step", "loop.postincrement_step", "for_fold_prob or generate loops", "sv.rs loop counters")

# --- hierarchy
for lab, det, gate, src in [
    ("`module...endmodule`", "kw.module", "always", "sv.rs"),
    ("Multiple modules, one .sv per module", "hier.multi_file_design", "hierarchy knobs", "USER_GUIDE.md:893-911"),
    ("Multiple modules in one .sv", "hier.multi_module_file", "group_design_modules in DUT directory output; complete DUT SV streams", "emit/sv.rs design emission; frontend/mod.rs emit_sv"),
    ("Named instantiation of a child", "inst.instances", "hierarchy knobs; frontend always", "sv.rs instance block"),
    ("ANSI typed port", "port.ansi_typed", "default port style", "sv.rs port declaration"),
    ("Parameter port list `#(...)`", "hdr.parameter_port_list", "width_parameterization_prob; lanes always", "sv.rs:139"),
    ("Named param override `#(.W(n))`", "inst.param_named", "width_parameterization + hierarchy; frontend always", "sv.rs instance block; frontend"),
    ("Positional param override `#(n)`", "inst.param_positional", "positional_param_overrides with a width binding", "sv.rs instance block"),
    ("`defparam`", "kw.defparam", "defparam_overrides with a width binding", "sv.rs scalar instance overrides"),
    ("`generate...endgenerate`", "gen.region", "selected DUT generate form with bare_generate off; companion lanes", "sv.rs emit_generate_region; companion emitters"),
    ("`genvar` declared outside the loop", "kw.genvar", "generate_loop_emit_prob, nested_generate_loop_emit_prob", "sv.rs"),
    ("`for (genvar i...)` inline", "gen.for_inline_genvar", "inline_genvar with a selected generate loop", "sv.rs replication loop renderers"),
    ("Generate `for`", "gen.for_in_region", "generate_loop_emit_prob", "sv.rs"),
    ("Nested generate `for`", "gen.for_nested", "nested_generate_loop_emit_prob", "sv.rs"),
    ("Generate `if`/`else`", "gen.if_in_region", "output_generate_form = if; companion lanes", "sv.rs emit_output_drives; microdesign and frontend generate-if"),
    ("Generate `case`", "gen.case_in_region", "output_generate_form = case", "sv.rs emit_output_drives"),
    ("Generate construct without `generate` keyword", "gen.if_bare_no_region gen.for_bare_no_region gen.case_bare_no_region", "bare_generate with a selected generate form", "sv.rs emit_generate_region"),
    ("Labelled generate block", "gen.labelled_block", "with generate", "sv.rs"),
    ("`interface` / `modport`", "kw.interface kw.modport", "", "STRUCTURED-EMISSION-EXPANSION-2.2 ruled decline on both lanes"),
    ("`virtual` interface", "kw.virtual", "", "no literal"),
    ("`package...endpackage`", "kw.package", "package_power_widths with a concrete guarded power table; companion lanes", "sv.rs emit_power_width_package; microdesign and frontend emitters"),
    ("`import p::*`", "kw.import", "", "no literal; lanes qualify with `::` instead"),
    ("Package-qualified `p::K`", "scope.package_qualified", "package_power_widths with a concrete guarded power table; companion lanes", "sv.rs emit_power_tables; microdesign and frontend emitters"),
    ("`function automatic` single gate", "sub.function_automatic", "function_emit_prob", "sv.rs render_gate_function_decl"),
    ("`function automatic` with locals (cone)", "sub.function_with_locals", "cone_function_emit_prob", "sv.rs render_cone_function_decl"),
    ("Non-automatic `function`", "sub.function_nonautomatic", "", "only `function automatic` written"),
    ("`function void`", "sub.function_void", "", "no literal"),
    ("`task automatic` single output", "sub.task_automatic", "task_emit_prob", "sv.rs render_gate_task_decl"),
    ("`task automatic` multi output", "sub.task_multi_output", "multi_output_task_emit_prob", "sv.rs render_multi_output_task_decl"),
    ("Non-automatic `task`", "sub.task_nonautomatic", "", "only `task automatic` written"),
    ("`bind`", "kw.bind", "", "no literal"),
    ("`alias`", "kw.alias", "", "no literal"),
    ("`config` / `library`", "kw.config kw.library", "", "no literal"),
    ("Port style ANSI", "hdr.ansi_ports", "always when a module has ports", "sv.rs port list"),
    ("Port style non-ANSI", "hdr.non_ansi_ports", "non_ansi_ports", "sv.rs port emission"),
    ("No-port module `module m;` or `m #(...);`", "hdr.no_port_list", "no_port_module in DUT hierarchy; frontend and microdesign lanes", "sv.rs portless header; frontend child stubs"),
    ("Connection: named `.a(b)`", "inst.conn_named", "hierarchy knobs", "sv.rs"),
    ("Connection: named empty `.a()`", "inst.conn_named_unconnected", "hierarchy knobs", "sv.rs"),
    ("Instance with no port list `u ();`", "inst.no_ports", "no_port_module in DUT hierarchy; frontend lane", "sv.rs portless child; frontend/mod.rs"),
    ("Connection: implicit `.a`", "inst.conn_implicit_name", "instance_connection_style = implicit with matching names", "sv.rs instance connections"),
    ("Connection: wildcard `.*`", "inst.conn_wildcard", "instance_connection_style = wildcard with matching names", "sv.rs instance connections"),
    ("Connection: positional", "inst.conn_positional", "instance_connection_style = positional", "sv.rs instance connections"),
    ("Instance array `u [3:0] (...)`", "inst.array", "instance_arrays with compatible siblings", "sv.rs instance connections"),
    ("`inout` / tristate `1'bz`", "kw.inout lit.contains_z", "", "no literal; Direction has In/Out only (types.rs:36)"),
    ("`tri` / `tri0` / `tri1` / `triand` / `trior` / `trireg`", "kw.tri kw.tri0 kw.tri1 kw.triand kw.trior kw.trireg", "", "no literal"),
    ("`wand` / `wor`", "kw.wand kw.wor", "", "no literal"),
    ("`uwire` / `interconnect` / `nettype`", "kw.uwire kw.interconnect kw.nettype", "", "no literal"),
    ("`supply0` / `supply1`", "kw.supply0 kw.supply1", "", "no literal"),
    ("Gate primitives `and or nand nor xor xnor not buf`", "hier.gate_primitive", "gate_primitives for and, or, xor and not", "sv.rs scalar and generated bit lanes"),
    ("`bufif*` / `notif*` / MOS / `tran*` / `pullup` / `pulldown`", "kw.bufif0 kw.bufif1 kw.notif0 kw.notif1 kw.nmos kw.pmos kw.cmos kw.rnmos kw.rpmos kw.rcmos kw.tran kw.rtran kw.tranif0 kw.tranif1 kw.rtranif0 kw.rtranif1 kw.pullup kw.pulldown", "", "no literal"),
    ("UDP `primitive...table`", "kw.primitive kw.table", "", "no literal"),
    ("`specify` / `specparam`", "kw.specify kw.specparam", "", "non-synthesizable"),
    ("Hierarchical reference `a.b`, other than aggregate ports or the soft-union overlay", "hier.reference_other", "", "the only dotted names are `<mod>_in.f`, `<mod>_out.f`, `<wire>__u.w/n`"),
]:
    fam("Hierarchy", lab, det, gate, src)

# --- sequential
for lab, det, gate, src in [
    ("Posedge clock", "seq.clock_posedge", "flop_prob, memory_prob, fsm_prob", "sv.rs"),
    ("Negedge clock", "seq.clock_negedge", "", "emitter writes only `posedge` for the clock"),
    ("`edge` both-edge event", "kw.edge", "", "no literal"),
    ("Async reset, active low `or negedge r`", "seq.async_negedge", "always with a flop", "sv.rs"),
    ("Async reset, active high `or posedge r`", "seq.async_posedge", "", "no literal"),
    ("Nonzero reset value (async load, set-like)", "seq.nonzero_reset_or_literal_nba", "with flops, reset_val chosen per flop", "sv.rs `{}'h{:x}` reset_val"),
    ("Sync reset `@(posedge c)` + `if (!r)`", "seq.sync_reset_shape", "", "ResetKind::Sync exists; no constructor sets it, and the emitter ignores reset_kind"),
    ("Flop with no reset", "seq.flop_no_reset", "", "ResetKind::None only in test fixtures; emitter always writes a reset branch. Memory arrays are the only unreset state"),
    ("Enable as `if (en) q <= d` on a flop", "seq.flop_under_enable", "", "flop hold is a Q-feedback mux on D (flop_qfeedback_prob), never an `if (en)`"),
    ("Latch by any form", "kw.always_latch", "", "book/src/synthesizability.md:94-101"),
    ("Memory array (unpacked) + registered read", "seq.memory_module", "memory_prob", "sv.rs:260,:980-996"),
    ("RAM: single port", "seq.memory_single_port", "memory_prob", "types.rs MemKind::SinglePort"),
    ("RAM: simple dual port", "seq.memory_simple_dual_port", "memory_prob", "types.rs MemKind::SimpleDualPort"),
    ("RAM: true dual port / partial write / async read", "seq.mem_two_write_ports seq.mem_partial_write seq.mem_async_read", "memory_prob and memory_form", "sv.rs ordered port bindings and continuous read or byte write emission"),
    ("Multi-clock module", "seq.multi_clock_module", "multi_clock_prob (needs a 1-bit flop-driven output)", "gen/multi_clock.rs; book/src/sequential.md:306-367"),
    ("CDC 2-flop synchronizer", "seq.cdc_stages_2", "multi_clock_prob, cdc_synchronizer_stages=2", "gen/multi_clock.rs"),
    ("CDC N-flop synchronizer", "seq.cdc_stages_3plus", "multi_clock_prob, cdc_synchronizer_stages>=3", "gen/multi_clock.rs"),
    ("Async FIFO / gray-pointer / req-ack / pulse sync / reset sync", "seq.cdc_fabric_NOT_DETECTED", "", "book/src/non-goals.md:98-104; DEVELOPMENT_NOTES.md:19396 tiers 3-7"),
    ("FSM Moore", "fsm.moore", "fsm_prob", "sv.rs FSM"),
    ("FSM Mealy", "fsm.mealy", "fsm_mealy_prob", "sv.rs FSM"),
    ("FSM encoding: binary", "fsm.encoding_binary", "fsm_prob", "types.rs FsmEncoding"),
    ("FSM encoding: gray", "fsm.encoding_gray", "fsm_prob", "types.rs FsmEncoding"),
    ("FSM encoding: one-hot", "fsm.encoding_onehot", "fsm_prob", "types.rs FsmEncoding"),
    ("FSM states as `enum`", "type.typedef_enum", "", "states are `localparam logic`"),
    ("Clock gating / derived clock", "seq.clock_not_a_clk_port", "", "no literal; every always_ff clock is a `clk*` port"),
]:
    fam("Sequential", lab, det, gate, src)

# --- preprocessor
OUTPUT_ASSIGNMENT_DIRECTIVES = {"define", "ifdef", "ifndef", "else", "elsif", "endif", "undef"}
MODULE_COMPILATION_DIRECTIVES = {"default_nettype", "timescale", "resetall", "line", "celldefine", "endcelldefine"}
for d in "define ifdef ifndef else elsif endif include default_nettype timescale resetall undef undefineall pragma line celldefine endcelldefine unconnected_drive nounconnected_drive begin_keywords end_keywords".split():
    if d in OUTPUT_ASSIGNMENT_DIRECTIVES:
        fam("Preprocessor", f"`` `{d} ``", f"pp.`{d}", "output_assignment_macros", "sv.rs scopes output assignment macros around each driven module")
    elif d in MODULE_COMPILATION_DIRECTIVES:
        fam("Preprocessor", f"`` `{d} ``", f"pp.`{d}", "module_compilation_directives", "sv.rs wraps each module definition in a directive block")
    elif d == "include":
        fam("Preprocessor", "`` `include ``", "pp.`include", "output_assignment_include", "sv.rs uses the packaged assignment macro header")
    else:
        fam("Preprocessor", f"`` `{d} ``", f"pp.`{d}", "", "no literal in any emitter")
fam("Preprocessor", "any macro use `` `NAME ``", "pp.ANY", "output_assignment_macros and output_assignment_include", "sv.rs emit_output_assignments expands a keyword alias")

# --- attributes
fam("Attributes", "`(* ... *)` attribute instance", "attr.attribute_instance", "keep_gate_signal", "sv.rs marks the first eligible module-scope gate signal with keep")
fam("Attributes", "Comment other than the one header line (e.g. `// synopsys full_case`)", "attr.comment_other_than_header", "", "sv.rs:116 and each lane's header are the only comments; measured on raw text")

# --- assertions
for lab, det, src in [
    ("Immediate `assert (x)`", "kw.assert", "book/src/non-goals.md:45-46"),
    ("`assume` / `cover`", "kw.assume kw.cover", "book/src/non-goals.md:45-46"),
    ("Concurrent `assert property`", "kw.property", "book/src/non-goals.md:45-46"),
    ("`sequence` / `expect` / `restrict`", "kw.sequence kw.expect kw.restrict", "book/src/non-goals.md:45-46"),
    ("`covergroup`", "kw.covergroup", "book/src/non-goals.md:45-46"),
    ("`checker`", "kw.checker", "no literal"),
    ("`let`", "kw.let", "no literal"),
]:
    fam("Assertions", lab, det, "", src)

# --- system functions
for d in "clog2 bits signed unsigned size left right low high increment dimensions unpacked_dimensions countones countbits onehot onehot0 isunknown past rose fell stable sampled typename cast".split():
    if d in ("signed", "unsigned"):
        gate = "signed_arithmetic_prob"
        source = "sv.rs signed_operand_ref and render_signed_op"
        if d == "unsigned":
            gate += " and guarded_arithmetic_prob"
            source += " and emit_power_tables"
        fam("System functions", f"`${d}`", f"sys.${d}", gate, source)
    elif d == "clog2":
        fam("System functions", "`$clog2`", "sys.$clog2", "guarded_arithmetic_prob", "sv.rs emit_power_tables sizes the packed table index")
    elif d == "bits":
        fam("System functions", "`$bits`", "sys.$bits", "output_bits_width", "sv.rs emit_output_forwarder sizes a forwarding declaration from the output type")
    elif d in ("countones", "onehot", "onehot0"):
        fam("System functions", f"`${d}`", f"sys.${d}", "bit_query_prob", "sv.rs render_bit_query renders retained bit-query gates")
    else:
        fam("System functions", f"`${d}`", f"sys.${d}", "", "no literal in any emitter")
for lab, det in [("`$display` / `$finish` / `$stop` / `$monitor` / `$random` / `$error` / `$fatal` / `$info` / `$warning`",
                  "sys.$display sys.$finish sys.$stop sys.$monitor sys.$random sys.$error sys.$fatal sys.$info sys.$warning")]:
    fam("System functions", lab, det, "", "non-goal; the harness-private diff-sim testbench uses `$display`, never an artifact")
fam("System functions", "any `$` token", "sys.ANY", "", "the scan reports every `$` token; see totals")

# --- verification / non-synth keyword groups kept for completeness
fam("Other", "`class` / `extends` / `new` / `rand` / `constraint`", "kw.class kw.extends kw.new kw.rand kw.constraint", "", "non-goal")
fam("Other", "`program` / `clocking`", "kw.program kw.clocking", "", "no literal")
fam("Other", "`fork` / `join` / `join_any` / `join_none`", "kw.fork kw.join kw.join_any kw.join_none", "", "non-goal")
fam("Other", "`timeunit` / `timeprecision`", "kw.timeunit kw.timeprecision", "", "no literal")
fam("Other", "`#delay`", "timing.delay", "", "book/src/synthesizability.md:37; `#` appears only before `(` in parameter lists")
F[:] = [r for r in F if r is not None]


def line_of(text: str, needle: str):
    idx = text.find(needle)
    if idx < 0:
        return None
    return text.count("\n", 0, idx) + 1


def md_table(headers, rows):
    out = ["| " + " | ".join(headers) + " |", "| " + " | ".join("---" for _ in headers) + " |"]
    for r in rows:
        out.append("| " + " | ".join(str(x).replace("|", "\\|") for x in r) + " |")
    return "\n".join(out)


PROFILE_ABBR = {
    "all-live": "all", "arithmetic-heavy": "ari", "dedup-identity": "ded", "deep-hierarchy": "dee",
    "default": "dft", "duplication": "dup", "motif-max": "mot", "qualifiers-max": "qua",
    "structured-emission-max": "str", "sv2023-upopts": "sv23", "types-max": "typ",
}


def scan() -> int:
    if selftest():
        return 1
    dut = scan_group(CORPUS / "dut")
    md = scan_group(CORPUS / "microdesign")
    fe = scan_group(CORPUS / "frontend")
    assert len(dut) == 11, f"expected 11 dut profiles, got {len(dut)}"
    for name, s in dut.items():
        assert s["artifacts"] == len(SEEDS), f"{name}: {s['artifacts']} artifacts, want {len(SEEDS)}"
        assert s["stripped_bytes"] > 0, f"{name}: empty"
        assert s["presence"].get("kw.module", 0) == s["artifacts"], f"{name}: artifact without module"
    profs = sorted(dut)
    denom = sum(dut[p]["artifacts"] for p in profs)
    assert denom == 220, denom

    def row_per_profile(key):
        hits = [dut[p]["presence"].get(key, 0) for p in profs]
        occ = sum(dut[p]["occurrences"].get(key, 0) for p in profs)
        return sum(hits), occ, hits

    all_keys = set()
    for p in profs:
        all_keys |= set(dut[p]["presence"])
    TABLES.mkdir(exist_ok=True)

    # ---- denominators -----------------------------------------------------------------------
    rows = []
    for p in profs:
        s = dut[p]
        rows.append([p, PROFILE_ABBR[p], s["artifacts"], s["files"], s["occurrences"].get("mod.modules", 0),
                     s["stripped_bytes"], s["raw_bytes"]])
    rows.append(["TOTAL", "", denom, sum(dut[p]["files"] for p in profs),
                 sum(dut[p]["occurrences"].get("mod.modules", 0) for p in profs),
                 sum(dut[p]["stripped_bytes"] for p in profs), sum(dut[p]["raw_bytes"] for p in profs)])
    (TABLES / "denominators.md").write_text(md_table(
        ["profile", "abbr", "artifacts (runs)", ".sv files", "modules", "stripped bytes", "raw bytes"], rows))

    hdr = ["construct", "artifacts /220", "occurrences"] + [PROFILE_ABBR[p] for p in profs]

    def tbl(keys, label=lambda k: k):
        rs = []
        for k in keys:
            tot, occ, hits = row_per_profile(k)
            rs.append([f"`{label(k)}`", tot, occ] + hits)
        return md_table(hdr, rs)

    # ---- keywords ------------------------------------------------------------------------------
    seen_kw = sorted(k[3:] for k in all_keys if k.startswith("kw."))
    unseen_kw = sorted(set(KEYWORDS) - set(seen_kw))
    assert len(seen_kw) + len(unseen_kw) == len(KEYWORDS)
    (TABLES / "keywords_seen.md").write_text(tbl([f"kw.{k}" for k in seen_kw], lambda k: k[3:]))
    (TABLES / "keywords_unseen.md").write_text(", ".join(f"`{k}`" for k in unseen_kw))

    # ---- operators -----------------------------------------------------------------------------
    seen_ops = [o for o in OPERATOR_ROWS if f"op.{o}" in all_keys]
    unseen_ops = [o for o in OPERATOR_ROWS if f"op.{o}" not in all_keys]
    (TABLES / "operators_seen.md").write_text(tbl([f"op.{o}" for o in seen_ops], lambda k: k[3:]))
    (TABLES / "operators_unseen.md").write_text(", ".join(f"`{o}`" for o in unseen_ops))

    # ---- contextual ----------------------------------------------------------------------------
    ctx_prefixes = ("expr.", "select.", "stmt.", "type.", "param.", "port.", "scope.", "gen.", "case.", "if.",
                    "loop.", "always.", "sub.", "attr.", "assertion.", "seq.", "fsm.", "hdr.", "inst.", "lit.",
                    "sys.", "pp.", "id.", "other.")
    ctx = sorted(k for k in all_keys if k.startswith(ctx_prefixes))
    (TABLES / "contextual_seen.md").write_text(tbl(ctx))
    # Detectors that exist but never fired over the DUT corpus (a list of true zeros).
    known = set(FIXTURE_MUST_FIRE)
    never = sorted(k for k in known if k not in all_keys and not k.startswith("kw.") and not k.startswith("op."))
    (TABLES / "contextual_never.md").write_text(", ".join(f"`{k}`" for k in never))

    # ---- gate-op reach -------------------------------------------------------------------------
    pairs = gate_kinds_from_emitter()
    variants = gate_variants_from_ir()
    rs = []
    for variant, prefix in pairs:
        tot, occ, hits = row_per_profile(f"wire.{prefix}")
        rs.append([variant, f"`{prefix}_N`", tot, occ] + hits)
    (TABLES / "gateop_reach.md").write_text(md_table(
        ["IR variant", "wire prefix", "artifacts /220", "name occurrences"] + [PROFILE_ABBR[p] for p in profs], rs))

    # ---- emitter string-literal vocabulary vs corpus --------------------------------------------
    srcs = [ROOT / "src/emit/sv.rs", ROOT / "src/ir/case_qualifier.rs"]
    skw, sops, ssys, spp = source_vocab(srcs)
    corpus_kw = set(seen_kw)
    corpus_ops = set(seen_ops)
    only_src_kw = sorted(set(skw) - corpus_kw)
    only_cor_kw = sorted(corpus_kw - set(skw))
    only_src_ops = sorted(set(sops) - corpus_ops)
    only_cor_ops = sorted(corpus_ops - set(sops))

    # ---- emitter claims vs corpus ---------------------------------------------------------------
    emit_text = (ROOT / "src/emit/sv.rs").read_text()
    rs, disagree = [], []
    for claim, cid, anchor, gate in EMITTER_CLAIMS:
        ln = line_of(emit_text, anchor)
        tot, occ, hits = row_per_profile(cid)
        where = ",".join(PROFILE_ABBR[p] for p, h in zip(profs, hits) if h)
        rs.append([claim, f"sv.rs:{ln}" if ln else "ANCHOR-MISSING", gate, f"`{cid}`", tot, occ, where])
        if tot == 0 or ln is None:
            disagree.append([claim, f"sv.rs:{ln}", gate, cid, tot])
    (TABLES / "emitter_vs_corpus.md").write_text(md_table(
        ["emitter claim", "site", "gate per source", "corpus detector", "artifacts /220", "occ", "profiles"], rs))
    (TABLES / "emitter_claims_unseen.md").write_text(
        md_table(["claim", "site", "gate", "detector", "artifacts /220"], disagree) if disagree else "(none)")

    # ---- lanes ---------------------------------------------------------------------------------
    lane_vocab = {}
    for lane, group, src in (("microdesign", md, ROOT / "src/microdesign/mod.rs"), ("frontend", fe, ROOT / "src/frontend/mod.rs")):
        keys = set()
        for g in group.values():
            keys |= set(g["presence"])
        lane_vocab[lane] = sorted(keys)
    lane_rows = []
    for lane, group in (("microdesign", md), ("frontend", fe)):
        for v, g in sorted(group.items()):
            assert g["artifacts"] == len(LANE_SEEDS), (lane, v, g["artifacts"])
            lane_rows.append([lane, v, g["artifacts"], g["files"], g["occurrences"].get("mod.modules", 0), g["stripped_bytes"]])
    (TABLES / "lane_denominators.md").write_text(md_table(["lane", "variant", "artifacts", ".sv files", "modules", "stripped bytes"], lane_rows))
    lane_keys = sorted(set(lane_vocab["microdesign"]) | set(lane_vocab["frontend"]))
    rs = []
    for k in lane_keys:
        if k.startswith("wire."):
            continue
        rs.append([f"`{k}`"] + [
            f"{group[v]['presence'].get(k, 0)}/{group[v]['artifacts']}"
            for group in (md, fe) for v in sorted(group)
        ])
    variants_hdr = [f"{lane}:{v}" for lane, group in (("md", md), ("fe", fe)) for v in sorted(group)]
    (TABLES / "lanes_seen.md").write_text(md_table(["construct"] + variants_hdr, rs))

    # Lane vocabulary: what the lane source can print vs what the lane corpus contains.
    lkw, lops, lsys, lpp = source_vocab([ROOT / "src/microdesign/mod.rs", ROOT / "src/frontend/mod.rs"])
    lane_corpus_ops = {k[3:] for k in lane_keys if k.startswith("op.")}
    lane_corpus_kw = {k[3:] for k in lane_keys if k.startswith("kw.")}
    (TABLES / "lane_vocab_disagreement.md").write_text("\n".join([
        "- Operators in lane-source string literals but in 0/80 lane artifacts: " + (", ".join(f"`{k}`" for k in sorted(set(lops) - lane_corpus_ops)) or "(none)"),
        "- Operators in the lane corpus but in no lane-source literal: " + (", ".join(f"`{k}`" for k in sorted(lane_corpus_ops - set(lops))) or "(none)"),
        "- Keywords in lane-source string literals but in 0/80 lane artifacts: " + (", ".join(f"`{k}`" for k in sorted(set(lkw) - lane_corpus_kw)) or "(none)"),
        "- Keywords in the lane corpus but in no lane-source literal: " + (", ".join(f"`{k}`" for k in sorted(lane_corpus_kw - set(lkw))) or "(none)"),
    ]))

    # Richness: how much logic each profile's artifacts actually carry.
    rs = []
    for p in profs:
        sz = sorted(dut[p]["sizes"])
        no_gate = sum(1 for ks in dut[p]["keysets"] if "kw.wire" not in ks)
        no_seq = sum(1 for ks in dut[p]["keysets"] if "kw.always_ff" not in ks)
        param_mod = sum(1 for ks in dut[p]["keysets"] if "kw.parameter" in ks)
        rs.append([p, sz[0], sz[len(sz) // 2], sz[-1], no_gate, no_seq, param_mod])
    (TABLES / "richness.md").write_text(md_table(
        ["profile", "min stripped bytes", "median", "max", "artifacts with no `wire`", "artifacts with no `always_ff`", "artifacts with `parameter`"], rs))

    # Only-in-lane constructs (the DUT profiles never produce them).
    only_lane = [k for k in lane_keys if k not in all_keys and not k.startswith("wire.")]
    (TABLES / "only_in_lanes.md").write_text(", ".join(f"`{k}`" for k in only_lane))

    # ---- knob sweep -----------------------------------------------------------------------------
    sweep_res = {}
    sweep_sha = {}
    interesting_prefix = ("kw.", "op.", "expr.", "select.", "type.", "param.", "port.", "gen.", "case.", "if.", "loop.",
                          "always.", "sub.", "seq.", "fsm.", "hdr.", "inst.", "lit.", "scope.", "stmt.")
    if (SWEEP / "out").exists():
        log = json.loads((HERE / "sweep_log.json").read_text())
        slugs = {}
        for r in log:
            slugs.setdefault((r["base"], r["row"]), []).append(r)
        for (b, row), rr in slugs.items():
            d = SWEEP / "out" / rr[0]["slug"]
            presence, n_ok, n_fail = collections.Counter(), 0, 0
            shas, sz = {}, 0
            for r in rr:
                if r["rc"] != 0:
                    n_fail += 1
                    continue
                ad = d / f"seed_{r['seed']:03d}"
                c, _nf, sb, _rb = scan_artifact(ad)
                sz += sb
                shas[r["seed"]] = hashlib.sha256(b"".join(f.read_bytes() for f in sorted(ad.glob("*.sv")))).hexdigest()
                n_ok += 1
                for k in c:
                    presence[k] += 1
            sweep_res[(b, row)] = (presence, n_ok, n_fail)
            sweep_sha[(b, row)] = (shas, sz)
        rs = []
        for (b, row), (pres, ok, fail) in sorted(sweep_res.items(), key=lambda kv: (kv[0][0], list(SWEEP_ROWS).index(kv[0][1]))):
            base_pres = sweep_res[(b, "base")][0]
            new = sorted(k for k in pres if k.startswith(interesting_prefix) and base_pres.get(k, 0) == 0)
            gone = sorted(k for k in base_pres if k.startswith(interesting_prefix) and pres.get(k, 0) == 0 and base_pres[k] == sweep_res[(b, "base")][1])
            shas, sz = sweep_sha[(b, row)]
            bshas, bsz = sweep_sha[(b, "base")]
            same = sum(1 for sd, h in shas.items() if bshas.get(sd) == h)
            rs.append([b, row, f"{ok}/{ok+fail}", f"{same}/{ok}", round(sz / max(ok, 1) / 1024, 1), ", ".join(f"`{k}`" for k in new) or "-", ", ".join(f"`{k}`" for k in gone) or "-"])
        (TABLES / "knob_sweep.md").write_text(md_table(
            ["base", "knob change", "runs ok", "bytes == base row", "mean KiB per artifact", "constructs that appear (absent from that base's 0-knob row)", "constructs that vanish (present in every base seed)"], rs))
        (TABLES / "knob_sweep_failures.md").write_text("\n".join(
            f"- {r['base']} / {r['row']} seed {r['seed']}: exit {r['rc']}: `{r['stderr'].strip()[:200]}`" for r in log if r["rc"] != 0) or "(none)")

    # ---- family table -------------------------------------------------------------------------
    keyset_all = [(p, ks) for p in profs for ks in dut[p]["keysets"]]
    lane_keyset = {(lane, v): g["keysets"] for lane, group in (("md", md), ("fe", fe)) for v, g in group.items()}
    any_pp = {k for _, ks in keyset_all for k in ks if k.startswith("pp.")} | {k for kss in lane_keyset.values() for ks in kss for k in ks if k.startswith("pp.")}
    any_sys = {k for _, ks in keyset_all for k in ks if k.startswith("sys.")} | {k for kss in lane_keyset.values() for ks in kss for k in ks if k.startswith("sys.")}
    fam_rows = collections.defaultdict(list)
    chapter_rows = []
    status_tally = collections.Counter()
    sweep_rows_order = list(SWEEP_ROWS)
    for family, label, dets, gate, src in F:
        dets = list(dets)
        if "pp.ANY" in dets:
            dets = sorted(any_pp) or dets
        if "sys.ANY" in dets:
            dets = sorted(any_sys) or dets
        undetected = any("NOT_DETECTED" in d or "NOT_APPLICABLE" in d for d in dets)
        dset = set(dets)
        tot = sum(1 for _, ks in keyset_all if ks & dset)
        per = {p: sum(1 for ks in dut[p]["keysets"] if ks & dset) for p in profs}
        lane_hits = {k: sum(1 for ks in kss if ks & dset) for k, kss in lane_keyset.items()}
        lane_total = sum(lane_hits.values())
        if undetected:
            status = "NOT EMITTED, by source reading only"
        elif tot == 0 and lane_total == 0 and any(
            max((sweep_res[k][0].get(d, 0) for d in dets), default=0) > 0 for k in sweep_res
        ):
            status = "NOT IN THE 11 PROFILES, reachable per sweep"
        elif tot == 0 and lane_total == 0:
            status = "NOT EMITTED"
        elif tot == 0:
            status = "LANE ONLY"
        elif per["default"] == dut["default"]["artifacts"]:
            status = "EMITTED, default 20/20"
        elif per["default"] > 0:
            status = f"EMITTED, default {per['default']}/20"
        else:
            status = "BEHIND KNOB"
        status_tally[status.split(",")[0]] += 1
        confirmed = []
        if sweep_res:
            for b in ("flat", "hier"):
                base_p = sweep_res[(b, "base")][0]
                base_hit = max((base_p.get(d, 0) for d in dets), default=0)
                best = []
                for row in sweep_rows_order:
                    if row == "base":
                        continue
                    pres, ok, fail = sweep_res[(b, row)]
                    h = max((pres.get(d, 0) for d in dets), default=0)
                    if h > 0 and base_hit == 0:
                        best.append(f"{row} {h}/{ok}")
                if best:
                    confirmed.append(f"{b}: " + "; ".join(best))
        where = ",".join(PROFILE_ABBR[p] for p in profs if per[p]) if tot and tot < denom else ("all" if tot else "-")
        lane_str = ",".join(f"{k[0]}:{k[1]} {v}/20" for k, v in sorted(lane_hits.items()) if v) or "-"
        fam_rows[family].append([label, status, tot if not undetected else "n/a", where, lane_str, gate or "-", " | ".join(confirmed) or "-", src or "-"])
        chapter_rows.append({"family": family, "construct": label, "status": status, "artifacts": tot if not undetected else None,
                             "how": gate or "", "lanes": lane_str if lane_total else "", "reached_by": " | ".join(confirmed)})
    out = []
    for family, rs in fam_rows.items():
        out.append(f"### {family}\n\n" + md_table(["construct", "status", "DUT /220", "profiles", "lanes", "gate per source", "sweep: knob row that makes it appear when the base row has 0", "source"], rs))
    (TABLES / "family_table.md").write_text("\n\n".join(out))
    (TABLES / "family_tally.md").write_text(md_table(["status", "rows"], sorted(status_tally.items())))
    keyset_all = None
    # ---- JSON ----------------------------------------------------------------------------------
    gen_log = json.loads((HERE / "generate_log.json").read_text()) if (HERE / "generate_log.json").exists() else []
    summary = {
        "head": subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, capture_output=True, text=True).stdout.strip(),
        "denominator_artifacts": denom,
        "profiles": profs,
        "failed_runs": [r for r in gen_log if r["rc"] != 0],
        "per_profile": {p: {k: dut[p][k] for k in ("artifacts", "files", "stripped_bytes", "raw_bytes")} for p in profs},
        "keywords_total": len(KEYWORDS),
        "keywords_seen": seen_kw,
        "keywords_unseen": unseen_kw,
        "operators_seen": seen_ops,
        "operators_unseen": unseen_ops,
        "source_kw_only": only_src_kw,
        "corpus_kw_only": only_cor_kw,
        "source_ops_only": only_src_ops,
        "corpus_ops_only": only_cor_ops,
        "system_seen": sorted(k for k in all_keys if k.startswith("sys.")),
        "directives_seen": sorted(k for k in all_keys if k.startswith("pp.")),
        "ir_gateop_variants": variants,
        "emitter_gatekinds": pairs,
        "lane_only": only_lane,
        "claims_unseen": disagree,
        "family_rows": chapter_rows,
        "status_tally": dict(status_tally),
        "tools": {},
        "presence_by_profile": {k: {p: dut[p]["presence"].get(k, 0) for p in profs} for k in sorted(all_keys) if not k.startswith("wire.")},
    }
    RESULTS.write_text(json.dumps(summary, indent=1, sort_keys=True))
    (TABLES / "vocab_disagreement.md").write_text("\n".join([
        f"- Keywords in emitter string literals but in 0/{denom} artifacts: " + (", ".join(f"`{k}`" for k in only_src_kw) or "(none)"),
        f"- Keywords in the corpus but not in any emitter string literal: " + (", ".join(f"`{k}`" for k in only_cor_kw) or "(none)"),
        f"- Operators in emitter string literals but in 0/{denom} artifacts: " + (", ".join(f"`{k}`" for k in only_src_ops) or "(none)"),
        f"- Operators in the corpus but not in any emitter string literal: " + (", ".join(f"`{k}`" for k in only_cor_ops) or "(none)"),
    ]))
    print(f"denominator: {denom} artifacts over {len(profs)} profiles; "
          f"files={sum(dut[p]['files'] for p in profs)} modules={sum(dut[p]['occurrences'].get('mod.modules',0) for p in profs)} "
          f"stripped_bytes={sum(dut[p]['stripped_bytes'] for p in profs)}")
    print(f"reserved keywords seen: {len(seen_kw)}/{len(KEYWORDS)}; operators seen: {len(seen_ops)}/{len(OPERATOR_ROWS)}")
    print("system tokens seen:", summary["system_seen"], "directives seen:", summary["directives_seen"])
    print(f"claims unseen in corpus: {len(disagree)}")
    for d in disagree:
        print("  UNSEEN", d)
    print("source-only kw:", only_src_kw)
    print("corpus-only kw:", only_cor_kw)
    print("source-only ops:", only_src_ops)
    print("corpus-only ops:", only_cor_ops)
    return 0


PROBES = HERE / "probes.json"
PROBE_DIR = HERE / "probes"
PROBE_DEADLINE_S = 60
VERILATOR_MODES = ("1800-2012", "1800-2017", "1800-2023")
LRM = ROOT / ".cache" / "local-references" / "sv"


def probe_verdict(tool: str, argv: list[str], cwd: pathlib.Path, env: dict) -> tuple[str, str]:
    """Run one tool and name what happened, using the rules the harness's verdicts use."""
    try:
        p = subprocess.run(argv, cwd=cwd, env=env, capture_output=True, text=True, errors="replace",
                           timeout=PROBE_DEADLINE_S, stdin=subprocess.DEVNULL)
    except subprocess.TimeoutExpired:
        return "timeout", ""
    lines = [line.strip() for line in (p.stdout + "\n" + p.stderr).splitlines()]
    if p.returncode < 0:
        return "crash", f"signal {-p.returncode}"
    internal = next((line for line in lines if re.search(r"internal error|assertion failed|assert.*failed", line, re.I)), "")
    if internal:
        return "internal error", internal[:140]
    if p.returncode:
        # Verilator exits non-zero on any warning, so "Exiting due to N warning(s)" is a warning, and not a refusal.
        warning = next((line for line in lines if line.startswith("%Warning-")), "")
        real_error = next((line for line in lines if line.startswith("%Error") and "Exiting due to" not in line), "")
        if tool == "verilator" and warning and not real_error:
            return "warn", warning[:140]
        problem = next((line for line in lines if re.search(r"error|syntax|unsupported", line, re.I)), "")
        return "reject", problem[:140]
    if tool == "verilator":
        warning = next((line for line in lines if line.startswith("%Warning-")), "")
    elif tool == "yosys":
        warning = next((line for line in lines if line.startswith("Warning:") or ": Warning:" in line), "")
    else:
        warning = next((line for line in lines if "warning:" in line.lower()), "")
    return ("warn", warning[:140]) if warning else ("accept", "")


def run_form(name: str, source: str, plans: dict[str, str], where: pathlib.Path, env: dict) -> dict:
    """Every tool, on one source file, in every mode the harness uses."""
    where.mkdir(parents=True, exist_ok=True)
    (where / "construct_probe_inc.svh").write_text("// included by the include probe\n")
    design = where / "probe.sv"
    design.write_text(source)
    notes = {}

    def run(key, tool, argv):
        verdict, note = probe_verdict(tool, argv, where, env)
        if note:
            notes[key] = note
        return verdict

    return {
        "form": name,
        "verilator": {mode: run(f"verilator {mode}", "verilator", ["verilator", "--lint-only", "--language", mode, "probe.sv"])
                      for mode in VERILATOR_MODES},
        "yosys": {plan: run(f"yosys {plan}", "yosys", ["yosys", "-p", f'read_verilog -sv "probe.sv"; {script}'])
                  for plan, script in plans.items()},
        "iverilog": run("iverilog", "iverilog", ["iverilog", "-g2012", "-o", "probe.vvp", "probe.sv"]),
        "notes": notes,
    }


def form_verdict(form: dict, tool: str) -> str:
    """One word for one tool on one form, saying so when its modes differ."""
    if tool == "iverilog":
        return form["iverilog"]
    values = form[tool]
    if len(set(values.values())) == 1:
        return next(iter(values.values()))
    if tool == "verilator":
        accepted = [m for m in VERILATOR_MODES if values[m] == "accept"]
        return f"accept from {accepted[0]}" if accepted else "/".join(sorted(set(values.values())))
    return f"{values['without-abc']}, {values['with-abc']} with abc"


def row_cell(forms: list[dict], tool: str) -> str:
    """One cell for a row: the shared verdict, or how many of its forms each tool accepts."""
    verdicts = [form_verdict(form, tool) for form in forms]
    if len(set(verdicts)) == 1:
        return verdicts[0]
    return f"{sum(v == 'accept' for v in verdicts)} of {len(verdicts)} accept"


def clause_check(label: str, clause: str) -> dict:
    """Does the LRM section this row cites exist, and mention the construct?"""
    section = clause.split(".")[0]
    out = {"clause": clause}
    words = [w.strip("`$ ") for w in re.findall(r"`+\s*([^`]+?)\s*`+", label)]
    words = [w for w in (re.match(r"[`$]?([a-z_][a-z0-9_]*)", w) for w in words) if w]
    files = sorted((LRM / "2023").glob(f"section-{section}-*.md"))
    if not files:
        out["2023"] = "no section"
    else:
        text = "\n".join(f.read_text(errors="replace") for f in files)
        out["2023"] = "found" if not words or any(w.group(1) in text for w in words) else "not found"
    # The 2017 copy is split into different files, so section numbers do not line up: search all of it.
    whole = "\n".join(f.read_text(errors="replace") for f in sorted((LRM / "2017").glob("section-*.md")))
    out["2017"] = "found" if not words or any(w.group(1) in whole for w in words) else "not found"
    return out


def probe() -> int:
    """`CAPABILITY-BREADTH-EXPANSION.6b`: every construct the corpus lacks, through every tool."""
    import construct_probes as cp
    import yosys_warning_census as ywc

    for tool in ("verilator", "yosys", "iverilog"):
        if shutil.which(tool) is None:
            print(f"construct-census: FLOOR: {tool} is not installed", file=sys.stderr)
            return 2
    rows = json.loads(RESULTS.read_text())["family_rows"]
    needed = [canonical_construct_label(r["construct"]) for r in rows
              if not r["status"].startswith(("EMITTED", "BEHIND KNOB"))]
    assert len(needed) == len(set(needed))
    missing = sorted(set(needed) - set(cp.P) - set(cp.WAIVED))
    extra = sorted((set(cp.P) | set(cp.WAIVED)) - set(needed))
    if missing or extra:
        print(f"construct-census: FLOOR: rows with no probe {missing}; probes with no row {extra}", file=sys.stderr)
        return 2

    # A probe must contain what its row claims, or its verdict is about something else.
    detectors = {label: dets for _family, label, dets, _gate, _src in F}
    unproved = []
    for label, (_clause, forms) in cp.P.items():
        for name, source in forms:
            found = analyze(strip_comments(source))
            raw_comment = "comment" in " ".join(detectors[label]) and "//" in source
            if not (set(detectors[label]) & set(found)) and not raw_comment:
                unproved.append(f"{label} / {name}")
    if unproved:
        print(f"construct-census: FLOOR: {len(unproved)} probe(s) do not fire their own row's detector:", file=sys.stderr)
        for item in unproved:
            print(f"  {item}", file=sys.stderr)
        return 2

    shutil.rmtree(PROBE_DIR, ignore_errors=True)
    tmp = PROBE_DIR / "tmp"
    tmp.mkdir(parents=True)
    env = {**os.environ, "TMPDIR": str(tmp)}
    plans = ywc.plans_from_source((ROOT / "src" / "downstream" / "mod.rs").read_text())

    # Controls: a run whose controls fail measured nothing.
    failed_controls = []
    for name, (source, expected) in cp.CONTROLS.items():
        result = run_form(name, source, plans, PROBE_DIR / "controls" / re.sub(r"\W+", "_", name), env)
        for tool, want in expected.items():
            got = form_verdict(result, tool)
            if got != want:
                failed_controls.append(f"{name}: {tool} read {got}, expected {want}")
    if failed_controls:
        print("construct-census: FLOOR: controls failed:", *failed_controls, sep="\n  ", file=sys.stderr)
        return 2

    out = {}
    for index, label in enumerate(needed):
        if label in cp.WAIVED:
            out[label] = {"waived": cp.WAIVED[label]}
            continue
        clause, forms = cp.P[label]
        out[label] = {"check": clause_check(label, clause), "forms": [
            run_form(name, source, plans, PROBE_DIR / str(index) / str(number), env)
            for number, (name, source) in enumerate(forms)]}
        print(f"{index + 1}/{len(needed)} {label[:60]}", flush=True)
    shutil.rmtree(tmp, ignore_errors=True)
    versions = {
        "verilator": subprocess.run(["verilator", "--version"], capture_output=True, text=True).stdout.strip()[:40],
        "yosys": subprocess.run(["yosys", "--version"], capture_output=True, text=True).stdout.strip()[:30],
        "iverilog": subprocess.run(["iverilog", "-V"], capture_output=True, text=True).stdout.splitlines()[0][:40],
    }
    PROBES.write_text(json.dumps({"versions": versions, "controls": list(cp.CONTROLS), "rows": out}, indent=1))
    forms_run = sum(len(v.get("forms", [])) for v in out.values())
    print(f"probed {len(out)} rows, {forms_run} forms; {len(cp.WAIVED)} waived; {len(cp.CONTROLS)} controls passed")
    bad = {label: v["check"] for label, v in out.items() if "check" in v and "not found" in v["check"].get("2023", "") + v["check"].get("2017", "") or ("check" in v and "no section" in v["check"].get("2023", ""))}
    print(f"clause checks with a problem: {len(bad)}")
    for label, check in bad.items():
        print(f"  {label[:60]}: {check}")
    return 0


STATUS_WORDS = {
    "EMITTED": "emitted by default",
    "BEHIND KNOB": "behind a knob",
    "NOT IN THE 11 PROFILES": "reachable, in no profile",
    "LANE ONLY": "non-DUT lanes only",
    "NOT EMITTED": "not emitted",
}


def status_word(status: str) -> str:
    return next((word for key, word in STATUS_WORDS.items() if status.startswith(key)), status)


def canonical_construct_label(label: str) -> str:
    # The recorded probe tested binary XNOR under the older combined label.
    if label == "Binary `~^` / `^~` / `~&` / `~|`":
        return "Binary `~^` / `^~`"
    return label


def chapter() -> int:
    """Render the census report from the saved scan and probe results."""
    data = json.loads(RESULTS.read_text())
    rows = data["family_rows"]
    for row in rows:
        row["construct"] = canonical_construct_label(row["construct"])
    assert rows, "no rows to write"
    denominator = data["denominator_artifacts"]
    assert denominator == 220, denominator
    tally = collections.Counter(status_word(r["status"]) for r in rows)
    assert sum(tally.values()) == len(rows)
    import construct_rulings as cr

    probes = json.loads(PROBES.read_text())
    probed = {canonical_construct_label(label): result for label, result in probes["rows"].items()}
    assert len(probed) == len(probes["rows"]), "duplicate probe after normalizing construct labels"
    unruled = sorted(r["construct"] for r in rows if not r["status"].startswith(("EMITTED", "BEHIND KNOB")) and r["construct"] not in cr.RULINGS)
    unknown = sorted(set(cr.RULINGS) - {r["construct"] for r in rows})
    assert not unruled and not unknown, (unruled, unknown)
    for row in rows:
        if not row["status"].startswith(("EMITTED", "BEHIND KNOB")):
            assert row["construct"] in probed, row["construct"]
    measured = {label: r for label, r in probed.items() if "forms" in r}
    forms = [f for r in measured.values() for f in r["forms"]]
    assert all(len(set(f["verilator"].values())) == 1 for f in forms), "Verilator's modes now differ: rewrite that sentence"
    assert all(r["check"]["2023"] == "found" and r["check"]["2017"] == "found" for r in measured.values()), "a clause check failed"
    all_accept = [l for l, r in measured.items() if all(row_cell(r["forms"], t) == "accept" for t in ("verilator", "yosys", "iverilog"))]
    yosys_accepts = [l for l, r in measured.items() if row_cell(r["forms"], "yosys") == "accept"]
    bad_verdicts = [(l, f, t) for l, r in measured.items() for f in r["forms"] for t in ("verilator", "yosys", "iverilog")
                    if form_verdict(f, t) in ("internal error", "crash", "timeout")]
    out = [
        "<!-- Generated by scripts/construct_census.py. Edit the tool, not this file. -->",
        "",
        "# What ANVIL Emits, Construct by Construct",
        "",
        "This chapter answers two questions for each SystemVerilog construct: does ANVIL emit it, and what",
        "turns it on? It is a measurement of generated output, and not a statement of intent. **A construct",
        "marked not emitted is not a promise to add it, and a construct marked emitted is not a claim that",
        "tools handle it correctly.**",
        "",
        f"The tables come from {denominator} generated artifacts, 20 seeds of each of the 11 campaign profiles, plus 80",
        "from the two non-DUT lanes. Comments are stripped and the text is tokenized, so a wire named `and_0`",
        f"can never count as `and`. Of {len(rows)} construct rows:",
        "",
        "| Status | Rows | Meaning |",
        "| --- | --- | --- |",
    ]
    meaning = {
        "emitted by default": "Appears at default knobs.",
        "behind a knob": "Appears only when a knob turns it on.",
        "reachable, in no profile": "A knob can produce it, but no campaign profile does, so no campaign exercises it.",
        "non-DUT lanes only": "Only the microdesign or frontend lane writes it.",
        "not emitted": "Appears nowhere in the corpus.",
    }
    for word, text in meaning.items():
        out.append(f"| {word} | {tally.get(word, 0)} | {text} |")
    out += [
        "",
        f"Of the 248 reserved words in IEEE 1800-2023 Annex B, {len(data['keywords_seen'])} appear. No artifact holds a system function",
        "such as `$clog2`, a preprocessor directive, an attribute, or a signed type.",
        "",
        "**What this does not tell you.** The keyword list is checked against the standard, but the rows for",
        "forms such as a wildcard port connection are a hand-written walk of the language, so a form nobody",
        "listed has no row. The corpus is finite, so a rare construct could be missed, though the source reading",
        "behind each zero makes that unlikely. Which of these are worth adding is a separate question.",
        "",
        "## What tools make of the constructs ANVIL does not emit",
        "",
        f"Each construct ANVIL lacks was written as a small source file and given to {probes['versions']['verilator'].split(' 20')[0]}, "
        f"{probes['versions']['yosys'].split(' (')[0]} and Icarus Verilog 13.0, using the same plans and the same verdict rules as ANVIL's gates: {len(measured)} rows,",
        f"{len(forms)} forms, and {len(probed) - len(measured)} rows waived with a stated reason. {len(all_accept)} rows are accepted by all three, and Yosys accepts {len(yosys_accepts)}.",
        "",
        "| Verdict | What it means |",
        "| --- | --- |",
        "| accept | Ran clean, with no warning. |",
        "| warn | Finished with a warning. ANVIL's gates treat any warning as a failure. |",
        "| reject | Refused the file. |",
        "| internal error | Reported a fault in the tool itself. This is a tool bug. |",
        "| `N of M accept` | The row has M forms, because `time` and `real` need not behave alike. |",
        "",
        "**None of these is new to a recent standard.** Every construct's word appears in the 1800-2017 LRM, and Verilator's",
        "verdict did not change between 1800-2012, 2017 and 2023 on any form. So adding them is breadth inside what every",
        "tool here already reads, and none would exercise version targeting.",
        "",
        "**A verdict is about one small form.** `accept` shows a tool took this spelling, and says nothing about whether it",
        "computed the right answer, or about how it behaves in a large design. A probe has to contain its construct before",
        "its verdict counts, and every run holds controls that must read as expected: known-good code, garbage, `union soft`",
        "in Yosys and an interface port in Icarus. The reject and warn notes were read by hand, and fixing what that found in",
        "the snippets and the classifier took the rows all three accept from 96 to 110, so other mistakes may remain.",
        "",
        "### Tool bugs this found",
        "",
        "Asking tools about constructs nothing here had ever sent them turned up faults in legal code:",
        "",
        "| Construct | Tool | What it reported |",
        "| --- | --- | --- |",
        *[f"| {l}: `{f['form']}` | {t} | {next((n for k, n in f['notes'].items() if k.startswith(t)), '').replace('|', chr(92) + '|')} |" for l, f, t in bad_verdicts],
        "",
        "The Icarus report on `break` and `continue` is the harder kind to see, because Icarus prints it and then exits 0.",
        "",
        "## What should be added, in order",
        "",
        "Every row is ruled below: delivered, accepted or declined. The criteria were committed before any tool was probed, so",
        "they could not be fitted to the results. They ask four gating questions, whether it is synthesizable, valid by",
        "construction, accepted somewhere, and more than a synonym, and then what it would do. The order is an argument in words",
        "and not a score, so you can disagree with a specific step.",
        "",
        "**Breadth is not the most valuable next step.** A survey of published work finds that ANVIL's largest gap is checking",
        "results, not generating constructs: most bugs fuzzers report are wrong answers, and ANVIL's main loop asks only whether",
        "a tool accepted the input. So \"first\" here means first among constructs.",
        "",
        "| Order | Group | Rows | Why | What it needs |",
        "| --- | --- | --- | --- | --- |",
        *md_table(["Order", "Group", "Rows", "Why", "What it needs"], [[g[0], g[2], len(cr.R[gid]), g[3], g[4]] for gid, g in sorted(((i, x) for i, x in cr.GROUPS.items() if x[1] == "accepted"), key=lambda kv: kv[1][0])]).splitlines()[2:],
        "",
        "Declined rows keep a stated reason and what would reopen them:",
        "",
        "| Group | Rows | Why | What would reopen it |",
        "| --- | --- | --- | --- |",
        *md_table(["Group", "Rows", "Why", "What would reopen it"], [[g[2], len(cr.R[gid]), g[3], g[4]] for gid, g in cr.GROUPS.items() if g[1] == "declined"]).splitlines()[2:],
        "",
        "To reproduce it:",
        "",
        "<!-- book-test: skip — builds the release binary and generates a large corpus -->",
        "```bash",
        "python3 scripts/construct_census.py all",
        "```",
        "",
    ]
    families = []
    for row in rows:
        if row["family"] not in families:
            families.append(row["family"])
    for family in families:
        out += [f"## {family}", ""]
        table = []
        for row in rows:
            if row["family"] != family:
                continue
            count = "n/a" if row["artifacts"] is None else row["artifacts"]
            how = row["how"]
            if how in ("", "-") or status_word(row["status"]) == "not emitted":
                how = ""
            entry = probed.get(row["construct"], {})
            if "forms" in entry:
                cells = [entry["check"]["clause"]] + [row_cell(entry["forms"], t) for t in ("verilator", "yosys", "iverilog")]
            elif "waived" in entry:
                cells = ["", "not probed", "not probed", "not probed"]
            else:
                cells = ["", "", "", ""]
            group = cr.GROUPS.get(cr.RULINGS.get(row["construct"]))
            ruling = "delivered" if group is None else (f"accepted: {group[2].lower()}" if group[1] == "accepted" else f"{group[1]}: {group[2].lower()}")
            table.append([row["construct"], status_word(row["status"]), count, how, *cells, ruling])
        out += [md_table(["Construct", "Status", f"Artifacts of {denominator}", "What turns it on", "Clause", "Verilator", "Yosys", "Icarus", "Ruling"], table), ""]
    CHAPTER.write_text("\n".join(out))
    print(f"wrote {CHAPTER.relative_to(ROOT)}: {len(rows)} rows, tally {dict(tally)}")
    return 0


# Concrete detector keys supersede their lexical or aggregate tallies here.
# New lexical keys still need either a construct row or an explicit alias.
INVENTORY_TALLY_KEYS = frozenset(
    f"kw.{word}" for word in """
    always_comb and automatic begin default else end endcase endfunction endgenerate
    endmodule endpackage endtask for function generate input int localparam negedge
    not or output packed parameter posedge priority task union unique xor
    """.split()
) | frozenset(
    f"op.{token}" for token in "! & ' +: .* :: <= ^ ^~ | ~ ~& ~^ ~|".split()
) | {
    "expr.binary_%", "expr.binary_/",
    "mod.modules",
    "param.override_named", "param.symbolic_width_decl",
    "seq.edge_plus_async", "seq.memory_block", "seq.single_edge",
    "stmt.nonblocking_under_if",
}

INVENTORY_MACROS = {
    "pp.`ANVIL_DUT_ASSIGN",
    "pp.`ANVIL_DUT_ASSIGN_BASE",
    "pp.`ANVIL_DUT_ASSIGN_EXPAND",
}


def emitted_inventory(occurrences: collections.Counter, rows: list) -> dict[str, bool]:
    observed = {key for key, hits in occurrences.items() if hits}
    declared = {key for _, _, detectors, _, _ in rows for key in detectors}
    unmapped = observed - declared - INVENTORY_TALLY_KEYS - INVENTORY_MACROS
    if unmapped:
        raise SystemExit(f"construct detectors without an inventory row: {', '.join(sorted(unmapped))}")
    if observed & INVENTORY_MACROS:
        observed.add("pp.ANY")
    if any(key.startswith("sys.") for key in observed):
        observed.add("sys.ANY")
    return {label: bool(observed.intersection(detectors)) for _, label, detectors, _, _ in rows}


def inventory_file_report(paths: list[str]) -> dict:
    if not paths:
        raise SystemExit("inventory check expects at least one generated SystemVerilog source")
    occurrences = scan_source_files(paths)
    if not occurrences["kw.module"]:
        raise SystemExit("inventory check found no module in the supplied sources")
    return {"files": len(paths), "emitted": emitted_inventory(occurrences, F)}


def check_inventory(path: str, sources: list[str]) -> int:
    saved = json.loads(pathlib.Path(path).read_text())
    if not isinstance(saved, dict):
        raise SystemExit("inventory report must be a JSON object")
    actual = inventory_file_report(sources)
    saved_rows = saved.get("emitted")
    if not isinstance(saved_rows, dict):
        raise SystemExit("inventory report has no emitted column")
    if actual["files"] != saved.get("files"):
        raise SystemExit("inventory report has a different source file count")
    actual_rows = actual["emitted"]
    differences = [
        label for label in sorted(saved_rows.keys() | actual_rows.keys())
        if label not in saved_rows
        or label not in actual_rows
        or saved_rows[label] is not actual_rows[label]
    ]
    if differences:
        raise SystemExit("inventory emitted column differs for: " + ", ".join(differences))
    print(f"inventory: {len(actual_rows)} rows agree with {actual['files']} sources")
    return 0


def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else "all"
    if cmd in ("selftest", "--self-test"):
        return selftest()
    if cmd == "scan-files":
        return scan_files(sys.argv[2:])
    if cmd == "inventory-files":
        print(json.dumps(inventory_file_report(sys.argv[2:]), sort_keys=True))
        return 0
    if cmd == "check-inventory":
        if len(sys.argv) < 4:
            raise SystemExit("check-inventory expects a report and generated SystemVerilog sources")
        return check_inventory(sys.argv[2], sys.argv[3:])
    if cmd == "chapter":
        return chapter()
    if cmd == "probe":
        return probe()
    if cmd == "generate":
        return generate()
    if cmd == "sweep":
        return sweep()
    if cmd == "scan":
        return scan()
    if cmd == "all":
        if selftest():
            return 1
        build()
        return generate() or sweep() or scan() or probe() or chapter()
    raise SystemExit(__doc__)


if __name__ == "__main__":
    raise SystemExit(main())
