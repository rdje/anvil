"""One small SystemVerilog source per construct row, for `construct_census.py probe`.

`CAPABILITY-BREADTH-EXPANSION.6b`. Each entry maps a row of the construct inventory to its IEEE 1800 clause and
to one or more forms, each a complete source file. A row with several forms gets a verdict per form, because
`time` and `real` need not be treated alike. `WAIVED` names the rows with no probe and says why, so that no row is
silently skipped.

The census refuses a probe that does not fire its own row's detector, so a typo cannot pass as a measurement of a
construct the source does not contain.
"""

from __future__ import annotations

PORTS = "input logic clk, input logic rst_n, input logic [7:0] a, input logic [7:0] b, output logic [7:0] y"


def m(body: str, before: str = "", ports: str = PORTS) -> str:
    """A complete module `p` holding `body`, after anything that must sit outside it."""
    return f"{before}\nmodule p({ports});\n{body}\nendmodule\n"


def child(body: str = "assign y = a;") -> str:
    return f"module c(input logic [7:0] a, output logic [7:0] y);\n{body}\nendmodule\n"


CONTROLS = {
    "accepted by all": (m("assign y = a & b;"), {"verilator": "accept", "yosys": "accept", "iverilog": "accept"}),
    "garbage rejected by all": ("module p(;\nthis is not systemverilog\n", {"verilator": "reject", "yosys": "reject", "iverilog": "reject"}),
    "union soft rejected by Yosys": (m("union soft { logic [7:0] w; logic [3:0] n; } u;\nassign u.w = a;\nassign y = u.w;"), {"yosys": "reject"}),
    "interface port rejected by Icarus": ("interface i; logic [7:0] d; endinterface\nmodule p(i b, output logic [7:0] y);\nassign y = b.d;\nendmodule\n", {"iverilog": "reject"}),
}

WAIVED = {
    "any macro use `` `NAME ``": "derived from the directive rows above it",
    "any `$` token": "derived from the system function rows above it",
    "Async FIFO / gray-pointer / req-ack / pulse sync / reset sync": "a design pattern and not a construct, so it needs a generator feature to measure, and the book's non-goals cover it",
    "Implicit net (undeclared)": "the scan has no detector for it, so its probe cannot prove itself; ruled from the standard",
}


def sysfn(name: str, expr: str, clause: str, before: str = "") -> tuple[str, list[tuple[str, str]]]:
    return clause, [(name, m(f"logic [31:0] t;\nassign t = {expr};\nassign y = t[7:0];", before))]


def directive(name: str, text: str, clause: str = "22") -> tuple[str, list[tuple[str, str]]]:
    return clause, [(name, text)]


