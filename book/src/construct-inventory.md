# What ANVIL Emits, Construct by Construct

Ordinary DUT generation uses unsigned arithmetic by default. Set
`signed_arithmetic_prob` to exercise signed expressions in the Sequential,
Shuffled and Interleaved construction strategies. The knob applies at
scalar gate decisions. A value of `0.65` can place ordinary and signed
expressions in the same cone.

## Signed scalar forms

| Retained gate | Emitted expression |
| --- | --- |
| `signed_resize` | `$unsigned(N'($signed(a)))` extends or narrows to the chosen width. |
| `signed_lt` | `$signed(a) < $signed(b)` compares equal-width operands and returns one bit. |
| `ashl` | `$unsigned($signed(a) <<< amount)` shifts left and fills with zero. |
| `ashr` | `$unsigned($signed(a) >>> amount)` shifts right and fills from the sign bit. |
| `signed_add` | `$unsigned($signed(a) + $signed(b))` retains the result-width bits. |
| `signed_sub` | `$unsigned($signed(a) - $signed(b))` retains the result-width bits. |
| `signed_mul` | `$unsigned($signed(a) * $signed(b))` retains the result-width bits. |
| `signed_neg` | Inline emission applies unary `-` to a signed operand wire and returns the fixed-width bits. |

The shift amount is unsigned. A direct signed literal can appear as
`4'shf`, which represents `-1` at four bits. A five-bit signed cast
extends that value to `5'h1f`. An unsigned consumer reads the result's
ordinary bit pattern. Generated resize widens by one bit. Authored
resize accepts both extension and narrowing.

```systemverilog
wire signed [3:0] signed_input = $signed(a);
assign negated = $unsigned(-signed_input);
assign widened = $unsigned(5'($signed(a)));
assign shifted = $unsigned($signed(a) >>> amount);
```

