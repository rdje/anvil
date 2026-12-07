# Synthesizability as a Subset Constraint

Synthesizability is a stricter condition than semantic validity. An SV
program can be semantically legal and still rejected by synthesis —
e.g., `initial` blocks, delays, `$display`, dynamic arrays, non-static
loops, unsynthesizable memory patterns.

The critical design choice in `anvil`: **synthesizability is enforced
by grammar restriction, not by post-hoc filtering.**

This chapter describes the **current primary synthesizable RTL lane**.
Future artifact families may broaden the emitted source forms, but the
user has explicitly re-affirmed that they are still meant to be
valid-by-construction and synthesizable.

## How

The `GateOp` enum lists only synthesizable operators. There is no
`GateOp::InitialBlock` variant. There is no way to emit `#5` delays
because the emitter has no code path that produces delays. The emitter
emits:

- `module ... endmodule`
- `input`, `output` port declarations
- `wire`, `logic` internal signal declarations
- `assign` for combinational drives
- `always_ff @(posedge clk [or negedge rst_n])` blocks for flops
- `always_comb` for dynamic procedural case/casez mux blocks
  (`case_mux_prob`, `casez_mux_prob`) and dynamic bounded procedural
  `for`-fold blocks (`for_fold_prob`); no latch-y partial-assignment
  form.
- Continuous `assign` lowering for structured case/casez/for-fold
  gates whose controlling source is already constant. That keeps the
  emitted value identical while avoiding empty-sensitivity
  `always_comb` warnings in strict frontends such as Icarus Verilog.
- No `always @*`.
- No `initial`. No `final`. No `fork`/`join`. No `wait`. No `#delay`.
- No `$display`, `$monitor`, `$finish`, `$stop`, or similar.
- No `real`, `time`, `event`, `class`, `queue`, dynamic arrays.
- No tasks or functions with side effects. The opt-in structured-emission
  surfaces may re-render an already-valid combinational cone as a pure
  `function automatic` or a side-effect-free combinational `task automatic`
  (called from `always_comb`) — but these are behaviour-preserving emit-time
  projections, never stateful or side-effecting. See
  [Structured Emission](structured-emission.md).

Because these are absent from the IR and the emitter, they cannot
appear in output.

## The flop pattern

Flops have one template:

```systemverilog
always_ff @(posedge clk or negedge rst_n) begin
    if (!rst_n)
        flop_0 <= <reset_val>;
    else
        flop_0 <= <d_signal>;
end
```

The default template shares this block across flops in the domain.
The emitter groups by declared domain and reset kind. With the default
reset, a second domain uses `always_ff @(posedge clk_b or negedge rst_n_b)`.
Synchronous reset uses the clock alone in the event control. Active-high
asynchronous reset uses the rising edge of `rst` or `rst_b`.
[Rule 5 (Declared-domain synchronous discipline)](structural-rules.md)

Memory blocks use only their clock, as the next
section shows. Over 327 files from all 11 campaign profiles, measured on
2026-11-06, 241 blocks had the template above and 13 were memories.

## Memories (delivered, advanced motif)

Memories are a delivered Phase 6 motif behind the opt-in
`memory_prob` knob (default `0.0` → byte-identical output). They
follow inferrable patterns only. This is what `--seed 1` emits:

```bash
cargo run --release -- --seed 1 --memory-prob 1
```

```systemverilog
logic [13:0] mem_0 [0:7];
logic [13:0] memrd_0;

always_ff @(posedge clk) begin
    if (we) mem_0[waddr] <= wdata;
    memrd_0 <= mem_0[raddr];
end

assign rdata = memrd_0;
```

The generator templates these from a first-class `Memory` block with
ordered write bindings and read addresses. The registered read enters
the gate graph as an opaque `Node::MemRead` for slot zero. Yosys infers
the emitted template as
`$mem_v2` (single-port, or simple-dual-port with an independent
read port). The stored contents are not reset-defined, so each
memory stays state-by-instance under the factorization passes.
See [Knobs and Reproducibility](knobs.md) (`memory_prob`) and
[The Circuit IR](ir.md).

### What drives a memory in a hierarchy

A parent exposes its child's memory addresses, write enables and byte masks as
inputs. This reaches the top through every hierarchy level. Write data can come
from a sibling, helper instance, flop or the parent's logic. This is `all-live`
seed 9, instance `u_0`:

```systemverilog
.we(u_0__we),
.waddr(u_0__waddr),
.wdata(mux_2),        // the data still comes from the parent's logic
.raddr(u_0__raddr),
```

Both designs were measured, in `all-live` over 32 seeds and 256 vectors from a defined
start, counting memories that never returned a written value:

| What drives the ports | Memories doing nothing | Write data from other logic |
| --- | --- | --- |
| A parent's routes, for every port | 19 of 27 | yes |
| Inputs for write enable and addresses, a route for data | 3 of 26 | yes |
| Inputs for every port | 0 of 28 | no |

The middle row is the one used. The last row would save those 3, which all come from
one seed and showed no nonzero writes in that trace, at the cost of the cross-module
driving those routes exist to test. `motif-max`, whose ports already reached the top,
reads 0 of 15 in all three. Only `all-live` changes: `default` is byte-identical on
200 seeds, and the other nine profiles on 8 each.