P: dict[str, tuple[str, list[tuple[str, str]]]] = {
    # ---- data types
    "`reg`": ("6.8", [("reg", m("reg [7:0] r;\nalways_comb r = a;\nassign y = r;"))]),
    "`bit` (2-state)": ("6.8", [("bit", m("bit [7:0] r;\nalways_comb r = a;\nassign y = r;"))]),
    "`byte`": ("6.11", [("byte", m("byte r;\nalways_comb r = a;\nassign y = r;"))]),
    "`shortint`": ("6.11", [("shortint", m("shortint r;\nalways_comb r = {8'h0, a};\nassign y = r[7:0];"))]),
    "`int` as a data signal or port": ("6.11", [("int", m("int r;\nalways_comb r = {24'h0, a};\nassign y = r[7:0];"))]),
    "`longint`": ("6.11", [("longint", m("longint r;\nalways_comb r = {56'h0, a};\nassign y = r[7:0];"))]),
    "`integer`": ("6.11", [("integer", m("integer r;\nalways_comb r = {24'h0, a};\nassign y = r[7:0];"))]),
    "`time` / `real` / `realtime` / `shortreal`": ("6.12", [
        ("time", m("time t;\nalways_comb t = 64'd1;\nassign y = t[7:0];")),
        ("real", m("real t;\nalways_comb t = 1.5;\nassign y = a;")),
        ("realtime", m("realtime t;\nalways_comb t = 1.5;\nassign y = a;")),
        ("shortreal", m("shortreal t;\nalways_comb t = 1.5;\nassign y = a;")),
    ]),
    "`signed` / `unsigned` keyword": ("6.11", [
        ("signed", m("logic signed [7:0] s;\nassign s = a;\nassign y = s >> 1;")),
        ("unsigned", m("logic unsigned [7:0] s;\nassign s = a;\nassign y = s;")),
    ]),
    "`enum`": ("6.19", [("enum", m("enum logic [1:0] {A, B, C} e;\nalways_comb if (a[0]) e = A; else e = B;\nassign y = {6'h0, e};"))]),
    "`struct` unpacked": ("7.2", [("unpacked", m("s_t s;\nalways_comb begin s.h = a[7:4]; s.l = a[3:0]; end\nassign y = {s.h, s.l};", "typedef struct { logic [3:0] h; logic [3:0] l; } s_t;"))]),
    "`typedef logic [N][W]` packed array": ("7.4", [("packed array", m("t_arr v;\nassign v = {a, b};\nassign y = v[0];", "typedef logic [1:0][7:0] t_arr;"))]),
    "`typedef logic [N:0]` packed 1-D (1-bit element)": ("7.4", [("packed 1-D", m("t_vec v;\nassign v = a;\nassign y = v;", "typedef logic [7:0] t_vec;"))]),
    "packed multi-dim declared outside a typedef": ("7.4", [("multi-dim", m("logic [1:0][7:0] v;\nassign v = {a, b};\nassign y = v[1];"))]),
    "`union packed`": ("7.3", [("union packed", m("u_t u;\nassign u.w = a;\nassign y = u.n;", "typedef union packed { logic [7:0] w; logic [1:0][3:0] n; } u_t;"))]),
    "`union tagged`": ("7.3.2", [("tagged", m("union tagged { logic [7:0] v; void none; } u;\nalways_comb u = tagged v a;\nassign y = a;"))]),
    "`parameter type`": ("6.20.3", [("parameter type", "module c #(parameter type T = logic [7:0]) (input T a, output T y);\nassign y = a;\nendmodule\n" + m("c #(.T(logic [7:0])) u (.a(a), .y(y));"))]),
    "`parameter logic` / untyped `parameter`": ("6.20.2", [
        ("parameter logic", "module p #(parameter logic [7:0] K = 8'h3) (input logic [7:0] a, output logic [7:0] y);\nassign y = a + K;\nendmodule\n"),
        ("untyped", "module p #(parameter K = 3) (input logic [7:0] a, output logic [7:0] y);\nassign y = a + K;\nendmodule\n"),
    ]),
    "`localparam int`": ("6.20.4", [("localparam int", m("localparam int K = 3;\nassign y = a + K[7:0];"))]),
    "`const` variable": ("6.20.6", [("const", m("const logic [7:0] k = 8'h3;\nassign y = a + k;"))]),
    "`var` keyword": ("6.8", [("var", m("var logic [7:0] r;\nalways_comb r = a;\nassign y = r;"))]),
    "`string` / `chandle` / `event` / `void`": ("6.16", [
        ("string", m('string s = "x";\nassign y = a;')),
        ("chandle", m("chandle c;\nassign y = a;")),
        ("event", m("event e;\nassign y = a;")),
        ("void", m("function automatic void f(); endfunction\nassign y = a;")),
    ]),
    "Assignment pattern `'{...}`": ("10.9", [("pattern", m("logic [3:0] s [1:0];\nassign s = '{a[7:4], a[3:0]};\nassign y = {s[1], s[0]};"))]),
    "Unbased unsized `'0` / `'1` / `'x` / `'z`": ("5.7.1", [
        ("'0", m("assign y = a[0] ? a : '0;")),
        ("'1", m("assign y = a[0] ? a : '1;")),
        ("'x", m("assign y = a[0] ? a : 'x;")),
        ("'z", m("assign y = a[0] ? a : 'z;")),
    ]),
    "Octal literal `N'o`": ("5.7.1", [("octal", m("assign y = a + 8'o17;"))]),
    "Signed literal `N'sh`": ("5.7.1", [("signed literal", m("assign y = a + 8'sh1f;"))]),
    "Unsized based `'h1`": ("5.7.1", [("unsized", m("assign y = a + 'h1;"))]),
    "`x` or `z` in a literal": ("5.7.1", [
        ("x", m("assign y = a[0] ? a : 8'hxx;")),
        ("z", m("assign y = a[0] ? a : 8'hzz;")),
    ]),
    "`_` digit separator": ("5.7.1", [("underscore", m("assign y = a + 8'b0000_0001;"))]),
    # ---- operators
    "`/`": ("11.4.3", [("divide", m("assign y = a / (b | 8'h1);"))]),
    "`%`": ("11.4.3", [("modulo", m("assign y = a % (b | 8'h1);"))]),
    "`**`": ("11.4.3", [("power", m("assign y = a ** 2;"))]),
    "Unary `-`": ("11.4.3", [("unary minus", m("assign y = -a;"))]),
    "Unary `+`": ("11.4.3", [("unary plus", m("assign y = +a;"))]),
    "`<<<`": ("11.4.10", [("arith left", m("assign y = a <<< b[2:0];"))]),
    "`>>>`": ("11.4.10", [("arith right", m("logic signed [7:0] s;\nassign s = a;\nassign y = s >>> b[2:0];"))]),
    "`===`": ("11.4.5", [("case equality", m("assign y = {7'h0, a === b};"))]),
    "`!==`": ("11.4.5", [("case inequality", m("assign y = {7'h0, a !== b};"))]),
    "Wildcard `==?`": ("11.4.6", [("wildcard eq", m("assign y = {7'h0, a ==? 8'b1010_xxxx};"))]),
    "Wildcard `!=?`": ("11.4.6", [("wildcard ne", m("assign y = {7'h0, a !=? 8'b1010_xxxx};"))]),
    "Reduction `~&` `~|` `~^` `^~`": ("11.4.9", [
        ("nand", m("assign y = {7'h0, ~&a};")),
        ("nor", m("assign y = {7'h0, ~|a};")),
        ("xnor", m("assign y = {7'h0, ~^a};")),
        ("xnor alt", m("assign y = {7'h0, ^~a};")),
    ]),
    "Binary `~^` / `^~` / `~&` / `~|`": ("11.4.8", [
        ("~^", m("assign y = a ~^ b;")),
        ("^~", m("assign y = a ^~ b;")),
    ]),
    "Logical `&&`": ("11.4.7", [("and", m("assign y = {7'h0, a[0] && b[0]};"))]),
    "Logical `||`": ("11.4.7", [("or", m("assign y = {7'h0, a[0] || b[0]};"))]),
    "Implication `->`": ("11.4.7", [("implication", m("assign y = {7'h0, a[0] -> b[0]};"))]),
    "Equivalence `<->`": ("11.4.7", [("equivalence", m("assign y = {7'h0, a[0] <-> b[0]};"))]),
    "Streaming `{<<{x}}`": ("11.4.14", [("streaming", m("assign y = {<<{a}};"))]),
    "`inside`": ("11.4.13", [("inside", m("assign y = {7'h0, a inside {8'h1, 8'h2}};"))]),
    "`dist`": ("18.5.4", [("dist", m("assign y = a;\nclass k; rand bit [1:0] v; constraint c { v dist {0 := 1, 1 := 2}; } endclass"))]),
    "Compound assign `+=` `-=` `*=` `/=` `%=` `&=` `|=` `^=` `<<=` `>>=` `<<<=` `>>>=`": ("11.4.1", [
        ("+=", m("always_comb begin y = a; y += b; end")),
        ("&=", m("always_comb begin y = a; y &= b; end")),
        ("<<=", m("always_comb begin y = a; y <<= 1; end")),
    ]),
    "`--`": ("11.4.2", [("decrement", m("always_comb begin y = a; y--; end"))]),
    "Indexed part-select `-:`": ("11.5.1", [("-:", m("assign y = {4'h0, a[7-:4]};"))]),
    "Symbolic part-select `x[W-1:0]`": ("11.5.1", [("symbolic", m("localparam int W = 4;\nassign y = {4'h0, a[W-1:0]};"))]),
    "Cast `T'(x)` / `N'(x)`": ("6.24", [
        ("size cast", m("assign y = 8'(a);")),
        ("type cast", m("assign y = t8'(a);", "typedef logic [7:0] t8;")),
    ]),
    # ---- procedural
    "`always_latch`": ("9.2.2.3", [("always_latch", m("always_latch if (a[0]) y = b;"))]),
    "`always @*` / `always @(*)`": ("9.4.2.2", [
        ("@*", m("always @* y = a;")),
        ("@(*)", m("always @(*) y = a;")),
    ]),
    "Plain `always @(...)`": ("9.2.2", [("plain always", m("always @(posedge clk) y <= a;"))]),
    "`initial` / `final`": ("9.2.1", [
        ("initial", m("logic [7:0] r;\ninitial r = 8'h1;\nassign y = r;")),
        ("final", m("assign y = a;\nfinal begin end")),
    ]),
    "`unique if` / `priority if` / `unique0 if`": ("12.4.2", [
        ("unique if", m("always_comb unique if (a[0]) y = a; else y = b;")),
        ("priority if", m("always_comb priority if (a[0]) y = a; else y = b;")),
        ("unique0 if", m("always_comb unique0 if (a[0]) y = a; else y = b;")),
    ]),
    "`casex`": ("12.5.1", [("casex", m("always_comb casex (a[1:0]) 2'b1x: y = a; default: y = b; endcase"))]),
    "`case ... inside`": ("12.5.4", [("case inside", m("always_comb case (a[1:0]) inside 2'b00, 2'b01: y = a; default: y = b; endcase"))]),
    "`case ... matches`": ("12.6.1", [("case matches", m("always_comb case (a[1:0]) matches 2'b00: y = a; default: y = b; endcase"))]),
    "`unique0` on case": ("12.5.3", [("unique0 case", m("always_comb unique0 case (a[1:0]) 2'b00: y = a; default: y = b; endcase"))]),
    "`foreach`": ("12.7.3", [("foreach", m("logic [7:0] r [1:0];\nassign r[0] = a;\nassign r[1] = b;\nalways_comb begin y = 8'h0; foreach (r[i]) y ^= r[i]; end"))]),
    "`while` / `do...while`": ("12.7", [
        ("while", m("always_comb begin int i; i = 0; y = a; while (i < 2) begin y = y + b; i = i + 1; end end")),
        ("do while", m("always_comb begin int i; i = 0; y = a; do begin y = y + b; i = i + 1; end while (i < 2); end")),
    ]),
    "`repeat` / `forever`": ("12.7", [
        ("repeat", m("always_comb begin y = a; repeat (2) y = y + b; end")),
        ("forever", m("assign y = a;\ninitial forever #1 ;")),
    ]),
    "`break` / `continue`": ("12.8", [
        ("break", m("always_comb begin y = a; for (int i = 0; i < 4; i++) begin if (i == 2) break; y = y + b; end end")),
        ("continue", m("always_comb begin y = a; for (int i = 0; i < 4; i++) begin if (i == 2) continue; y = y + b; end end")),
    ]),
    "`return`": ("13.4.1", [("return", m("function automatic logic [7:0] f(input logic [7:0] x); return x + 1; endfunction\nassign y = f(a);"))]),
    "Local variable in a procedural block": ("9.3.1", [("local", m("always_comb begin logic [7:0] t; t = a & b; y = t; end"))]),
    "`force` / `release` / `deassign` / `disable` / `wait`": ("10.6", [
        ("force", m("assign y = a;\nlogic [7:0] w;\ninitial force w = 8'h1;")),
        ("release", m("assign y = a;\nlogic [7:0] w;\ninitial release w;")),
        ("disable", m("assign y = a;\ninitial begin : b0 disable b0; end")),
        ("wait", m("assign y = a;\ninitial wait (a[0]);")),
    ]),
    # ---- hierarchy
    "Multiple modules in one .sv": ("3.3", [("two modules", child() + m("c u (.a(a), .y(y));"))]),
    "Positional param override `#(n)`": ("23.10", [("positional", "module c #(parameter int W = 8) (input logic [W-1:0] a, output logic [W-1:0] y);\nassign y = a;\nendmodule\n" + m("c #(8) u (.a(a), .y(y));"))]),
    "`defparam`": ("23.10.1", [("defparam", "module c #(parameter int K = 1) (input logic [7:0] a, output logic [7:0] y);\nassign y = a + K[7:0];\nendmodule\n" + m("c u (.a(a), .y(y));\ndefparam u.K = 2;"))]),
    "`for (genvar i...)` inline": ("27.4", [("inline genvar", m("assign y = a;\nlogic [3:0] w;\nfor (genvar i = 0; i < 4; i++) begin : g assign w[i] = a[i]; end"))]),
    "Generate `if`/`else`": ("27.5", [("generate if", m("localparam int K = 1;\ngenerate if (K == 1) begin : g assign y = a; end else begin : h assign y = b; end endgenerate"))]),
    "Generate `case`": ("27.5", [("generate case", m("localparam int K = 1;\ngenerate case (K) 1: begin : g assign y = a; end default: begin : h assign y = b; end endcase endgenerate"))]),
    "Generate construct without `generate` keyword": ("27.3", [
        ("bare if", m("localparam int K = 1;\nif (K == 1) begin : g assign y = a; end else begin : h assign y = b; end")),
        ("bare case", m("localparam int K = 1;\ncase (K) 1: begin : g assign y = a; end default: begin : h assign y = b; end endcase")),
    ]),
    "`interface` / `modport`": ("25.3", [
        ("no port", "interface i; logic [7:0] d; endinterface\n" + m("i u();\nassign u.d = a;\nassign y = u.d;")),
        ("port", "interface i; logic [7:0] d; endinterface\nmodule c(i b, input logic [7:0] a);\nassign b.d = a;\nendmodule\n" + m("i u();\nc k(.b(u), .a(a));\nassign y = u.d;")),
        ("modport", "interface i; logic [7:0] d; modport s (output d); endinterface\nmodule c(i.s b, input logic [7:0] a);\nassign b.d = a;\nendmodule\n" + m("i u();\nc k(.b(u), .a(a));\nassign y = u.d;")),
    ]),
    "`virtual` interface": ("25.9", [("virtual", "interface i; logic [7:0] d; endinterface\n" + m("virtual i v;\nassign y = a;"))]),
    "`package...endpackage`": ("26.2", [("package", "package k; localparam logic [7:0] K = 8'd1; endpackage\n" + m("assign y = a + k::K;"))]),
    "`import p::*`": ("26.3", [("import", "package k; localparam logic [7:0] K = 8'd1; endpackage\n" + m("import k::*;\nassign y = a + K;"))]),
    "Package-qualified `p::K`": ("26.3", [("qualified", "package k; localparam logic [7:0] K = 8'd1; endpackage\n" + m("assign y = a + k::K;"))]),
    "Non-automatic `function`": ("13.4", [("static function", m("function logic [7:0] f(input logic [7:0] x); f = x + 1; endfunction\nassign y = f(a);"))]),
    "`function void`": ("13.4.1", [("void function", m("function automatic void f(); endfunction\nalways_comb begin f(); y = a; end"))]),
    "Non-automatic `task`": ("13.3", [("static task", m("task t(input logic [7:0] x, output logic [7:0] z); z = x + 1; endtask\nalways_comb t(a, y);"))]),
    "`bind`": ("23.11", [("bind", "module c(input logic [7:0] a);\nendmodule\n" + m("assign y = a;\n") + "bind p c u (.a(a));\n")]),
    "`alias`": ("10.11", [("alias", m("wire [7:0] w;\nwire [7:0] v;\nalias w = v;\nassign w = a;\nassign y = v;"))]),
    "`config` / `library`": ("33.4", [("config", m("assign y = a;") + "config cfg; design p; default liblist work; endconfig\n")]),
    "Port style non-ANSI": ("23.2.2.1", [("non-ANSI", "module p(a, y);\ninput [7:0] a;\noutput [7:0] y;\nassign y = a;\nendmodule\n")]),
    "No-port module `module m;` or `m #(...);`": ("23.2", [("no ports", "module c;\nendmodule\n" + m("c u ();\nassign y = a;"))]),
    "Instance with no port list `u ();`": ("23.3", [("no port list", "module c;\nendmodule\n" + m("c u ();\nassign y = a;"))]),
    "Connection: implicit `.a`": ("23.3.2.3", [("implicit", child() + m("c u (.a, .y);"))]),
    "Connection: wildcard `.*`": ("23.3.2.4", [("wildcard", child() + m("c u (.*);"))]),
    "Connection: positional": ("23.3.2.1", [("positional", child() + m("c u (a, y);"))]),
    "Instance array `u [3:0] (...)`": ("28.3.5", [("array", "module c(input logic a, output logic y);\nassign y = a;\nendmodule\n" + m("c u [7:0] (.a(a), .y(y));"))]),
    "`inout` / tristate `1'bz`": ("23.2.2", [("inout", "module p(inout wire [7:0] d, input logic e, input logic [7:0] a, output logic [7:0] y);\nassign d = e ? a : 8'bz;\nassign y = d;\nendmodule\n")]),
    "`tri` / `tri0` / `tri1` / `triand` / `trior` / `trireg`": ("6.6", [
        ("tri", m("tri [7:0] w;\nassign w = a;\nassign y = w;")),
        ("tri0", m("tri0 [7:0] w;\nassign w = a;\nassign y = w;")),
        ("tri1", m("tri1 [7:0] w;\nassign w = a;\nassign y = w;")),
        ("triand", m("triand [7:0] w;\nassign w = a;\nassign w = b;\nassign y = w;")),
        ("trior", m("trior [7:0] w;\nassign w = a;\nassign w = b;\nassign y = w;")),
        ("trireg", m("trireg [7:0] w;\nassign w = a;\nassign y = w;")),
    ]),
    "`wand` / `wor`": ("6.6", [
        ("wand", m("wand [7:0] w;\nassign w = a;\nassign w = b;\nassign y = w;")),
        ("wor", m("wor [7:0] w;\nassign w = a;\nassign w = b;\nassign y = w;")),
    ]),
    "`uwire` / `interconnect` / `nettype`": ("6.6", [
        ("uwire", m("uwire [7:0] w;\nassign w = a;\nassign y = w;")),
        ("interconnect", m("interconnect w;\nassign y = a;")),
        ("nettype", m("mynet w;\nassign w = a;\nassign y = w;", "nettype logic [7:0] mynet;")),
    ]),
    "`supply0` / `supply1`": ("6.6", [
        ("supply0", m("supply0 g;\nassign y = {a[7:1], g};")),
        ("supply1", m("supply1 v;\nassign y = {a[7:1], v};")),
    ]),
    "Gate primitives `and or nand nor xor xnor not buf`": ("28.4", [
        ("and", m("assign y[7:1] = a[7:1];\nand g (y[0], a[0], b[0]);")),
        ("xor", m("assign y[7:1] = a[7:1];\nxor g (y[0], a[0], b[0]);")),
        ("not", m("assign y[7:1] = a[7:1];\nnot g (y[0], a[0]);")),
    ]),
    "`bufif*` / `notif*` / MOS / `tran*` / `pullup` / `pulldown`": ("28.5", [
        ("bufif1", m("wire w;\nbufif1 g (w, a[0], b[0]);\nassign y = {a[7:1], w};")),
        ("nmos", m("wire w;\nnmos g (w, a[0], b[0]);\nassign y = {a[7:1], w};")),
        ("tran", m("wire w;\nwire v;\ntran g (w, v);\nassign y = a;")),
        ("pullup", m("wire w;\npullup g (w);\nassign y = {a[7:1], w};")),
    ]),
    "UDP `primitive...table`": ("29.2", [("udp", "primitive u1(output o, input i);\ntable\n0 : 0;\n1 : 1;\nendtable\nendprimitive\n" + m("assign y[7:1] = a[7:1];\nu1 g (y[0], a[0]);"))]),
    "`specify` / `specparam`": ("30.3", [("specify", "module p(input a, output y);\nassign y = a;\nspecify\n(a => y) = 1;\nendspecify\nendmodule\n")]),
    "Hierarchical reference `a.b`, other than aggregate ports or the soft-union overlay": ("23.6", [("hierarchical", "module c;\nlogic [7:0] d;\nendmodule\n" + m("c u ();\nassign u.d = a;\nassign y = u.d;"))]),
    # ---- sequential
    "Negedge clock": ("9.4.2", [("negedge", m("always_ff @(negedge clk or negedge rst_n) if (!rst_n) y <= 8'h0; else y <= a;"))]),
    "`edge` both-edge event": ("9.4.2", [("edge", m("always_ff @(edge clk) y <= a;"))]),
    "Async reset, active high `or posedge r`": ("9.4.2", [("active high", m("always_ff @(posedge clk or posedge rst_n) if (rst_n) y <= 8'h0; else y <= a;"))]),
    "Sync reset `@(posedge c)` + `if (!r)`": ("9.4.2", [("sync reset", m("always_ff @(posedge clk) begin if (!rst_n) y <= 8'h0; else y <= a; end"))]),
    "Flop with no reset": ("9.2.2.4", [("no reset", m("always_ff @(posedge clk) y <= a;"))]),
    "Enable as `if (en) q <= d` on a flop": ("9.2.2.4", [("enable", m("always_ff @(posedge clk or negedge rst_n) if (!rst_n) y <= 8'h0; else if (b[0]) y <= a;"))]),
    "Latch by any form": ("9.2.2.3", [("latch", m("always_latch if (b[0]) y = a;"))]),
    "RAM: true dual port / partial write / async read": ("7.4.4", [
        ("true dual port", "module p(input logic clk, input logic w0, input logic w1, input logic [1:0] a0, input logic [1:0] a1, input logic [7:0] d0, input logic [7:0] d1, output logic [7:0] q0, output logic [7:0] q1);\nlogic [7:0] mem_0 [0:3];\nalways_ff @(posedge clk) begin if (w0) mem_0[a0] <= d0; q0 <= mem_0[a0]; end\nalways_ff @(posedge clk) begin if (w1) mem_0[a1] <= d1; q1 <= mem_0[a1]; end\nendmodule\n"),
        ("partial write", m("logic [1:0] ix;\nassign ix = a[1:0];\nlogic [7:0] mem_0 [0:3];\nalways_ff @(posedge clk) begin if (b[0]) mem_0[ix][3:0] <= a[7:4]; y <= mem_0[ix]; end")),
        ("async read", m("logic [7:0] mem_0 [0:3];\nalways_ff @(posedge clk) if (b[0]) mem_0[a[1:0]] <= a;\nassign y = mem_0[b[2:1]];")),
    ]),
    "CDC N-flop synchronizer": ("9.2.2.4", [("3-flop", "module p(input logic clk_b, input logic rst_n_b, input logic d, output logic q);\nlogic s0, s1;\nalways_ff @(posedge clk_b or negedge rst_n_b) begin if (!rst_n_b) begin s0 <= 1'b0; s1 <= 1'b0; q <= 1'b0; end else begin s0 <= d; s1 <= s0; q <= s1; end end\nendmodule\n")]),
    "FSM states as `enum`": ("6.19", [("enum fsm", "typedef enum logic [1:0] {S0, S1, S2} st_t;\n" + m("st_t st;\nalways_ff @(posedge clk or negedge rst_n) if (!rst_n) st <= S0; else case (st) S0: st <= S1; S1: st <= S2; default: st <= S0; endcase\nassign y = {6'h0, st};"))]),
    "Clock gating / derived clock": ("9.4", [("gated", m("logic g;\nassign g = clk & b[0];\nalways_ff @(posedge g) y <= a;"))]),
    # ---- preprocessor
    "`` `define ``": directive("define", "`define K 8'h3\n" + m("assign y = a + `K;")),
    "`` `ifdef ``": directive("ifdef", "`define K\n" + m("`ifdef K\nassign y = a;\n`endif")),
    "`` `ifndef ``": directive("ifndef", m("`ifndef K\nassign y = a;\n`endif")),
    "`` `else ``": directive("else", m("`ifdef K\nassign y = b;\n`else\nassign y = a;\n`endif")),
    "`` `elsif ``": directive("elsif", "`define L\n" + m("`ifdef K\nassign y = b;\n`elsif L\nassign y = a;\n`endif")),
    "`` `endif ``": directive("endif", m("`ifndef K\nassign y = a;\n`endif")),
    "`` `include ``": directive("include", '`include "construct_probe_inc.svh"\n' + m("assign y = a;")),
    "`` `default_nettype ``": directive("default_nettype", "`default_nettype none\n" + m("assign y = a;") + "`default_nettype wire\n"),
    "`` `timescale ``": directive("timescale", "`timescale 1ns/1ps\n" + m("assign y = a;")),
    "`` `resetall ``": directive("resetall", "`resetall\n" + m("assign y = a;")),
    "`` `undef ``": directive("undef", "`define K 1\n`undef K\n" + m("assign y = a;")),
    "`` `undefineall ``": directive("undefineall", "`define K 1\n`undefineall\n" + m("assign y = a;")),
    "`` `pragma ``": directive("pragma", "`pragma protect begin\n`pragma protect end\n" + m("assign y = a;")),
    "`` `line ``": directive("line", '`line 10 "x.sv" 0\n' + m("assign y = a;")),
    "`` `celldefine ``": directive("celldefine", "`celldefine\n" + m("assign y = a;") + "`endcelldefine\n"),
    "`` `endcelldefine ``": directive("endcelldefine", "`celldefine\n" + m("assign y = a;") + "`endcelldefine\n"),
    "`` `unconnected_drive ``": directive("unconnected_drive", "`unconnected_drive pull0\n" + m("assign y = a;") + "`nounconnected_drive\n"),
    "`` `nounconnected_drive ``": directive("nounconnected_drive", "`unconnected_drive pull0\n" + m("assign y = a;") + "`nounconnected_drive\n"),
    "`` `begin_keywords ``": directive("begin_keywords", '`begin_keywords "1800-2012"\n' + m("assign y = a;") + "`end_keywords\n"),
    "`` `end_keywords ``": directive("end_keywords", '`begin_keywords "1800-2012"\n' + m("assign y = a;") + "`end_keywords\n"),
    # ---- attributes
    "`(* ... *)` attribute instance": ("5.12", [("attribute", m("(* keep *) logic [7:0] w;\nassign w = a;\nassign y = w;"))]),
    "Comment other than the one header line (e.g. `// synopsys full_case`)": ("5.4", [("pragma comment", m("always_comb case (a[1:0]) // synopsys full_case parallel_case\n2'b00: y = a; default: y = b; endcase"))]),
    # ---- assertions
    "Immediate `assert (x)`": ("16.3", [("assert", m("assign y = a;\nalways_comb assert (a == a);"))]),
    "`assume` / `cover`": ("16.2", [
        ("assume", m("assign y = a;\nalways_comb assume (a == a);")),
        ("cover", m("assign y = a;\nalways_comb cover (a == a);")),
    ]),
    "Concurrent `assert property`": ("16.5", [("property", m("assign y = a;\nassert property (@(posedge clk) a == a);"))]),
    "`sequence` / `expect` / `restrict`": ("16.8", [("sequence", m("assign y = a;\nsequence s; @(posedge clk) a[0] ##1 a[1]; endsequence"))]),
    "`covergroup`": ("19.3", [("covergroup", m("assign y = a;\ncovergroup g @(posedge clk); coverpoint a; endgroup"))]),
    "`checker`": ("17.2", [("checker", "checker k(input logic x);\nendchecker\n" + m("assign y = a;"))]),
    "`let`": ("11.12", [("let", m("let f(x) = x + 1;\nassign y = f(a);"))]),
    # ---- system functions
    "`$clog2`": ("20.8.1", [("$clog2", m("localparam int W = $clog2(16);\nassign y = {4'h0, a[W-1:0]};"))]),
    "`$bits`": sysfn("$bits", "$bits(a)", "20.6.2"),
    "`$signed`": ("20.5", [("$signed", m("assign y = $signed(a) >>> 1;"))]),
    "`$unsigned`": ("20.5", [("$unsigned", m("assign y = $unsigned(a);"))]),
    "`$size`": sysfn("$size", "$size(a)", "20.7"),
    "`$left`": sysfn("$left", "$left(a)", "20.7"),
    "`$right`": sysfn("$right", "$right(a)", "20.7"),
    "`$low`": sysfn("$low", "$low(a)", "20.7"),
    "`$high`": sysfn("$high", "$high(a)", "20.7"),
    "`$increment`": sysfn("$increment", "$increment(a)", "20.7"),
    "`$dimensions`": sysfn("$dimensions", "$dimensions(a)", "20.7"),
    "`$unpacked_dimensions`": sysfn("$unpacked_dimensions", "$unpacked_dimensions(a)", "20.7"),
    "`$countones`": sysfn("$countones", "$countones(a)", "20.9"),
    "`$countbits`": sysfn("$countbits", "$countbits(a, '1)", "20.9"),
    "`$onehot`": ("20.9", [("$onehot", m("assign y = {7'h0, $onehot(a)};"))]),
    "`$onehot0`": ("20.9", [("$onehot0", m("assign y = {7'h0, $onehot0(a)};"))]),
    "`$isunknown`": ("20.9", [("$isunknown", m("assign y = {7'h0, $isunknown(a)};"))]),
    "`$past`": ("16.9.3", [("$past", m("always_ff @(posedge clk) y <= $past(a);"))]),
    "`$rose`": ("16.9.3", [("$rose", m("always_ff @(posedge clk) y <= {7'h0, $rose(a[0])};"))]),
    "`$fell`": ("16.9.3", [("$fell", m("always_ff @(posedge clk) y <= {7'h0, $fell(a[0])};"))]),
    "`$stable`": ("16.9.3", [("$stable", m("always_ff @(posedge clk) y <= {7'h0, $stable(a[0])};"))]),
    "`$sampled`": ("16.9.3", [("$sampled", m("always_ff @(posedge clk) y <= $sampled(a);"))]),
    "`$typename`": ("20.6.1", [("$typename", m('assign y = a;\nstring s = $typename(a);'))]),
    "`$cast`": ("6.24.2", [("$cast", m("assign y = a;\ntypedef enum logic {X, Y} e_t;\ne_t e;\ninitial $cast(e, 1'b0);"))]),
    "`$display` / `$finish` / `$stop` / `$monitor` / `$random` / `$error` / `$fatal` / `$info` / `$warning`": ("21.2", [
        ("$display", m('assign y = a;\ninitial $display("x");')),
        ("$finish", m("assign y = a;\ninitial $finish;")),
        ("$error", m('assign y = a;\nalways_comb if (a == 8\'hff) $error("x");')),
        ("$random", m("logic [31:0] r;\ninitial r = $random;\nassign y = a;")),
    ]),
    # ---- other
    "`class` / `extends` / `new` / `rand` / `constraint`": ("8.3", [("class", m("assign y = a;\nclass k; int v; function new(); v = 0; endfunction endclass"))]),
    "`program` / `clocking`": ("24.3", [
        ("program", "program q;\nendprogram\n" + m("assign y = a;")),
        ("clocking", m("assign y = a;\nclocking cb @(posedge clk); input a; endclocking")),
    ]),
    "`fork` / `join` / `join_any` / `join_none`": ("9.3.2", [("fork", m("assign y = a;\ninitial fork #1; join"))]),
    "`timeunit` / `timeprecision`": ("3.14.2", [("timeunit", "module p(input logic [7:0] a, output logic [7:0] y);\ntimeunit 1ns;\ntimeprecision 1ps;\nassign y = a;\nendmodule\n")]),
    "`#delay`": ("9.4.1", [("delay", m("assign #1 y = a;"))]),
}