[Signed operand widths and casts](architecture.md#signed-scalar-expressions-in-the-ir)

## Measure the emitted syntax

On 2026-12-05, the tokenizer counted these spellings in an ordinary DUT
at seed 42 and in the six modules from each signed matrix run.

| Syntax | Default DUT | Signed gate at seed 0 | Signed gate at seed 42 |
| --- | ---: | ---: | ---: |
| `signed` keyword | 0 | 60 | 43 |
| `unsigned` keyword | 0 | 0 | 0 |
| `$signed` | 0 | 590 | 520 |
| `$unsigned` | 0 | 473 | 413 |
| Sized casts | 0 | 59 | 55 |
| Signed based literals | 0 | 172 | 160 |
| `<<<` | 0 | 60 | 42 |
| `>>>` | 0 | 69 | 62 |
| Unary `-` | 0 | 60 | 43 |

The two signed runs retain 505 and 441 signed IR gates respectively.
An operator can emit several counted tokens. Use `num_signed_gates`
and `gates_by_kind` for counts of retained operations. The tool matrix
requires all eight operations in each strategy and records downstream
acceptance per module.

<!-- book-test: skip — builds local binaries and runs external HDL tools -->
```bash
mkdir -p .cache/scratch
out=$(mktemp -d .cache/scratch/signed-inventory-XXXXXX)
export TMPDIR="$PWD/$out"
cargo run --release --bin anvil -- --seed 42 > "$out/default.sv"
cargo run --release --bin tool_matrix -- --signed-operators-gate \
  --base-seed 42 --yosys-mode both --iverilog-compile --out "$out/signed"
python3 scripts/construct_census.py scan-files "$out/default.sv"
python3 scripts/construct_census.py scan-files "$out"/signed/*/*.sv
```

[Signed scalar acceptance](synthesizability.md#signed-scalar-acceptance)

## Guarded arithmetic forms

`guarded_arithmetic_prob` enables four unsigned scalar forms at widths two
through eight. Guarded division and remainder use `/` and `%` with a sized
zero-only guard. For a `W`-bit divisor, the following shows the guard named
separately. ANVIL renders it inline.

```systemverilog
assign divisor = b | W'(b == '0);
assign quotient = a / divisor;
assign remainder = a % divisor;
```

`square` and `cube` select from packed tables. The emitter computes each
table during elaboration using `**` with exponent 2 or 3. It sizes the packed
table index with `$clog2` and selects the entry at runtime using the base.
Each width and exponent has one shared table per module.

```systemverilog
power_values[i * W +: W] = $unsigned(W'(i)) ** exponent;
assign squared = squares[index_width'(a) * index_width'(W) +: W];
```

The tokenizer counted these spellings on 2026-12-05 in the same default
seed-42 DUT and the six modules from each guarded matrix run.

| Syntax | Default DUT | Guarded gate at seed 0 | Guarded gate at seed 42 |
| --- | ---: | ---: | ---: |
| `/` | 0 | 47 | 50 |
| `%` | 0 | 41 | 32 |
| `**` | 0 | 31 | 29 |
| `$clog2` | 0 | 31 | 29 |
| `$unsigned` | 0 | 31 | 29 |
| Sized casts | 0 | 267 | 253 |

The two guarded runs retained 162 and 153 guarded gates. Shared table
functions account for the difference between `**` occurrences and the
number of retained `square` and `cube` gates.

<!-- book-test: skip — builds local binaries and runs external HDL tools -->
```bash
mkdir -p .cache/scratch
out=$(mktemp -d .cache/scratch/guarded-inventory-XXXXXX)
export TMPDIR="$PWD/$out"
cargo run --release --bin tool_matrix -- --guarded-arithmetic-gate \
  --base-seed 42 --yosys-mode both --iverilog-compile --out "$out/guarded"
python3 scripts/construct_census.py scan-files "$out"/guarded/*/*.sv
```

[Guarded arithmetic acceptance and proof size](synthesizability.md#guarded-arithmetic-acceptance)

## Extended logic operators

`--extended-logic-prob` gives ordinary DUT cones access to `&&`, `||`,
the unary reductions `~&`, `~|` and `^~`, binary `~^`, and case
comparisons `===` and `!==`. The census distinguishes negated reduction
and binary XNOR tokens by operand position. The binary XNOR row covers
`~^` and `^~`. The unary reduction row includes `~&` and `~|`.
Rendering a saved census uses the current XNOR label for the original
binary probe and preserves its recorded verdict.

[Selection, example and counters](knobs.md#extended-logic-operators)

## FSM state data types

`--fsm-state-enum` emits a module-local `typedef enum logic` and uses
that type for the state and next-state variables of each generated FSM.
The named enumerators carry the same sized values as the default state
constants. The option uses SystemVerilog 2012 syntax in all target modes.

[Enum state declarations](sequential.md#enum-state-declarations)

## Enum case results

`--enum-case-outputs` builds literal-valued case muxes. A retained dynamic
case with a concrete result width gets an `enum logic` declaration.
Each distinct value has one member, including zero for the default arm.
Both `case` and its `if`-chain projection assign those member names.

[Enum case results](knobs.md#enum-case-results)

## Two-state outputs

`--two-state-outputs` emits `output bit` for scalar output ports and
`output bit [W-1:0]` for parameterized packed output ports. Both ANSI
headers and body-separated declarations use the same type. Aggregate
ports keep their packed typedefs. The option uses SystemVerilog 2012
syntax in every target mode.

[Two-state output behavior and example](knobs.md#two-state-outputs)

## Native integer outputs

`--integer-output-type` selects a native-width type for matching
ordinary outputs. The emitter explicitly spells `unsigned` to preserve
the packed-vector port's arithmetic signedness. The emitted forms are
`output byte unsigned`, `output shortint unsigned`, `output int unsigned`,
`output longint unsigned`, and `output integer unsigned`. They use
SystemVerilog 2012 syntax in every target mode.

[Native integer widths and values](knobs.md#native-integer-outputs)

## Direct packed-array ports

`--direct-packed-array-ports` can emit a uniform-width aggregate
as `input logic [N-1:0][W-1:0]` or `output logic [N-1:0][W-1:0]`.
The outer index picks a group member and the inner index picks a bit
of that member. Both header styles use SystemVerilog 2012 syntax.

[Packed-array port example](knobs.md#direct-packed-array-ports)

## Packed output unions

`--packed-union-output-drives` declares a `union packed` on each
ordinary output drive. Its unsigned `bits` member receives the driving
expression, and its signed `view` member supplies the output. Both
members have the output's width. This is SystemVerilog 2012 syntax.

[Packed union example](knobs.md#packed-output-unions)

## Elaboration-time width queries

`--output-bits-width` derives a forwarding width with `$bits` of the
declared output. An enabled packed output union uses that value for both
members. Guarded power tables use `$clog2` of the constant table width
to size their index expressions. One query serves every retained
exponent at that table width.

`--package-power-widths` defines each concrete power table width as
`localparam int` in a module-specific package. The table entry count
uses the corresponding `package_name::WIDTH_n` constant.
[Package-qualified power widths](knobs.md#package-qualified-power-widths)

The [parameter and package gate](synthesizability.md#parameter-and-package-acceptance)
checks the three width parameter types, both unbased selector values, and
the integer constants behind the qualified references.

[Output width query example](knobs.md#elaboration-time-output-widths)

## Combinational bit queries

`--bit-query-prob` selects `$countones`, `$onehot`, and `$onehot0`.
The count expression uses a sized cast, for example
`3'($countones(a))` for a seven-bit operand. Each one-hot predicate
returns one bit. Inline assignments, functions and tasks use the
same expression forms.

[Bit query examples and value domains](knobs.md#combinational-bit-queries)

## Memory forms

The legacy templates use a full-word assignment and a registered read.
`--memory-form` selects three additional spellings when a memory is generated.
By default, the templates connect the memory directly to the leaf interface.
For example, the asynchronous form takes its address from the `raddr` port
and exposes the selected word through `rdata`.

| Form | Emitted spelling |
| --- | --- |
| `async-read` | `assign memrd_0 = mem_0[raddr];` selects the word continuously. |
| `byte-write` | `if (we && byte_en[0]) mem_0[waddr][7:0] <= wdata[7:0];` gates the least significant byte. Each subsequent lane has its own enable and slice. |
| `true-dual-port` | `if (we_a && !(we_b && addr_a == addr_b))` guards A's write. B uses `if (we_b)`. `memrd_0` and `memrd_0_1` capture the two registered reads. |

The syntax census counted three of each form in the nine generated
modules at seed 0, and the same counts at seed 42. Each case uses a 24-bit
word. A `mem_0` identifier belongs to its module even when several
module definitions share a file.

<!-- book-test: skip — builds local binaries and runs external HDL tools -->
```bash
mkdir -p .cache/scratch
out=$(mktemp -d .cache/scratch/memory-inventory-XXXXXX)
export TMPDIR="$PWD/$out"
cargo run --release --bin tool_matrix -- --memory-forms-gate \
  --base-seed 42 --yosys-mode both --iverilog-compile --out "$out/matrix"
python3 scripts/construct_census.py scan-files "$out"/matrix/*/*.sv
```

[Generated memory acceptance](synthesizability.md#generated-memory-acceptance)

### Combinational memory paths

Set `--stateful-cone-prob 1` alongside `--memory-prob 1` to put logic on
both sides of the memory. The write data is XORed with `write_mix`. The
data read from memory is XORed with `read_mix` before it reaches `rdata`.
The dual-port form has an independent pair of inputs for each port, named
`write_mix_a`, `read_mix_a`, `write_mix_b` and `read_mix_b`.

The asynchronous form also reads at `raddr ^ address_mix`. Each added
input matches the width of the signal it modifies. In a hierarchy, both
address inputs are exposed through the parent interface. Write enables, byte
masks, clock edges and dual-port collision priority keep their usual
behavior. With an eight-bit asynchronous memory, writing `8'h5a` with
`write_mix = 8'ha5` stores `8'hff`. Reading that location with
`read_mix = 8'h0f` yields `8'hf0`.

```bash
cargo run --release -- --seed 1 --min-width 8 --max-width 8 \
  --memory-prob 1 --memory-form async-read --stateful-cone-prob 1
```

`--introspect` reports three XOR gates in this example. The coverage
readout includes the attempt and successful selection of
`stateful_cone_prob`.

The combined check compares native composition with the original memory
or FSM wired through equivalent XOR expressions. It matched 4,320
simulation sample points across 27 generated designs and passed
Verilator lint and Yosys synthesis with and without ABC. The sample
includes both legacy memory forms, the three newer memory forms, Moore
and Mealy FSMs, alternate clock and reset settings, FSM enums and gate
primitives. [Combinational FSM paths](sequential.md#combinational-fsm-paths)

## Generate regions for DUT outputs

`--output-generate-form if` emits a named `generate if` with an `else` arm.
`--output-generate-form case` emits a named case item and a default arm.
The current census found five regions of the selected type in a pair of
flat modules and a three-module hierarchy at seed 42. The direct controls
recorded zero `gen.if_in_region` and zero `gen.case_in_region`.

`--unbased-output-select` makes the one-bit selector use an unbased `'0`
or `'1`. The source census includes these tokens and the zero assignments
already present in unselected arms. Introspection counts the selector
initializers alone.

[Output generate contract and example](ir.md#elaboration-of-output-assignments)

`--inline-genvar` declares the iterator in each selected loop header.
The syntax census records these headers under `gen.for_inline_genvar`,
including both headers in a nested loop.

[Inline genvar example](structured-emission.md#inline-genvar-declarations)

`--bare-generate` moves selected loops, `if` and `case` constructs into
implicit regions. The census records each form under `gen.*_bare_no_region`.
Its nested-loop and named-block counts follow the same scopes for both
spellings.

`--positional-param-overrides` emits `#(value)` for the existing width
overrides. The census records those instances under `inst.param_positional`
and the default named spelling under `inst.param_named`.

`--non-ansi-ports` puts names in the header and declarations in the
body. The census records `hdr.non_ansi_ports` and counts aggregate port
types in either declaration style.

`--instance-connection-style implicit` emits `.port` when the parent
signal matches that port's name. The census counts those associations
under `inst.conn_implicit_name` and tracks open `.port()` separately.
`--instance-connection-style wildcard` groups the same-name bindings
under one `.*`, counted as `inst.conn_wildcard`.
`--instance-connection-style positional` uses slots in child port
order. The `inst.conn_positional` count includes empty slots.
`--instance-arrays` can group compatible children into one declaration,
counted as `inst.array`. This counts declarations, while introspection
also counts their elements.

`--group-design-modules` writes one file per hierarchical DUT. The
census counts each file containing several module definitions as
`hier.multi_module_file`.

`--gate-primitives` renders eligible bitwise gates using scalar
primitive declarations, with generate loops for wide wires. The census
counts files that contain those declarations under `hier.gate_primitive`.

## Preprocessor macros

`--output-assignment-macros` emits conditional directives, macro
definitions and undefinitions around driven modules. The census records
the physical backtick tokens. The module metric counts the output
assignment invocations, while the preprocessor expands their aliases
into `assign`. [Output assignment macros](knobs.md#output-assignment-macros)

`--output-assignment-include` moves the shared macro definitions to the
bundle's `anvil_dut_assign.svh` companion. The census counts the
physical include directives and the actual assignment invocations in
the emitted HDL. [Output assignment includes](knobs.md#output-assignment-includes)

## Compilation directives

`--module-compilation-directives` emits a time scale, a logical source
location, a closed cell region, and paired compiler state and net type
directives for each DUT definition. The census counts each raw directive.
The metric counts each wrapped definition once.
[Module compilation directives](knobs.md#module-compilation-directives)

## Width parameter declarations

The generated width parameter uses `parameter int` by default.
`--width-parameter-type logic` and `--width-parameter-type untyped`
select the declaration spelling while preserving the original default
and overrides. The census counts each form, and introspection reports
the actual declaration types.
[Width parameter types](knobs.md#width-parameter-types)

## Synthesis attributes

`--keep-gate-signal` attaches `(* keep *)` to an eligible module-scope
gate declaration. The census counts it under `attr.attribute_instance`.
The module metric counts the actual annotation.
[Synthesis keep attributes](knobs.md#synthesis-keep-attributes)

## Check the inventory against generated RTL

`inventory-files` reports which construct rows appear in the named
SystemVerilog sources. `check-inventory` compares that emitted column
with a fresh token scan. It fails when a detected construct has no row
or when the report and the sources disagree.

<!-- book-test: skip — generates a selected DUT and verifies its inventory -->
```bash
out=.cache/scratch/inventory-check
cargo run --release -- --seed 42 --out "$out/dut"
python3 scripts/construct_census.py inventory-files "$out"/dut/*.sv > "$out/emitted.json"
python3 scripts/construct_census.py check-inventory "$out/emitted.json" "$out"/dut/*.sv
```

In the maintained negative control, the scanner recognizes an ANSI
typed port after its row is removed and the check fails. The report
describes the named sources, so a change of profile or seed can change
the emitted column.

## Historical construct census

The November 2026 census sampled 20 seeds of each of 11 DUT profiles,
plus 80 artifacts from the microdesign and frontend lanes. Its 271
construct rows included 48 emitted by default, 44 behind a knob, three
reachable outside those profiles, nine specific to the companion
lanes and 167 absent from the sample. It predates the new ordinary
flop reset, edge and enable options, signed and guarded arithmetic,
and the three explicit memory forms.
Coverage for an individual spelling depends on the selected profiles
and seeds.

The full tables, including the tool verdicts and project rulings,
are rendered in `.cache/scratch/construct-census/construct-inventory.md`.
The rulings in `scripts/construct_rulings.py` record whether each
construct was delivered, accepted or declined in that census.
With the saved scan and probe results in that directory, run
`python3 scripts/construct_census.py chapter` to re-render the recorded
measurements.

The December 2026 publication audit identified three generated versions
of this chapter in the outgoing Git history. The authored chapter became
the source of the current inventory when the detailed report moved to
repository-local scratch.