That table is from before `all-live` began [refusing a constant
selector](non-triviality.md#what-held-all-live-still). Measured again on 2026-11-07, the row in
use reads 2 of 26, from seeds 21 and 22. Those two take 273 and 276 writes, none of them
non-zero, so they are the same case as before. `motif-max` reads 0 of 15.

A focused replay of seeds 21 and 22 with the revised profile at `6e275ba2`
used the same 256-vector Icarus harness. The table counts enabled writes at
`u_0.u_0` and separates unresolved data from known values.

| Seed | Nonzero | Known zero | Unknown |
| --- | --- | --- | --- |
| 21 | 209 | 64 | 0 |
| 22 | 0 | 276 | 0 |

For seed 21, the archived generator routed the memory's 8-bit write data
through an intermediate input fed by a top-level `casez` mux. The current
generator binds the same instance path to a 17-bit fold in the intermediate
module. That binding also appears when the current generator uses the archived
profile configuration. The hierarchy-aware analysis established zero known
bits on either current write-data route. Seed 22's zeros are an observation
from this stimulus, so the generator keeps both routes.

### Additional memory form contracts

The authored reference in `tests/fixtures/memory_forms_contract.sv` fixes
the behavior for the additional memory forms. Writes use the shared module clock.
Ordinary writes establish defined contents for the reference check.

| Form | Read behavior | Write behavior | Yosys inference in the reference |
| --- | --- | --- | --- |
| Asynchronous read | The output follows the independently selected address between edges. | An enabled write updates its word at the edge. | One asynchronous read and one clocked write. |
| Byte-masked write | The registered output samples the old word at its read address. | Each enabled byte changes independently. | One clocked read and one clocked write with two eight-bit enable groups in the 16-bit fixture. |
| True dual port | Both registered outputs sample the old words at their own addresses. | Both writes take effect at distinct addresses. B has priority when both write the same address. | Two clocked reads and two clocked writes. |

Each reference module infers one `$mem_v2` in Yosys 0.68+post before memory
mapping. Both synthesis plans pass. Icarus and Verilator agree on all 256
reference patterns, including 16 same-address collisions and 48 simultaneous
writes to distinct addresses. The generator selects these templates with
`--memory-form` and represents their read and write ports in order.

An authored `MemKind::AsyncRead` emits the clocked write and the independent
continuous read as separate statements. The result follows the selected word
between clock edges.

```systemverilog
always_ff @(posedge clk) begin
    if (we) mem_0[waddr] <= wdata;
end
assign memrd_0 = mem_0[raddr];
assign rdata = memrd_0;
```

The emitted form passed the same 256-pattern reference in Icarus and
Verilator. Yosys inferred one clocked write port and one asynchronous read
port. The IR validator follows the local read-address path and rejects a
combinational cycle. A registered read allows feedback through its clock edge.

### Generated memory acceptance

`--memory-forms-gate` generates a 24-bit example of each of the three memory
forms under Sequential, Shuffled and Interleaved construction. The gate
requires one retained block of the requested form in each generated module.

<!-- book-test: skip — requires installed Verilator, Yosys and Icarus -->
```bash
cargo run --release --bin tool_matrix -- --memory-forms-gate \
  --base-seed 42 --yosys-mode both --iverilog-compile \
  --out .cache/scratch/memory-forms-matrix
```

Seeds 0 and 42 each pass all nine cases in Verilator lint, both Yosys synthesis
plans and Icarus elaboration. The report shows the retained form in each
module's metrics and records missing or unexpected forms in `coverage_gaps`.

The gate also runs Yosys `memory -nomap` and checks one inferred `$mem_v2`
per module. The `memory_inference` report entry records total and clocked
ports. An asynchronous read has an unclocked read port and a clocked
write. Byte-write has one clocked read and one clocked write with three
distinct eight-bit enable groups for the 24-bit word. True dual port
has two registered reads and two clocked writes. Each clocked port uses
the module clock's rising edge, and registered reads sample the old word.

### Generated memory behavior

The reference test bench accepts the three generated modules directly.
Seeds 2, 3 and 5 give four-word, 16-bit instances for asynchronous read,
byte-write and true dual port. The bench establishes all words by writes
and then checks 256 patterns in Icarus and Verilator. Both passed, with
16 between-edge read changes, 16 same-address collisions and 48 simultaneous
writes to different addresses. Each mask appears 32 times with the write
enabled. Giving A collision priority in the generated RTL makes Icarus
reject pattern 4.

Use the current `target/release/anvil` from the local build.

<!-- book-test: skip — uses local Anvil, Icarus and Verilator binaries -->
```bash
mkdir -p .cache/scratch
out=$(mktemp -d .cache/scratch/generated-memory-XXXXXX)
export TMPDIR="$PWD/$out"
anvil=target/release/anvil
width=(--memory-prob 1 --min-width 16 --max-width 16)
"$anvil" --seed 2 --memory-form async-read "${width[@]}" > "$out/async.sv"
"$anvil" --seed 3 --memory-form byte-write "${width[@]}" > "$out/byte.sv"
"$anvil" --seed 5 --memory-form true-dual-port "${width[@]}" > "$out/dual.sv"
defines=(-DANVIL_MEMORY_FORMS_TEST -DANVIL_GENERATED_MEMORY_FORMS
  -DANVIL_MEMORY_ASYNC_DUT=mod_2_0000 -DANVIL_MEMORY_BYTE_DUT=mod_3_0000
  -DANVIL_MEMORY_DUAL_DUT=mod_5_0000)
sources=(tests/fixtures/memory_forms_contract.sv
  "$out/async.sv" "$out/byte.sv" "$out/dual.sv")
iverilog -g2012 "${defines[@]}" -s memory_forms_contract_tb \
  -o "$out/reference.vvp" "${sources[@]}"
vvp "$out/reference.vvp"
verilator --binary --timing -j 1 "${defines[@]}" \
  --top-module memory_forms_contract_tb --Mdir "$PWD/$out/obj" "${sources[@]}"
"$out/obj/Vmemory_forms_contract_tb"
```

## Latches

Latches are not synthesized by accident. The cone-recursion never
produces `always_comb` blocks with conditional assignments that leave
some signals unassigned: dynamic procedural case/casez blocks always
emit an explicit `default` assignment, static structured blocks lower
to continuous `assign`, and `assign` statements always fully define
their target. No latch can be inferred from `anvil` output.

## Sanity check

Despite all of this, the generator's "only-synthesizable-by-design"
promise is a claim, not a proof. The quality bar is not "some sample
passes sometimes"; the intended default is that generated modules are
clean in Verilator, Yosys, and any optional downstream column the
matrix enables. The project-level safety net is the evidence plan for
that claim:

> Periodically run representative `anvil` output through Verilator and
> Yosys, optionally through Icarus Verilog compile/elaboration, assert
> that lint, elaboration and synthesis complete cleanly, and investigate
> every failure.

Record the seed, configuration and tool versions when reproducing a
failure. A failure can come from the emitted RTL or from a downstream
tool's handling of legal RTL.

Before relying on a banked matrix result, compare the installed tool
versions with those recorded for the run.

<!-- book-test: skip — probes locally installed downstream tools -->
```bash
python3 scripts/downstream_tool_drift.py --plan case-qualifier-gate
```

On a host with Verilator 5.054 and Yosys 0.68+post, this names
`--case-qualifier-gate` for revalidation because the recorded run used
Verilator 5.046 and Yosys 0.64. The check also identifies plans with
missing version evidence. The command only probes tool versions. Run
the affected downstream sweeps locally to refresh the evidence.

## Signed scalar acceptance

`--signed-operators-gate` generates mixed-width combinational modules
with signed generation enabled in the Sequential, Shuffled and
Interleaved strategies. Each scenario runs at least two modules.
Within each strategy, the settled graphs must retain signed resize,
signed comparison, both arithmetic shifts, signed addition, subtraction,
multiplication and negation. A gap names the scenario and the missing
operation. The module metrics in the report show the actual gate counts.

<!-- book-test: skip — requires installed Verilator, Yosys and Icarus -->
```bash
cargo run --release --bin tool_matrix -- --signed-operators-gate \
  --base-seed 42 --yosys-mode both --iverilog-compile \
  --out .cache/scratch/signed-operators
```

The report records Verilator lint, both Yosys synthesis modes, and Icarus
elaboration for this command. At seed 42, all six modules passed all
four columns. Sequential, Shuffled and Interleaved retained 142, 129 and
165 signed gates, with all eight operations in each strategy. In two
modules, output repair selected direct inputs after its bounded samples
missed rare changes in the candidate cones. Compaction then removed five
unused signed gates. The second Interleaved module matched the earlier
artifact that passed 1,024 comparison samples in both simulators and
equivalence in both Yosys plans. The authored reference covers sign
extension and shift behavior across the sign boundary.
[Signed operand contract](./architecture.md#signed-scalar-expressions-in-the-ir)

## Guarded arithmetic acceptance

`--guarded-arithmetic-gate` generates at least two combinational modules per
strategy with guarded arithmetic enabled. The corpus uses widths from two
through eight bits and 24 outputs per module. Sequential, Shuffled and
Interleaved must each retain guarded division, remainder, square and cube.
A missing operation fails the gate and names the strategy in `coverage_gaps`.
Read `num_guarded_arithmetic_gates` and `gates_by_kind` in the module metrics
for the retained counts.

<!-- book-test: skip — requires installed Verilator, Yosys and Icarus -->
```bash
cargo run --release --bin tool_matrix -- --guarded-arithmetic-gate \
  --base-seed 42 --yosys-mode both --iverilog-compile \
  --out .cache/scratch/guarded-arithmetic-matrix
```

At seed 42, all six modules passed Verilator lint, both Yosys synthesis plans,
and Icarus elaboration. Sequential retained 47 guarded gates, Shuffled 44,
and Interleaved 62. Each strategy retained all four forms.

An independent integer reference checked each of those gates on 256 input
vectors, covering zero and positive even divisors and power wraparound.
Icarus and Verilator each agreed on all 39,168 checks. Removing one generated
divisor guard made the same Icarus test fail at a numerator of 39 and zero divisor.

### Bounded proof size

Yosys 0.68+post proved RTL-to-netlist agreement on the authored guarded
arithmetic fixture at four and eight bits in both synthesis plans. The
comparison kept the same input and output widths and the same zero divisor
guard. Its four other outputs used addition, subtraction, XOR and AND.
Each question used one combinational step with arbitrary inputs and an
eight-second solver limit. The clause counts describe those exact questions.

| Width | Yosys plan | Ordinary control SAT clauses | Guarded form SAT clauses |
| ---: | --- | ---: | ---: |
| 4 | Without ABC | 1,290 | 9,704 |
| 4 | With ABC | 1,215 | 9,673 |
| 8 | Without ABC | 2,802 | 243,178 |
| 8 | With ABC | 2,681 | 244,348 |

All eight questions proved. The guarded version used about eight times as
many clauses at four bits and 87 to 91 times as many at eight bits. The
four-bit inverted-output control produced a counterexample that replayed
on `divisor[3]`.

To repeat the measurement, start with
`tests/fixtures/guarded_arithmetic_contract.sv`. Use a scratch copy with
`WIDTH = 8` for the wider case. For the ordinary control, keep the ports
and divisor assignment and replace the division, remainder and table code
with the following assignments.

```systemverilog
assign quotient = dividend + divisor;
assign remainder = dividend - divisor;
assign squared = dividend ^ divisor;
assign cubed = dividend & divisor;
```

Run the equivalence checker for each source and read the clause count from
each plan's `yosys.log`.

<!-- book-test: skip — requires installed Yosys -->
```bash
python3 scripts/rtl_netlist_equiv.py \
  --design tests/fixtures/guarded_arithmetic_contract.sv \
  --work .cache/scratch/guarded-proof-4 --cycles 1 --limit 8
```

[Guarded unsigned arithmetic contract](ir.md#guarded-unsigned-arithmetic-contract)

## Extended logic acceptance

`--extended-logic-gate` generates at least two mixed-width clocked DUTs per
construction strategy. Each strategy must retain `logical_and`,
`logical_or`, `red_nand`, `red_nor`, `red_xnor`, `xnor`, `case_eq` and
`case_neq` across its modules. A missing kind appears in `coverage_gaps`
with the strategy's scenario name. `gates_by_kind` gives the individual
counts in the module metrics.

<!-- book-test: skip — requires installed Verilator, Yosys and Icarus -->
```bash
mkdir -p .cache/scratch
out=$(mktemp -d .cache/scratch/extended-logic-XXXXXX)
export TMPDIR="$PWD/$out"
export CARGO_HOME="$PWD/.cache/cargo-home" CARGO_BUILD_JOBS=1
cargo run --release --bin tool_matrix -- --extended-logic-gate \
  --base-seed 42 --yosys-mode both --iverilog-compile --out "$out/matrix"
```

At base seed 42, all six DUTs pass Verilator, Yosys with and without ABC,
and Icarus elaboration without warnings. Sequential, Shuffled and
Interleaved retain 230, 246 and 317 extended logic gates respectively.

Yosys `proc -noopt` produces `$logic_and`, `$logic_or`, `$reduce_xnor`,
`$xnor`, `$eqx` and `$nex`. The negated AND and OR reductions use
`$reduce_and` and `$reduce_or` followed by `$logic_not`. Across the six
modules, case equality and inequality produce 23 cells each. Changing
the comparisons to `==` and `!=` in the first Sequential DUT removes
its `$eqx` and `$nex` cells. The ordinary gate checks tool acceptance
and operator retention. Icarus simulation of the generated expressions
checks X, Z and whole-vector truth separately.

<!-- book-test: skip — runs Yosys on the first module from the gate above -->
```bash
yosys -p "read_verilog -sv $out/matrix/seq_extended_logic/mod_42_0000.sv; \
  hierarchy -check -top mod_42_0000; proc -noopt; stat"
```

[Extended logic contracts and four-state witness](ir.md#extended-logic-contracts)

## Data type declaration acceptance

`--data-types-gate` generates nine DUT cases. The gate covers FSM state
and case result enums, packed `bit` outputs, the five native integer
outputs, and direct packed-array ports with packed output unions in a
grouped design. The first artifact in each scenario must match its
expected declaration counts in both the metrics and the emitted source.

<!-- book-test: skip — requires installed Verilator, Yosys and Icarus -->
```bash
cargo run --release --bin tool_matrix -- --data-types-gate --base-seed 0 --out .cache/scratch/data-types-gate
```

The gate enables both Yosys synthesis plans and Icarus compilation.
Each artifact must be accepted without warnings in Verilator, both
Yosys plans and Icarus. The report records `data_types_gate: true`, and
its `coverage_gaps` lists any missing
or altered count and any incomplete tool column. The base seed zero
run has nine accepted artifacts per column and 28 declarations.

This gate checks compilation, elaboration and synthesis. The focused
Icarus checks exercise the X/Z domains of `bit` and native integer
outputs, direct array bit order, and independent packed union member
reads. The ordinary dual-simulator comparison uses binary stimulus
and defined outputs. [Differential simulation](#differential-simulation)

## System function acceptance

`--system-functions-gate` checks `$bits` and `$clog2` in one
elaboration-width DUT. It checks `$countones`, `$onehot` and `$onehot0`
in ordinary DUTs from the Sequential, Shuffled and Interleaved
constructors. The expected count of each function must agree with the
metrics and the actual source for the first artifact in each scenario.

<!-- book-test: skip — requires installed Verilator, Yosys and Icarus -->
```bash
cargo run --release --bin tool_matrix -- --system-functions-gate --base-seed 0 --out .cache/scratch/system-functions-gate
```

The report records `system_functions_gate: true`. At base seed zero,
the first DUT emits two `$bits` and two `$clog2` calls. The other
three emit 29, 70 and 84 bit queries respectively. All four DUTs must
pass Verilator, each Yosys plan and Icarus without warnings. A count
mismatch or an incomplete tool column appears in `coverage_gaps` and
gives a nonzero exit status.

The gate checks retention, compilation, elaboration and synthesis. The
[bit query contracts](ir.md#bit-query-contracts) describe the
four-state simulation check for the emitted operators.

## Preprocessor and attribute acceptance

`--preprocessor-gate` generates three ordinary DUT artifacts. The first
uses inline macro definitions. A second uses a companion header, and the
grouped design shares a header across its driven definitions. The gate
compares emitted assignment invocations, macro scopes, compiler directive
blocks, and kept signals with the expected counts and module metrics.

<!-- book-test: skip — requires installed Verilator, Yosys and Icarus -->
```bash
cargo run --release --bin tool_matrix -- --preprocessor-gate --base-seed 0 --out .cache/scratch/preprocessor-gate
```

At base seed zero, the artifacts retain 20 assignment macro invocations,
four include directives, five compilation directive blocks and five keep
attributes. Verilator, Yosys with and without ABC, and Icarus must each
accept all three artifacts without warnings. The report records
`preprocessor_gate: true` and any mismatches in `coverage_gaps`.

Each scenario manifest lists its companion header relative to the scenario
directory. A resumed run checks any existing header against the authored
source before reading its checkpoints. A missing header is regenerated
from that source.
[Output assignment includes](knobs.md#output-assignment-includes)

## Parameter and package acceptance

`--parameter-package-gate` generates four ordinary DUTs. Three use `int`,
untyped, and signed 32-bit `logic` width parameters with unbased
generate-if selectors. The fourth uses package-qualified power table
widths and an unbased generate-case selector. Its package shares the
module's time scale.

<!-- book-test: skip — requires installed Verilator, Yosys and Icarus -->
```bash
cargo run --release --bin tool_matrix -- --parameter-package-gate --base-seed 0 --out .cache/scratch/parameter-package-gate
```

At base seed zero, the gate requires three parameter declarations, four
unbased selectors, and two qualified width references in one package.
It checks each referenced integer width against the declaration. All four
DUTs must pass Verilator, both Yosys plans, and Icarus without warnings.
The report records `parameter_package_gate: true` and any mismatches in
`coverage_gaps`. A mismatch makes the command exit nonzero.

## Procedural if qualifier acceptance

`--if-qualifiers-gate` compares the CaseMux equality chains and the CasezMux
chains driven by decoded arm ordinals with their metrics. The six qualified
cases exercise `unique`, `priority`, and `unique0` on both shapes. A seventh
DUT has unqualified CasezMux chains and supplies the Icarus control.

<!-- book-test: skip — requires installed Verilator, Yosys and Icarus -->
```bash
cargo run --release --bin tool_matrix -- --if-qualifiers-gate --base-seed 0 --out .cache/scratch/if-qualifiers-gate
```

At base seed zero, the gate requires five qualified chains per keyword
and four unqualified CasezMux chains in the control. All seven DUTs must pass
Verilator and both Yosys plans without warnings. Icarus must compile the
control, and the report records six Icarus skips for raw qualified syntax.
The report records `if_qualifiers_gate: true` and any failures in
`coverage_gaps`. Optional differential simulation uses the plain control.
[Qualifier rules](structured-emission.md#qualifiers-on-procedural-if-chains)

## Verification of the expanded DUT forms

On 2026-12-06, the full pinned Rust 1.98.0 test suite passed 1,405 tests
across 25 targets, including the 81 runnable book examples. The mdBook
build and tests passed under mdBook 0.4.40. The 15 downstream family
gates accepted 93 DUTs through 366 tool operations without warnings or
coverage gaps. The six Icarus skips were the qualified procedural `if`
cases described above. The tools were Verilator 5.054, Yosys 0.68+post,
and Icarus Verilog 13.0.

## Bitwise gate primitives

Use `--gate-primitives` or set `"gate_primitives": true` to render
eligible bitwise AND, OR, XOR and NOT gates with
SystemVerilog primitives. The original gate wire is the first terminal.
A scalar gate uses its input signals directly. A wider gate uses a
generate loop with one scalar primitive for each bit. Each iteration
connects the corresponding bit of every input and of the output. A
constant input uses a one-bit cast of the shifted literal.

The loop follows the `inline_genvar` and `bare_generate` settings.
Gates selected for function or task emission keep those drivers.
Modules with symbolic widths retain their expression drivers.

A scalar inverter can appear as `not not_0__p (not_0, i_0);`.

```bash
cargo run --release -- --seed 5 --max-depth 4 --min-inputs 3 --max-inputs 3 \
  --min-outputs 4 --max-outputs 4 --min-width 4 --max-width 4 \
  --flop-prob 0 --gate-primitives
```

In this example, the OR gate combines `not_0` with the constant
`4'h4`. Its third terminal selects the corresponding bit of
`not_0`, and the one-bit cast selects the constant bit.

```systemverilog
generate
    genvar or_1__pi;
    for (or_1__pi = 0; or_1__pi < 4; or_1__pi = or_1__pi + 1) begin : or_1__pb
        or or_1__p (or_1[or_1__pi], 1'(4'h4 >> or_1__pi), not_0[or_1__pi]);
    end
endgenerate
```

At schema `1.51`, `--introspect` reports both the number of source
declarations and the number of scalar instances those declarations
elaborate to. This loop contributes one declaration and four lanes.

The recursive equivalence check uses `techmap; opt` on both designs
before comparing them. This puts a vector expression and scalar
primitive lanes into the same representation for the proof.

### Generated primitive acceptance and truth tables

The focused gate with base seed 0 requires three scalar declarations
that elaborate to three lanes, five vector declarations that elaborate
to 20 lanes, and zero declarations in the expression control.
The vector case covers AND, OR, XOR and NOT. The reference checks the
generated internal wires and DUT outputs over all 4,096 binary input
combinations. Icarus also checks an X/Z input.

<!-- book-test: skip — builds local binaries and runs external HDL tools -->
```bash
mkdir -p .cache/scratch
out=$(mktemp -d .cache/scratch/gate-primitives-XXXXXX)
export TMPDIR="$PWD/$out"
export CARGO_HOME="$PWD/.cache/cargo-home" CARGO_BUILD_JOBS=1
cargo run --release --bin tool_matrix -- --gate-primitives-gate \
  --base-seed 0 --yosys-mode both --iverilog-compile --out "$out/matrix"
for case in gate_primitive_vector gate_primitive_expression; do
  iverilog -g2012 -s gate_primitive_truth_tb -o "$out/$case.vvp" \
    tests/fixtures/gate_primitive_truth.sv "$out/matrix/$case"/*.sv
  vvp "$out/$case.vvp"
done
verilator --binary --timing -j 1 --top-module gate_primitive_truth_tb \
  --Mdir "$PWD/$out/obj" tests/fixtures/gate_primitive_truth.sv \
  "$out"/matrix/gate_primitive_vector/*.sv
"$out/obj/Vgate_primitive_truth_tb"
```

## Cross-simulator semantic agreement

The `tool_matrix` parse/synth columns prove every emitted artifact
is *accepted* by Verilator and Yosys. `--iverilog-compile` adds a
third optional acceptance column: each emitted module/design is
compiled with `iverilog -g2012`, warnings included as failures. This
does not run a testbench.

<!-- book-test: skip — matrix column requires Icarus Verilog on PATH -->
```bash
# Add Icarus compile/elaboration acceptance to a matrix run
cargo run --bin tool_matrix -- --out ./tool-matrix --iverilog-compile

# Exercise Verilator, both Yosys modes, and Icarus together
cargo run --bin tool_matrix -- --out ./tool-matrix --yosys-mode both --iverilog-compile
```

`--sv2v` adds a fourth optional acceptance column: each emitted
module/design is transpiled to Verilog-2005 with `sv2v` — an
*independent* SystemVerilog front-end, so it trips bugs the other
three cannot. A clean transpile accepts; a non-zero exit or a warning
is a finding. Like `--iverilog-compile` it is an acceptance gate, not
a behavioural testbench (the transpiled output is discarded). `sv2v`
is the first new entry in ANVIL's closed
[downstream-adapter registry](./agent-mcp.md), so it is also selectable
over the MCP/CLI `tools` arg. The matrix omits the column when `sv2v`
is missing.

<!-- book-test: skip — matrix column requires sv2v on PATH -->
```bash
# Add the sv2v transpile-acceptance column to a matrix run
cargo run --bin tool_matrix -- --out ./tool-matrix --sv2v
```

`--slang` adds a fifth optional acceptance column: each emitted
module/design is elaborated with `slang` — a strict, fast, *independent*
SystemVerilog front-end (parser + name resolution + type check +
elaboration), so it trips bugs the others cannot. A clean elaboration
accepts; a non-zero exit or a warning is a finding. `slang` is the
registry's second new adapter and the first **fact-bearing** one — it
also dumps a `--ast-json` view of the top's ports + child instances (the
`extract_facts` hook), surfaced in each report under `slang_facts`. Like
`--sv2v` it is an acceptance gate, selectable over the
MCP/CLI `tools` arg, and a **friendly no-op** when `slang` is absent (a
presence probe means a requested-but-missing `slang` records no column
and never fails the run).

<!-- book-test: skip — matrix column requires slang on PATH -->
```bash
# Add the slang elaboration-acceptance column to a matrix run
cargo run --bin tool_matrix -- --out ./tool-matrix --slang
```

Run the adapter checks with the upstream executables on `PATH`. The macOS
verification used slang 12.0.0 on Apple silicon and sv2v 0.0.13 through macOS
translation. Both executables lived in an ignored directory in the checkout.
[slang release](https://github.com/MikePopoloski/slang/releases/tag/v12.0)
and [sv2v release](https://github.com/zachjs/sv2v/releases/tag/v0.0.13).

<!-- book-test: skip — requires both optional HDL tools on PATH -->
```bash
slang --version
sv2v --version
cargo test --release --test slang_e2e --test sv2v_e2e -- --ignored --nocapture
anvil hunt --seed 42 --seeds 1 --profile deep-hierarchy --tools slang,sv2v --no-minimize
cargo run --release --bin tool_matrix -- --function-emit-gate --base-seed 42 \
  --yosys-mode both --slang --sv2v --out .cache/scratch/adapter-check
```

The real-tool tests check a default DUT at seed 42, including the port facts
slang reports. The same seed also passed both adapters as a hierarchical DUT.
A function-emission matrix with base seed 42 passed all 12 modules in both
adapters, Verilator and both Yosys modes. Each row recorded 3–8 slang ports.

The `--diff-sim` column raises the bar further to **semantic
equivalence** across two independent simulators — iverilog
(interpreted, 4-state, event-driven) and verilator (compiled,
2-state-default, cycle-driven). The two engines are deliberately
chosen for engine independence; agreement between them is strong
evidence that the emitted SV has a single intended meaning rather than
tool-specific behavior.

### Differential simulation

The IR testbench reads the clock and reset roles from the module. The
RTL testbench used by the matrix and `anvil hunt` treats one-bit `clk_n`
and `clk_n_*` inputs as falling-edge clocks. Other one-bit `clk` and
`clk_*` inputs use rising edges. The bench aligns their active transitions.
It treats `rst_n` and `rst_n_*` as active-low resets and `rst` and other
`rst_*` inputs as active-high resets. For example, with `rst` and `rst_n_b`
on the same DUT, the testbench asserts them as `1` and `0` for four clock
cycles, then releases both on the primary clock's inactive edge. After two
warmup cycles, the bench drives and samples on inactive edges. A falling-edge
clock therefore gets its vectors on rising edges and updates between them.

`--two-state-outputs` changes the value domain at each ordinary output
port. The binary stimulus comparison checks agreement on sampled,
defined behavior. Icarus separately exercises X and Z conversion
against the four-state output declaration. An output conversion can
also affect downstream logic reached through a child port. The
comparison uses initialized state and evaluates defined output values.

The focused checks compare 516 four-state stimulus vectors against
ordinary packed-logic outputs in Icarus. One scalar DUT lets X and Z
reach the declaration directly. The ordinary dual-simulator harness
also compares 64 binary samples for each of four shapes, including
a parameterized non-ANSI example and a grouped design, with zero masked
output tokens.

For native integer outputs, Icarus checks unsigned extension and X/Z
behavior on pass-through DUTs for all five keywords. Changing a
declaration's signedness or value domain causes the corresponding
check to fail. The binary comparison covers those five DUTs, a DUT
with signed arithmetic, and a grouped design with both native and
packed bit outputs. Verilator lint, Icarus compilation and both Yosys
synthesis paths accept all seven.

For direct packed arrays, Icarus compares the port and typedef spellings
over 512 four-state vectors plus 128 binary vectors. The check detects a
reversed outer range in the pass-through example. The RTL harness also
compares 64 binary samples for each spelling on four DUT shapes. Verilator,
both Yosys synthesis paths, and Icarus accept the direct declarations.

For packed output unions, Icarus independently reads both members
and checks their signed and unsigned extension over 4,612 four-state
vectors. The parameterized case also runs at a non-default width.
An unequal member width fails elaboration, and a changed writer
expression fails the bit mapping check. Both simulators agree on
768 binary output tokens across six DUT shapes.

For elaboration-time output widths, Icarus compares 4,356 four-state
vectors against the original forwarding assignments. The specialized
parameter case checks the actual forwarding width and catches a fixed
width substituted for `$bits`. The usual binary harness compares
768 output tokens across six shapes, including the guarded power
table case that uses `$clog2`.

The bit-query witness extracts the actual generated expressions and
compares all four-state input vectors for each operator at every
operand width from two through eight. The checks compare the result
to a count of bits exactly equal to one. Replacing `$onehot` with
`$onehot0` fails on a zero count.

<!-- book-test: skip — simulation column requires Icarus and Verilator and can take several minutes -->
```bash
# Add the diff-sim column to a tool_matrix run
cargo run --bin tool_matrix -- --diff-sim --out ./tool-matrix
```

A per-axis subset selector picks the first scenario per major axis
(combinational, sequential-flop, hierarchy, memory, fsm), capped at
K=5, deterministic. The matrix selects the subset once at startup,
persists the names to `<out>/.diff-sim-subset`, and runs the
column on each selected scenario AFTER Verilator and Yosys are
both clean on the module — there is no point asking simulators to
agree on output a parse/synth tool already rejected.

For each module in the subset the harness:

1. Emits a generic SystemVerilog testbench from the parsed port
   section of the already-emitted DUT. Every port is driven as a flat
   vector, so all it needs is a width. It reads `logic` and `bit` ports
   declared in the header or in the body in header order. It reads
   native integer outputs at their intrinsic widths, parameter widths
   at their default and packed structs by adding up their fields.
   For direct and typedef-backed packed arrays it multiplies the
   packed dimension widths.
   An unsupported declaration skips the module and is reported as the
   reason.
2. Drives a deterministic baked stimulus (canonical edge cases —
   all-zeros, all-ones, walking-1 — then seeded `ChaCha8`
   pseudo-random), 64 vectors by default. `$random` is intentionally
   *not* used: iverilog and verilator have different `$random` streams,
   which would inject false mismatches. Every bit of a port is driven at
   any width, and all-ones means all ones. A port wider than 128 bits used
   to read 0 above bit 127 for the whole run, and nothing said so: with
   `min_width: 150` and `max_width: 300`, 196 bits over 5 seeds never moved.
   A design with no data inputs gets the same number of clock cycles, since
   its flops move on the clock alone. Those used to be reported as not run,
   which was 2 of 200 designs at default knobs and 7 of 60 at `max_inputs: 1`.
3. Samples clocked DUTs on inactive edges after the warmup described above.
   For combinational DUTs, it waits `#1` after driving inputs before sampling.
   Both simulators start [memories](#why-both-simulators-start-memories-at-zero)
   and [resetless flops](#resetless-registers-in-differential-simulation) at zero.
4. Shells `iverilog -g2012 + vvp` and `verilator --binary` on
   the *same* testbench file, normalizes the fixed-width-hex
   traces, and byte-compares.

The per-module outcome is recorded under
`ModuleReport.diff_sim`:

```json
{
  "ran": true,
  "success": true,
  "n_samples": 64,
  "skip_reason": "",
  "mismatch_excerpt": null
}
```

On mismatch, `mismatch_excerpt` retains the first 10 lines from
each side side-by-side — a **retained counterexample** per the
Phase-7 doctrine; never a silent pass.

`anvil hunt --diff-sim` reports the same thing per seed, under `diff_sim` on each
verdict and in the summary, since a seed stays `ok` when the check could not run. If it
did not run on a seed, the terminal says so too:

```text
anvil hunt: --diff-sim did not run on 1 of 1 clean seeds, so they were not compared: iverilog and/or verilator absent from $PATH
```

A simulator that is missing and a simulator that fails are different things. A
crash, a hang or a refusal of legal RTL during the check is a finding in `anvil hunt`,
named the way any tool failure is: `failing_tool` is `iverilog-compile`, `vvp`,
`verilator` or `verilator-model`, and `detection` is `crash`, `timeout`, `interrupted`
or `reject`. In a `tool_matrix` report the same details sit under `diff_sim.fault`.

The `saw_design_with_cross_simulator_agreement` coverage fact
fires when at least one DUT in the subset achieves byte-equal
post-reset traces. The column is a **friendly no-op when either
simulator is absent** (`tools_present()` probe → `ran: false`
with a clear skip reason); the matrix still exits clean. To gate
on the fact, combine `--diff-sim` with `--fail-on-coverage-gap`.

The contract: `cargo run --bin tool_matrix -- --diff-sim` on a
machine with iverilog and verilator installed should record at
least one DUT with `diff_sim = { ran: true, success: true }`.
Any disagreement is either a generator bug (file with seed) or a
real downstream-tool bug — both are valuable signal per the
project's north star (surface downstream-tool bugs via
valid-by-construction + downstream-acceptance-quality output).

### Why both simulators start memories at zero

A memory has no reset, so what it holds before the first write is unknown. Icarus
represents that as `x`, and Verilator, being 2-state, reads a value. You might expect
that to stay harmless, since a comparison can skip any `x`. It does not stay `x`:

```systemverilog
always_ff @(posedge clk) begin
    memrd_0 <= mem_0[raddr];      // never written, so unknown in Icarus
end
always_comb begin
    case (memrd_0)
        1'b0:    y = a;
        default: y = b;
    endcase
end
```

Icarus matches no arm on an unknown selector, takes `default`, and prints `b`, a
defined value. Verilator reads 0 and prints `a`. The LRM allows both, so neither is
wrong, and the two traces differ on defined digits, which nothing can mask.

This is what happened on two `all-live` seeds, measured on 2026-11-06. Those seeds
generate different designs now, so this is a record and not something to reproduce:

| Seed | Rows differing, plain | Unknown digits Icarus printed | Rows equal with memories zeroed |
| --- | --- | --- | --- |
| 6 | 1 on a defined digit, 17 in all | 143 | 64 of 64 |
| 10 | 54 | 0 | 64 of 64 |

Seed 10 is the one to look at: Icarus printed no `x` at all, so a mismatch looked
real. So both simulators now start every memory from the same defined state, and the
check compares what the design does from there. Over the same 64 designs, 2 false
mismatches and 609 masked comparisons became 0 and 0, and a real difference, such as
the Verilator bug below, still reads as one. What it does not compare is how the two
treat unknowns, which they are allowed to do differently.

### Resetless registers in differential simulation

A resetless register can preserve its startup value through warmup. For
example, `flop_0 <= flop_0` retains `x` in Icarus while the Verilator model
starts at zero. A `case` on that register can return two different defined
values. The Icarus comparison copy adds `initial flop_0 = '0;` for the
resetless register. The original DUT has its usual unknown startup, and
the comparison measures both simulators' behavior from the selected start.
A falling-edge fixture with this `case` gives eight defined differences
when the Icarus copy starts unknown. With the shared start, all eight
samples agree.

A guarded update also retains startup state while the enable is false.
The comparison recognizes this form in a clock-only register block.

```systemverilog
always_ff @(negedge clk_n) begin
    if (en) flop_0 <= flop_0 ^ d;
end
```

The Icarus copy initializes `flop_0` before the block. The comparison
lets synchronous and asynchronous reset set the initial state for flops
in reset-defined blocks.

### How many vectors is enough?

Building dominates the cost of this check, so more vectors cost little until the
testbench itself gets large. This is 55 designs across every profile, of which
50 ran, measured on 2026-11-06:

| Vectors | Seconds | Compared | Mismatches |
| --- | --- | --- | --- |
| 8 | 159.9 | 3,160 | 2 |
| 64 | 171.2 | 25,280 | 2 |
| 512 | 369.9 | 202,240 | 2 |

More vectors found no new mismatch on these designs. The default is 64 anyway,
because it costs 7 % more than 8 and compares 8 times as much.

### A real mismatch, worked through

On 2026-11-06, `anvil hunt --diff-sim` reported this on two `dedup-identity` seeds,
with both simulators printing defined values on the same output:

```text
iverilog | verilator
... 00027f ... | ... 027f80 ...
```

The cone of that output contained two shifts in a row. On its own, the shape is
this, and it is legal code:

```systemverilog
module m(input logic [21:0] a, output logic [21:0] y);
    logic [21:0] s;
    assign s = a >> 3'h4;
    assign y = s >> 3'h4;
endmodule
```

Shifting right by 4 twice is a shift by 8, so for `a = 22'h13f800` the answer is
`0013f8`:

| Tool | `y` |
| --- | --- |
| Icarus 13.0 | `0013f8` |
| Yosys 0.68 `eval` | `0013f8` |
| Verilator 5.050 with `-fno-dfg-peephole` | `0013f8` |
| Verilator 5.050 | `13f800`, wrong |

Verilator folds the pair into one shift by the sum, and computes the sum in the
3 bits of the literal, so 4 + 4 wraps to 0. Over 174 pairs of amounts on 2, 3, 4
and 32-bit literals, in both directions, each built alone and checked against
arithmetic, all 98 whose sum fits were right, and all 76 whose sum does not fit
were wrong by exactly that wrap. ANVIL usually writes the narrowest literal that
holds an amount, 313 of the 317 shifts in these two designs, which is how it reached this.

**The amounts do not have to be literals.** Any two shifts in a row whose amounts have
the same width are folded, and the sum then wraps at run time. This is `deep-hierarchy`
seed 2, where `casez_mux_0` is `8'hff` or `8'h37` and `flop_21` is an 8-bit register:

```systemverilog
assign shl_2 = slice_1 << casez_mux_0;
assign shl_3 = shl_2 << flop_21;
```

The smallest form of it, which you can run yourself:

```systemverilog
module m(input logic [7:0] a, input logic [3:0] b, input logic [3:0] c, output logic [7:0] y);
    logic [7:0] s;
    assign s = a << b;
    assign y = s << c;
endmodule
```

For `a = 8'h01`, `b = 4'hf` and `c = 4'h1`, the two shifts move the bit out, so the answer
is `00`:

| Tool | `y` |
| --- | --- |
| Icarus 13.0 | `00` |
| Verilator 5.050 | `01`, wrong: 15 + 1 wraps to 0 in 4 bits |
| Verilator 5.054 | `00` |

Over 150 combinations of widths, in both directions, each built alone and checked against
arithmetic, all 30 with equal amount widths gave wrong outputs, and every output of those
equals `a op ((b + c) mod 2^width)`. All 120 with unequal widths were right, because the
fold does not happen. Verilator's source asks for the first shift to have one reader as
well, but a second reader did not stop it, at 184 of 512 wrong either way.

This is a [known Verilator bug](https://github.com/verilator/verilator/issues/7955). It
came in with 5.048, and upstream's fix, in 5.052, computes the sum one bit wider. Run from a
copy on 2026-11-07, 5.054 gets all 150 right. The same 55 designs across every profile read
53 clean on 5.050 and 55 clean on 5.054, comparing the same 24,896 values, so nothing here
needs filing. If you run 5.048 or 5.050, expect `--diff-sim` to report it.

Two more things worth knowing if you chase one of these yourself:

- **`--trace` hides it.** Turning tracing on changes what Verilator optimizes, so a
  waveform of the failing run shows every net agreeing. Check that a mismatch
  survives your debugging flags before you read them.
- **Surroundings hide it too.** The same pair of shifts read right when 1,696 such
  modules shared one file, and wrong in a module of its own.
- **Name it with its own flags.** `-fno-dfg-peephole` only says some peephole is involved.
  `-fno-dfg-peephole-replace-shiftl-shiftl` and `-fno-dfg-peephole-replace-shiftr-shiftr`
  turn off just this fold, and clear every differing row on both real designs, 39 and 4.
- **Widening an amount is not a test for it.** A wider literal does stop it, since the sum
  then fits, but `{16'b0, b}` does not, because Verilator drops a zero extension on an
  amount first. Reading that result as a different bug cost us a round of work.

## Does synthesis preserve behaviour?

Every check above asks whether a tool **accepts** a design. A synthesis tool
that accepts one and changes what it computes passes all of them.
`scripts/rtl_netlist_equiv.py` asks the other question. It builds both sides
from the same source, the RTL through `proc` and the netlist through the plan
the harness runs, and asks Yosys's own SAT solver whether any output can differ
within 4 clock cycles of reset.

The SAT premise asserts the compared interface's named reset inputs in
step one. For example, `rst` is held at `1` and `rst_n_b` at `0`. The
whole-design proof uses the top interface. Each local proof uses its own
module interface, so a reset port that exists only on a child enters the
child's proof.

<!-- book-test: skip — requires Yosys on PATH, and a full run takes over half an hour; measured in docs/toolbox/rtl-netlist-equiv.md -->
```bash
python3 scripts/rtl_netlist_equiv.py --seeds 2 --profiles default
```

```text
default/0 without-abc: proved 5.61s
default/0 with-abc: proved 5.46s
default/1 without-abc: proved 1.17s
default/1 with-abc: proved 1.44s
rtl-netlist-equiv: {'proved': 4} over 4 cases, within 4 cycles
```

The standalone census reports coverage by profile and synthesis plan.
Its counts separate whole-design and hierarchical proofs at the requested
bound, refinements from unknown state, sampled agreements, and
counterexamples. A refinement reached only at a smaller bound remains
unresolved at the requested bound. The summary also counts shallower
proofs and missing seed results.

Zero-counterexample sensitivity uses the completed whole-design proofs
at the requested bound within one profile and plan. The
[independent-seed model](non-triviality.md#interpreting-zero-findings)
estimates the per-seed counterexample rate that this cohort would detect
with 95% probability. Sampled simulation agreements have their own count
and trace coverage. With `--json`, progress goes to stderr and
`by_profile_and_plan` carries the counts in the JSON document on stdout.

It is also a `tool_matrix` column on any gate, off unless asked for:

<!-- book-test: skip — requires Yosys, Icarus, Verilator and python3 on PATH; measured in docs/toolbox/rtl-netlist-equiv.md -->
```bash
cargo run --release --bin tool_matrix -- --out ./tm --mux-if-gate --netlist-equiv
```

```text
tool_matrix: this host's tools carry a known bug: yosys opt_muxtree miscount, fixed in 0.69
tool_matrix: netlist-equiv within 4 cycles, 30 s of solver per question: proved=24 proved_hierarchical=0 refines_unknown=0 counterexample=0 (confirmed=0) timeout=0 (proved a smaller bound=0) simulated_agree=0 error=0, plants caught=3 of 3 (confirmed=3)
```

Each unit's report then carries the bound with its answer:

```json
"netlist_equiv": {
  "cycles": 4,
  "limit_s": 30,
  "rows": [
    {"plan": "without-abc", "verdict": "proved", "seconds": 0.1, "proved_cycles": 4},
    {"plan": "with-abc", "verdict": "proved", "seconds": 0.28, "proved_cycles": 4}
  ],
  "control": {"plan": "without-abc", "verdict": "counterexample", "replay": {"verdict": "confirmed", "reason": "..."}}
}
```

| In a `tool_matrix` run | What it does |
| --- | --- |
| Small designs | The controls run once, first. A wrong answer stops the run |
| Which units | Each one Verilator and Yosys both accepted, through both plans, whatever `--yosys-mode` says |
| `control` | The first unit of each scenario also plants a mismatch |
| `counterexample` or `error` | Fails the run, and the design stays beside the report |
| `timeout` | Neither the whole-design question nor the module fallback answered at the bound. `proved_cycles` says how far a smaller bound was proved |
| No plant caught in the whole run | Fails the run, since nothing shows that a proof here could have failed |
| No script, `python3` or `yosys` | Records no column, says why, and does not fail |
| `--netlist-equiv` not set | Nothing in the report changes |

If the script or one of its required tools becomes available later, rerun the
same command with `--resume`. The matrix fills the skipped equivalence column
for accepted modules and designs whose checkpoints have no result for it.
Compatible equivalence results are reused on subsequent resumes.

The recorded 12-module run took 46 s with the column and 1 s without it.
Each of its 24 solver questions took under 0.5 s. A second run shared the
machine with a census and took 83 s, so that run cannot isolate the cost
of the column. The column
runs `scripts/rtl_netlist_equiv.py`, so there is one implementation of these verdicts, and it
finds `yosys`, `iverilog` and `verilator` on `PATH`, not through `--yosys-bin`.
`--netlist-equiv-cycles` and `--netlist-equiv-limit` set the bound.

The checker reports one of these verdicts:

| Answer | What it means |
| --- | --- |
| `proved` | No output differs within 4 cycles of reset, with inputs free, from all-zero state |
| `proved_hierarchical` | Every matched module of the unflattened netlist proves at the requested bound, from all-zero state with each module's reset held at step one |
| `simulated_agree` | Proof timed out. Both simulations agreed on the RTL's defined bits over 64 sampled steps |
| `refines_unknown` | It differs from zero, and the netlist only picked a value where the RTL leaves one unknown, which is legal |
| `counterexample` | It still differs. The tool [replays it in simulators](#what-a-replay-says) and says `confirmed` or `lead` |
| `timeout` | No answer at the bound in the time allowed. [Smaller bounds are then asked](#what-a-timeout-says), and `proved_cycles` says how far a proof reached |
| `error` | Yosys failed, which is never a proof |

### December 3 census

This run generated seeds 0 through 4 for each profile at `e7c024cd`, then
checked both synthesis plans at four cycles and 30 seconds of solver time per
question. The tools were Yosys 0.68+post, Icarus 13.0, and Verilator 5.054. It
used the active bounded, module, and simulation checks. The unbounded ABC
proof is still under operator review.

The results below apply to the pinned profile definitions. Later profile
calibration broadened [motif, type and nested-loop coverage](non-triviality.md#dataflow-in-motif-max).

| Profile | Whole-design proof | Module proof | Sampled agreement | Confirmed difference | Timeout | Reported seconds |
| --- | --- | --- | --- | --- | --- | --- |
| `all-live` | 1 | 2 | 4 | 0 | 3 | 1,865 |
| `arithmetic-heavy` | 2 | 0 | 6 | 0 | 2 | 1,363 |
| `dedup-identity` | 0 | 0 | 8 | 2 | 0 | 3,029 |
| `deep-hierarchy` | 2 | 0 | 6 | 0 | 2 | 3,182 |
| `default` | 10 | 0 | 0 | 0 | 0 | 49 |
| `duplication` | 8 | 0 | 2 | 0 | 0 | 88 |
| `motif-max` | 10 | 0 | 0 | 0 | 0 | 31 |
| `qualifiers-max` | 10 | 0 | 0 | 0 | 0 | 108 |
| `structured-emission-max` | 10 | 0 | 0 | 0 | 0 | 137 |
| `types-max` | 8 | 0 | 2 | 0 | 0 | 205 |
| Total | 61 | 2 | 28 | 2 | 7 | 10,056 |

All ten planted mismatches were confirmed. The full run took about 3 hours
12 minutes. Reported seconds sum the case rows. The wall time also includes
generation, the controls, and replay or follow-up work timed separately. The
35 sampled simulations took about 36 minutes in total.

All four matched modules of `all-live` seed 1 proved on both plans under the
first-cycle reset assumption. Fourteen sampled agreements also retained a
two-cycle proof. Five of the seven timeouts retained a two-cycle proof.
`arithmetic-heavy` seed 0 and `deep-hierarchy` seed 4, both without ABC,
remained unanswered at either bound and exhausted the simulation budget.
The other five timeouts include two more exhausted simulation budgets and
three cases whose Icarus differences could not be confirmed in Verilator.
For `all-live` seed 3, all 3,582 Icarus candidates without ABC and all 3,482
with ABC involved an unknown in the confirmation check.

Both confirmed differences came from the [known Yosys issue](#a-real-yosys-bug-found-by-a-replay)
on `dedup-identity` seed 0. The RTL and both synthesis netlists match the
retained November files byte for byte. The ABC solver supplied different
inputs and exposed bit 4 instead of bit 5, still at step 4. The regenerated
`deep-hierarchy` seed 1 RTL differs from the retained historical source.

Preserve any previous census files you need before repeating the seed and
profile schedule.

<!-- book-test: skip — requires the repository census script, Yosys and local simulators -->
```bash
python3 scripts/rtl_netlist_equiv.py --seeds 5 --cycles 4 --limit 30 --json
```

### November reference census

This table is 5 seeds in each profile through both plans, measured on
2026-11-06 with Yosys 0.68. No case gave a counterexample or an error. The
`all-live`, `motif-max`, `qualifiers-max` and `structured-emission-max` rows were
measured again on 2026-11-07, after their designs changed:

| Profile | `proved` | `refines_unknown` | `timeout` |
| --- | --- | --- | --- |
| `all-live` | 0 | 0 | 10 |
| `arithmetic-heavy` | 2 | 0 | 8 |
| `dedup-identity` | 0 | 0 | 10 |
| `deep-hierarchy` | 0 | 0 | 10 |
| `default` | 10 | 0 | 0 |
| `duplication` | 10 | 0 | 0 |
| `motif-max` | 10 | 0 | 0 |
| `qualifiers-max` | 10 | 0 | 0 |
| `structured-emission-max` | 10 | 0 | 0 |
| `types-max` | 8 | 0 | 2 |

`all-live` used to read 8 `proved` and 2 `refines_unknown`. Its designs now hold
3.8 times as many moving nets, because they [no longer fold their
selectors](non-triviality.md#what-held-all-live-still), and the solver reaches no answer on any of
them in 30 s. Nothing went wrong in those runs, and nothing was proved by them either. A
mismatch planted in seed 1 is still caught.

A run can fail. Every profile caught a mismatch planted by inverting one top
output, and controls with known answers run first on the real tools.

**A worked example: why zero is only a question.** Both sides start at zero so
that an unreset memory holds the same contents in each. But to Yosys, as to the
LRM, that memory starts unknown, and it may pick any value for an unknown. In
`all-live` seed 2 as generated at commit `7511e87f`, memory `u_1.u_0` only ever stores `13'h06fd`, and bit 0 of its
read feeds the next memory's write enable, `we = ge_4 + read[0]`, a 1-bit add with
`ge_4` at 1:

| Run | First memory reads | `we` | Next memory | Top output `u_1__u_0__rdata` |
| --- | --- | --- | --- | --- |
| RTL from all-zero | `0` | `1` | written | `1111111011111` |
| Netlist | constant `13'h06fd` | `0` | never written | `xxxxxxxxxxxxx` |
| RTL from real unknowns | `x` | `x` | never written | `xxxxxxxxxxxxx` |

The first two rows differ, so the first question reports a difference. The tool
then asks again from unknown state, where a bit the RTL leaves unknown is free and
a bit it defines must match. That proves, and a mismatch planted in this same
design is still caught, so the answer is `refines_unknown`. A replay in Icarus
agrees: over 4 cycles the RTL defines 348 of 400 output bits, the netlist matches
all 348, and the other 52 are unknown in both.

Yosys did nothing wrong here. The design was the thing worth a second look: a memory's
unknown read reached a write enable, so that output stayed unknown. That led to the
change described under [What drives a memory in a
hierarchy](#what-drives-a-memory-in-a-hierarchy), so a read can no longer reach a write
enable and this seed no longer generates this design. It went on reading
`refines_unknown` on both plans until `all-live` began refusing a constant selector, which
changed the design again, and it now reads `timeout`.

What this does not tell you:

- **The bound is part of the answer.** `proved` is within 4 cycles of reset, not for all time.
- **40 of the 100 cases got no answer** in this historical run, including every `all-live`, `dedup-identity` and `deep-hierarchy` case.
- **Both sides share Yosys's front end**, so a bug in how it reads the source hits both and stays invisible.
- **`sv2023-upopts` is skipped**, because Yosys cannot parse `union soft`.
- **Simulation covers sampled inputs.** [The simulation fallback](#sampling-after-a-proof-timeout) can find differences after a timeout, and its result is specific to the stimulus it ran.
- **18 start states are a sample**, so a bit that moves on a rarer start could still read `confirmed`.
- **The column needs a checkout and `python3`**, since it runs the script, so an installed `tool_matrix` with neither records no column.

### What a timeout says

A `timeout` used to hide two things. The limit counted the build as well as the solver, and on the
profiles that time out, building both sides and encoding them takes longer than solving.
`arithmetic-heavy` seed 0 needs 22.9 million variables and about two minutes before its solver
starts. Of 8 designs that read `timeout`, 5 were stopped before their solver had run, or just as it
started. Now `--limit` is the solver's alone, and a build gets 900 s of its own.

A timeout also said nothing about a smaller bound. Now the same question is asked again at half
the bound, and half again, on the miter already built, and the row says how deep a proof reached:

```text
deep-hierarchy/1 without-abc: timeout (proved to 2) 104.69s
```

That design has no answer within 4 cycles in 30 s, and is proved within 2. In JSON it is
`"proved_cycles": 2`, and `tool_matrix` counts it inside `timeout`, as
`timeout=1 (proved a smaller bound=1)`. A difference found at a smaller bound is a counterexample
like any other. A planted mismatch differs from its first step, so one proved at any bound stops
the run.

A mismatch control can invert one continuously assigned member of a packed output.
For `output result_t o`, for example, the checker changes `assign o.data = a;`
to `assign o.data = ~(a);` and keeps the remaining field drives. The replay names
the position in the packed port. A four-bit `data` above a one-bit `flag`
produced a confirmed difference at `o[4]`. In a source census of five seeds per
hunt profile, `all-live` seed 4 was the only one of 55 designs without a plant.
With member drives supported, all 55 had a plant and the previous 54 plants
were byte-identical.

In the November 7 timeout census, the same 2 seeds in 10 profiles went from 24 `proved`
and 16 `timeout` to 24 `proved`, 14 `timeout` and 2 `counterexample`, with no error. The
two counterexamples are the [Yosys bug below](#a-real-yosys-bug-found-by-a-replay), on
`dedup-identity` seed 0 through both plans, both `confirmed`. The census had only timed out on
that design before. 6 of the 14 timeouts proved 2 cycles, on `all-live` seeds 0 and 1 and
`deep-hierarchy` seed 1, and none was stopped before its solver ran. All 10 planted mismatches got an
answer and were confirmed, where 4 of 14 had timed out before.

The other 8 timeouts had no answer at any bound in that census. They were `arithmetic-heavy`
and `types-max` seed 0, `deep-hierarchy` seed 0 and `dedup-identity` seed 1.

#### When separate module proofs answer

After the whole-design solver times out, the checker synthesizes without flattening and
compares the two sets of module ports and named child instances. For each matching module,
it gives the RTL and the netlist the same free values for the child's outputs and compares
what each side sends to the child's inputs, alongside the module's own outputs. This lets
the checker use the module results together for the unflattened netlist.

Each local question starts both sides at zero and holds the module's inputs named
`rst_n*` low at step one. For example, if all three modules prove within four cycles,
the row can read `"verdict": "proved_hierarchical", "proved_cycles": 4,
"hierarchical": {"checked": 3, "proved": 3}`. A missing child or an unanswered module
leaves a `timeout`. `hierarchical` records the counts and the first reason the checker
could not finish the proof.

A local difference is asked again from unknown initial state. If the second question
proves and catches an output inversion in that module, `hierarchical.refined_unknown`
names the module and the whole-design row can still be a `timeout`. Otherwise, the
counterexample names its module in `hierarchical.first_difference` and carries a replay
or a lead. The replay simulates the original SystemVerilog body with stubs for matched
child ports, alongside the cut netlist, in Icarus and Verilator. A source rewrite that
the checker cannot make safely leaves a lead and states why.

#### Reading a module counterexample report

This abbreviated `tool_matrix` row shows how a smaller whole-design proof can
appear alongside a local finding at the requested bound:

```json
{
  "plan": "without-abc",
  "verdict": "counterexample",
  "proved_cycles": 2,
  "hierarchical": {
    "checked": 3,
    "proved": 1,
    "first_difference": "\\child"
  },
  "replay": {
    "verdict": "confirmed",
    "reason": "y[0] at step 4: the RTL reads 0 and the netlist 1"
  }
}
```

The whole-design question proved two cycles. The separate module question found
a difference at step four, and the simulators confirmed it. `checked` counts
modules that reached a local question. `proved` counts the local questions that
proved the full requested bound. The checker can stop once it confirms a
difference, so `checked` can be smaller than the design's module count.

`tool_matrix` keeps the unit's working files in its `*.netlist-equiv` directory
when a row reports `counterexample`. A module replay is under `hierarchical/`
in the affected plan's directory. It contains the isolated RTL, netlist and
testbench when those files could be prepared. If the replay says `lead`, the
row's reason describes the missing confirmation.

A confirmed module replay can also identify the first observed synthesis pass for
the witness. `replay.localization.module` names the module. The checker replays
checkpoints in the unflattened plan with the same child ports exposed as the local
proof. A checkpoint with a changed module or child interface is listed in `skipped`.
In a nested version of the reproducer, both plans confirmed `t.o[1]` at step two
and named `opt_muxtree` at checkpoint `3.6.4`, with eight checkpoints checked
and none skipped. This was the module route after a controlled whole-design timeout.

On the historical `deep-hierarchy` seed 1 source, the module questions both found
a difference at step 4 in `mod_1_0002`. Without ABC, Icarus and all 18 Verilator
starts read `0` in the original `o_1[2]` and `1` in its netlist. With ABC, they
read `1` in `o_1[5]` and `0` in its netlist. The whole-design replay below used
random stimulus and observed the bug later, at a parent output.

#### Sampling after a proof timeout

If the whole-design and local questions leave a `timeout`, the checker rebuilds
the flattened netlist for that synthesis plan and drives it alongside the original
RTL. Both Icarus runs receive 64 steps of fixed-seed inputs. Every data bit can vary,
including bits above 127. The checker drives `rst_n` and `rst_n_*` low and
`rst` and other `rst_*` inputs high in step one, then releases them for the
remaining steps. It uses the same clock sequence as [model replay](#what-a-replay-says).

Here is an abbreviated row for a pipelined 32-bit multiplier whose Icarus traces
agreed on all 2,048 output bits:

```json
{
  "verdict": "simulated_agree",
  "proved_cycles": 2,
  "simulation": {
    "seed": 0,
    "steps": 64,
    "defined_bits": 2048,
    "reason": "they agree on all 2048 defined bits"
  }
}
```

`proved_cycles` still describes the smaller SAT proof. `simulation` describes the
inputs sampled and the bits observed. Icarus agreement only covers the defined RTL
bits at those steps. The summary counts `simulated_agree` separately from the proof
verdicts. A sampled difference becomes a `counterexample` once it meets the
[same confirmation rule](#what-a-replay-says) as a solver replay.

The 180-second budget per synthesis plan covers the netlist build and simulations,
including any Verilator confirmation. An incomplete trace, an entirely unknown RTL
trace, or an unconfirmed difference leaves `timeout` with a reason under `simulation`.

### What a replay says

A model from a solver is one tool's claim, so counterexamples are replayed
with no hand on it. The model's inputs drive the RTL and its netlist in Icarus, from
real unknowns, and the two are compared bit by bit. Replay reads the primary
clock events on one-bit inputs and uses the generated names as defaults.
With `clk` and `clk_n` on the same DUT, replay starts the clocks at `0` and
`1`. Each step drives the model's inputs, samples the outputs, then changes
the clocks to `1` and `0` together. This gives both domains one state update
per step, even when a value crosses between them. The clocks return to their
starting levels before the next step. Reset ports follow the stimulus.

This is a mismatch planted in `default` seed 0, as a census prints it:

```text
default/0 planted mismatch: confirmed: o_0[29] at step 1: the RTL reads 0 and the netlist 1, in Icarus and from all 18 start states in two-state Verilator
```

A replay gives one of two answers:

| Answer | What it takes |
| --- | --- |
| `confirmed` | Icarus reads a difference on a bit the RTL defines. In Verilator, which holds no unknowns, the RTL reads that same value from all 18 start states, and the netlist reads the other value from all 18. A netlist `x` has no value to hold, so it counts only if nothing the RTL shows has moved with the start state up to that step |
| `lead` | Anything else, and it says why: the RTL leaves the bit unknown, an unknown decided it, the second simulator could not run, or the two agree |

Small designs with known answers hold this on the real tools before any census runs:

| Small design | Replay says | First step |
| --- | --- | --- |
| `o = a` against `o = ~a` | `confirmed` | 1 |
| The netlist is `8'hxx` where the RTL reads `a` | `confirmed` | 1 |
| Registers with no reset, one loading `a` and the other `~a` | `confirmed` | 2 |
| Two different async reset values | `confirmed` | 1 |
| The shape [below](#a-real-yosys-bug-found-by-a-replay) that Yosys 0.68 miscompiles | `confirmed` | 1 |
| The netlist picks `8'h5a` for a memory word nobody wrote | `lead` | none |
| A `case` on a memory bit nobody wrote | `lead` | none |

The eighth small design is the same text on both sides. It proves, so there is
nothing to replay.

On generated designs, measured 2026-11-07 over 2 seeds in each of 10 profiles: 14
planted mismatches ran, 4 timed out, and all 10 that got an answer read `confirmed`,
one in every profile.

### A real Yosys bug, found by a replay

When the checker confirms a synthesis difference, the JSON row includes `replay.localization`.
It replays the same stimulus and output bit at Yosys pass checkpoints after `proc`. A difference
at a checkpoint needs both simulators to agree under the original confirmation rule. For the
reproducer below, both plans report `observed_difference` after `opt_muxtree`, at checkpoint
`3.8.4` on this Yosys build. `checked: 10` counts the nine matching boundaries and the confirming
boundary. `skipped` names any earlier boundaries that could not be replayed, so the first observed
difference can follow a gap. The checker allows 180 seconds for this search and retains the original
counterexample even when the search cannot name a pass. `unavailable` includes the reason an
incomplete search stopped. `not_reproduced` means the search completed without
confirming the witness at a checkpoint. Saved `tool_matrix` reports
carry the same fields. On `--resume`, a confirmed row saved before localization is
rechecked when the requested runner and saved acceptance results qualify the unit.

The original whole-design solver timed out on `deep-hierarchy` and `dedup-identity`.
To exercise the simulator replay I drove it with 64 steps of random stimulus,
which proves nothing and costs little. Over 13 designs from `all-live`,
`deep-hierarchy`, `dedup-identity` and `arithmetic-heavy`, on both plans, two read
`confirmed` with nothing planted:

```text
deep-hierarchy/1: u_0__u_1__u_1__o_1[7] at step 38: the RTL reads 0 and the netlist 1, in Icarus and from all 18 start states in two-state Verilator
dedup-identity/0: u_0__u_1__u_0__o_0[5] at step 5: the RTL reads 1 and the netlist 0, in Icarus and from all 18 start states in two-state Verilator
```

The fault is in Yosys, and not in ANVIL's RTL or either simulator. Bisecting the
synthesis script pass by pass puts the first difference at `opt_muxtree`, inside the
first `opt`, on both designs. It reduces to this:

```systemverilog
module t(input logic clk, input logic rst_n, input logic [6:0] a, output logic [6:0] o);
    wire [2:0] k = {1'b0, a[1], 1'b0};
    always_comb begin
        casez (k)
            3'b00?: o = 7'h5f;
            3'b01?: o = a;
            3'b10?: o = 7'h57;
            3'b11?: o = 7'h6f;
            default: o = 7'h0;
        endcase
    end
endmodule
```

| `a` | RTL | Netlist from Yosys 0.68, either plan |
| --- | --- | --- |
| `1111111` | `1111111` | `1111101` |
| `0000010` | `0000010` | `0000000` |
| `0000000` | `1011111` | `1011111` |
| `1010101` | `1011111` | `1011111` |

The arm `3'b01?` is taken only when `a[1]` is 1, so inside that arm Yosys may rewrite
`a[1]` as the constant 1. It writes 0. The mask makes two of the four select lines
constant 0, and `replace_known` in `passes/opt/opt_muxtree.cc` numbers the select lines
in a table that keeps one entry per value. Every constant reads as the same value, so
the two constants share an entry, and each select after them is numbered one too low.
`a[1]` drives line 2 and is numbered 1, so the pass decides the bit belongs to another
arm, where it would be 0.

Upstream fixed this on 2026-08-11 in `b19d906075`, "Fix replace_known misindexing on
constant S bits", and released it in Yosys 0.69. This host runs 0.68+post, built just
before that, so there is nothing to file.

Is that the whole cause? Writing upstream's constant into each miscounted data bit by
hand, just before the pass, and running the same synthesis gives this, on the
`without-abc` plan:

| Design | Data bits miscounted | Bits apart, nothing changed | Bits apart, those bits corrected | Defined bits compared |
| --- | --- | --- | --- | --- |
| `deep-hierarchy` seed 1 | 3 | 10 | 0 | 22,016 |
| `dedup-identity` seed 0 | 2 | 367 | 0 | 44,736 |

Reading each design just before the pass finds the shape in 3 of 100 designs, 10 seeds
in each of 10 profiles, and 0 of 10 at default knobs. The third is `all-live` seed 7,
which shows no difference in 64 steps of random stimulus, so the shape does not always
reach an output.

These observations apply to the Yosys build tested. Verification with a
newer build remains pending. The acceptance columns report
whether Yosys synthesizes the design. The equivalence column checks the
resulting netlist against the RTL within its configured bound.

### When a defined bit was an unknown's choice

My first rule called a difference on any bit the RTL defines `confirmed`, and the same
random runs showed that was wrong. `all-live` seed 3 read 3,364 such bits apart with
nothing wrong:

```systemverilog
unique casez (concat_3)
    2'b0?: casez_mux_0 = 1'h1;
    2'b1?: casez_mux_0 = mux_0;
    default: casez_mux_0 = 1'h0;
endcase
```

`concat_3` reads `xx` on both sides. A simulator takes `default` on an unknown selector,
so the RTL reads `0`, and the netlist's mux keeps `x`. Neither is wrong. The `0` only
looks defined.

So I added a second simulator with no unknowns, first from one start state and then from
four. `all-live` seed 4 broke four: the RTL held one bit at `0` from all of them and the
netlist read `1` from one. Over 42 start states the RTL itself reads `1` on 11, so an
unknown was deciding that bit too. The rule now takes 18 start states and a netlist wrong
from every one, and it separates these cleanly:

| Design, `without-abc` | Bits apart in Icarus | With an unknown in play | Backed by the second run | Replay says |
| --- | --- | --- | --- | --- |
| `all-live` seed 3 | 3,364 | 3,364 | 0 | `lead` |
| `all-live` seed 4 | 18 | 18 | 0 | `lead` |
| `deep-hierarchy` seed 1 | 10 | 0 | 10 | `confirmed` |
| `dedup-identity` seed 0 | 367 | 0 | 367 | `confirmed` |

## Acceptance divergence across tools

`--diff-sim` asks *do two simulators compute the same values?* — a
question about **behaviour**, and only after both tools already
**accept** the artifact. The complementary, earlier-in-the-pipeline
question is *do two tools even agree the artifact is legal?* When one
tool accepts an artifact and another **warns or rejects** it, that is
an **acceptance divergence**. Establish the language mode and supported
subset before attributing a disagreement. A mode mismatch or an
unsupported construct can explain a rejection. A disagreement within the
shared subset is a finding to investigate.

The acceptance-divergence detector lives in `divergence::run`. It is
off by default and changes no
emitted RTL. It does not run a generator or a behavioural oracle of
its own: it **composes** the same hardened `validate` orchestration the
parse/synth columns already use, projects each tool's run into an
`accept` / `warn` / `reject` **verdict**, and classifies any
disagreement. The unit of comparison is a *labelled tool*, so
`--yosys-mode both` contributes two labelled verdicts and a
without-abc-vs-with-abc disagreement is itself a divergence.

Each tool run records one of these verdicts.

| Verdict | What happened | `anvil hunt` reports it as |
| --- | --- | --- |
| `accept` | Clean, with no warnings | no finding |
| `warn` | Exit 0, with a warning | `warning` |
| `reject` | A non-zero exit | `reject` |
| `crash` | Died on a fault such as a segmentation fault or abort, exited `128` plus that signal as a wrapper script reports one, or reported an internal fault in itself | `crash` |
| `timeout` | Passed its deadline and was killed | `timeout` |
| `interrupted` | Stopped from outside, by the memory guard or Ctrl-C | `interrupted` |
| `not_started` | The process could not start | Skipped tool or `not_started` |

The cross-tool comparison groups an observed crash with rejections and
preserves its distinct `crash` verdict. Timeouts, interruptions and tools
that did not start stay outside the disagreement groups. If Verilator
accepts and Yosys reaches its deadline, the check reports a timeout. If
another tool completes and rejects the same artifact, the disagreement and
replay command identify that rejection.

**Every tool has a deadline of 600 seconds**, so one hung tool cannot stall a sweep.
Change it with `ANVIL_TOOL_DEADLINE_SECS`. Past the deadline the tool is killed along
with everything it started, so a Yosys waiting on `yosys-abc` takes `yosys-abc` with
it. ABC's default script is why this matters: it once took 495 seconds on one 58-line
module, though the plans here use a short script instead.

<!-- book-test: skip — opt-in column requires verilator + yosys on PATH -->
```bash
ANVIL_TOOL_DEADLINE_SECS=1800 cargo run --bin tool_matrix -- --out ./tool-matrix
```

**Temporary files stay with the run.** Each tool's `TMPDIR` is a directory inside its
output directory, removed when the tool ends however it ended. A failed Yosys leaves
its working directory behind, so without this those would build up on the system disk.

For `anvil hunt`, the default sandbox root is `.cache/anvil-sandbox` under
the nearest ancestor containing `.git` or `Cargo.toml`. A run from
`project/examples/` uses `project/.cache/anvil-sandbox/` when the closest
marker is in `project/`. When no marker exists, `.cache/anvil-sandbox` is
relative to the current directory. A non-empty `ANVIL_SANDBOX_ROOT` supplies
the sandbox path directly.

**An exit code does not always show a fault.** Verilator exits 1 on an internal error,
the same as an ordinary refusal, and Icarus prints `internal error:` and exits 0, which
would otherwise read as clean. So ANVIL reads their output for that report.

A run with optional compiler switches describes that particular configuration.
When comparing it with a run under the supported configuration, record the
compiler version and arguments alongside each verdict.

**Two limits.** Yosys has no such pattern yet, since no run has shown what its report looks
like. And a crash inside something a tool starts, and survives, reads as `reject`: if
`yosys-abc` dies and Yosys reports that as an error and exits 1, the verdict is what Yosys said.

The matrix, hunt and MCP surfaces use the same verdict classification.

- **the `tool_matrix --divergence` column** — a per-unit
  `DivergenceReport` over the tools the matrix already ran (no extra
  tool spawn, and — unlike `--diff-sim` — no tool-clean precondition,
  because a divergence is most interesting when one tool rejects what
  another accepts);
- **the `anvil hunt --divergence` axis** — a swept finding with
  `detection = "acceptance_divergence"` (see the User Guide);
- **the MCP `divergence` controlled tool** — for an agent (see
  [Driving anvil from an AI Agent](agent-mcp.md)).

<!-- book-test: skip — matrix column requires Verilator and Yosys on PATH -->
```bash
# Add the per-unit acceptance-divergence column to a tool_matrix run
cargo run --bin tool_matrix -- --divergence --out ./tool-matrix
```

The per-unit outcome is recorded under `ModuleReport.divergence` /
`DesignReport.divergence`:

```json
{
  "run_id": "…",
  "lane": "dut",
  "kind": "module",
  "top": "mod_1_0000",
  "sandbox": "…",
  "verdicts": [
    { "tool": "verilator",         "verdict": "accept", "exit_code": 0 },
    { "tool": "yosys-without-abc", "verdict": "accept", "exit_code": 0 },
    { "tool": "yosys-with-abc",    "verdict": "accept", "exit_code": 0 }
  ],
  "diverged": false,
  "divergences": []
}
```

The `saw_acceptance_divergence` coverage fact is **opportunistic** —
it fires when a divergence is seen but is **never a required gate**,
because on valid-by-construction RTL the steady state is that all tools
**agree** (`diverged: false`, as above). The detector also has a
tool-version-vs-version axis (one tool *kind*, two caller-supplied
binaries — e.g. `verilator-5.046` vs `verilator-4.228` — classified
`version_mismatch`); that axis is a library surface only, because an
allow-listed kind with a caller-supplied binary path is a larger trust
surface than the fixed-binary tools and is not exposed over the agent
interface.

The integration test in `tests/divergence_e2e.rs` checks that an all-agree
run records the per-tool verdicts with `diverged: false`. A separate
synthetic accept/reject pair checks the `accept_reject` classification.

## Provenance

<!--provenance-->
- Icarus, sv2v and slang adapter checks: `SIGNOFF-SURFACE-EXPANSION.3`, `DOWNSTREAM-ADAPTER-EXPANSION.2b.2` and `DOWNSTREAM-ADAPTER-EXPANSION.2c.2a`.
- Differential simulation, equivalence timing and pending Yosys verification: `DIFFERENTIAL-SIMULATION.3b.2`, `TRUST-HARDENING.8d1` and `TRUST-HARDENING.50`.
- Shared acceptance verdicts and their checks: decisions `0017` and `0019`, `ACCEPTANCE-DIVERGENCE-HUNTING.2c.2` and `ACCEPTANCE-DIVERGENCE-HUNTING.2f`.
<!--/provenance-->
