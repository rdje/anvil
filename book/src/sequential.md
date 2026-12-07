# Sequential Logic: Flops and Cone Boundaries

Flops are part of the same fanin-cone recursion as combinational logic
— they are not a later phase. The recursion principle handles them
naturally:

- **Q is a leaf in the *current* cone.** When the recursion picks
  "this signal is driven by a flop," the flop's Q output terminates
  the descent for this cone, exactly like a primary input does.
- **D opens a *new* cone.** The flop's D input becomes a fresh sub-cone
  rooted at D, queued on a worklist for later construction by the same
  `build_cone` function. That sub-cone may itself contain flops; their
  Ds get queued in turn.
- **The worklist drains to quiescence.** The main loop pops flops one
  at a time and recursively builds their D-cones until no flops remain
  pending.

This is why we did not split sequential into a later phase: it is the
same recursion with one extra choice in the node-kind picker.

## Synchronous-design discipline

Generated modules with state use **one or more declared clock domains**.

- The K=1 default ("single clock domain") uses one `clk` input
  port (1 bit, posedge) + one `rst_n` input port (1 bit, async,
  active-low). Every flop uses these two ports; all flops emit
  into a single `always_ff @(posedge clk or negedge rst_n)`
  block.

- The K=N multi-clock case declares N pairs
  of `clk_X`/`rst_n_X` input ports + N `ClockDomain` entries on
  `Module.clock_domains`; every flop carries a `domain` tag in
  `Module.flop_domains` (defaulting to 0 — the K=1 special
  case). With the default clock and reset settings, the emitter generates one
  `always_ff @(posedge clk_X or negedge rst_n_X)` block per used domain.
  Every supported cross-domain signal is wrapped by-construction in a
  synchronizer chain. The default chain is the original 2-flop
  primitive; `Config::cdc_synchronizer_stages >= 3` opts into the
  N-flop variant. There is no generate-then-filter step (rules-first
  generation, `feedback_rules_first_generation.md`).

The per-flop domain tag selects a declared clock and reset pair. Library
callers building their own IR can also choose synchronous, asynchronous, or
resetless flops. The emitter groups these by domain and reset kind. [Reset kinds in the IR](ir.md)

An authored flop can capture only when a one-bit enable is high. Set its
`enable` to the condition's node ID. An asynchronous active-low example
with one enabled flop emits this update.

```systemverilog
always_ff @(posedge clk or negedge rst_n) begin
    if (!rst_n) begin
        flop_0 <= 4'h0;
    end else begin
        if (en) flop_0 <= d;
    end
end
```

The reset applies even while `en` is low. Outside reset, low or unknown
`en` leaves the previous Q in place. Synchronous and resetless flops use
the same guarded update with their own clock and reset event rules. The
enable remains a dependency during compaction, and the state sharing
proof compares the condition as part of the update.

Set `--flop-enable-prob` to a value from `0.0` to `1.0` to enable
ordinary generated flops. The generator uses bit 0 of an existing data
input. This seed emits one falling-edge flop with `i_0` as its enable,
`i_1` as its data, and `o_0` as its output.

```bash
cargo run --release -- --seed 11 --flop-enable-prob 1 --flop-resetless-prob 1 \
  --falling-edge-clock --flop-prob 1 --flop-qfeedback-prob 0 --max-depth 1 \
  --max-flops-per-module 1 --min-inputs 2 --max-inputs 2 --min-outputs 1 \
  --max-outputs 1 --min-width 1 --max-width 1 --constant-prob 0 \
  --terminal-reuse-prob 1 --min-mux-arms 2 --max-mux-arms 2
```

```systemverilog
always_ff @(negedge clk_n) begin
    if (i_0) flop_0 <= i_1;
end
```

With `i_0` low, the first falling edge leaves `o_0` unknown. Set
`i_0` and `i_1` high to capture 1 on the next falling edge. Lower
both inputs to hold 1, then raise `i_0` to capture 0. The setting is
independent of reset timing, reset polarity, and clock edge. CDC
synchronizers and dedicated registered hierarchy routes capture on
their existing schedules.

Set `flop_resetless_prob` to select ordinary flops that capture D without
a reset. The generator checks this probability first, then uses
`flop_sync_reset_prob` for the remaining ordinary flops. At
`--flop-resetless-prob 1`, the ordinary flops need only a clock. This
invocation generates falling-edge flops with no reset input.

```bash
cargo run --release -- --seed 44 --flop-prob 1 --max-depth 4 \
  --max-flops-per-module 4 --flop-resetless-prob 1 --falling-edge-clock
```

In the full CLI or MCP JSON config, set `flop_resetless_prob` to a value
from `0.0` to `1.0`. An omitted key uses `0.0`. At intermediate values, a
module can contain resetless and reset-defined flops on the same clock.
The reset port stays when a retained flop or child interface requires it.
Dedicated registered hierarchy routes, CDC synchronizers, FSMs and memory
templates keep their existing control behavior.

The emitted resetless flops power up unknown. A register may stay unknown
through additional clocks if its D input depends on unknown state. The
[differential comparison](synthesizability.md#resetless-registers-in-differential-simulation)
uses a controlled zero start. Netlist proof uses the reset ports present on
the emitted interface and [replays model inputs](synthesizability.md#what-a-replay-says).

Set `flop_sync_reset_prob` to select synchronous reset for reset-defined
flops produced by the DUT cone builder. A synchronous reset checks its reset input on the
active clock edge and emits `always_ff @(posedge clk)`. With intermediate
probabilities, one domain can contain both reset kinds. Each kind emits its
own block using the domain's clock and reset ports. Dedicated CDC registers,
registered hierarchy routes, FSM state, and memory templates retain their
own reset behavior.

```bash
cargo run --release -- --seed 44 --flop-prob 1 --max-depth 4 \
  --max-flops-per-module 4 --flop-sync-reset-prob 1
```

The [construct inventory](construct-inventory.md) records the corpus measured
before this knob was added. The live `flop_reset_provenance` analysis reports
the reset kind of each flop in a generated artifact. The
`num_sync_reset_flops` metric counts retained synchronous-reset flops. In a
hierarchical design, each emitted module definition contributes its count
once.

By default, the DUT uses active-low reset. Use `--active-high-reset` to
declare `rst` and, on a two-domain DUT, `rst_b` as active-high reset inputs.
The choice applies across the hierarchy, including FSM state registers and
the CDC synchronizer. Synchronous reset takes effect on the active
clock edge. An asynchronous flop uses `always_ff @(posedge clk or posedge rst)`
and `if (rst)`. Memory blocks keep their clocked behavior with a shared reset
port on the module interface.

```bash
cargo run --release -- --seed 44 --flop-prob 1 --max-depth 4 \
  --max-flops-per-module 4 --active-high-reset
```

Use `active_high_reset: true` in the full JSON configuration for the CLI or
MCP. Configurations that omit the key keep their previous RTL. The request
echo includes the new field, which changes the generated artifact's run ID.
Differential simulation and netlist checking support both assertion levels.
See [differential simulator timing](synthesizability.md#differential-simulation)
and [netlist proof premises](synthesizability.md#does-synthesis-preserve-behaviour).

Use `--falling-edge-clock` to generate a DUT that samples the falling edge
of `clk_n`. The option applies to flops, FSM state, clocked memory blocks,
and the clock passed through hierarchy wrappers. A promoted CDC domain uses
`clk_n_b`. For example, an asynchronous flop combines the falling clock and
the default active-low reset as `always_ff @(negedge clk_n or negedge rst_n)`.
With `--active-high-reset`, the reset event becomes `posedge rst`.

```bash
cargo run --release -- --seed 44 --flop-prob 1 --max-depth 4 \
  --max-flops-per-module 4 --falling-edge-clock
```

In the full JSON configuration for the CLI or MCP, set
`falling_edge_clock: true`. Configurations that omit the key keep their
rising-edge RTL. The effective Config echo includes the field, so its
addition changes the run ID. The [differential bench](synthesizability.md#differential-simulation)
and [netlist replay](synthesizability.md#what-a-replay-says) follow the selected edge.

`num_active_high_async_reset_flops` counts retained asynchronous flops whose
declared reset port asserts high. `num_falling_edge_flops` counts retained
flops whose declared clock samples on the falling edge. `num_resetless_flops`
counts retained flops without reset. `num_enabled_flops` counts retained
flops with an explicit capture condition. The CLI and MCP report these
counts. Hierarchy totals count each emitted module definition once, even
when several instances share it.

Add `--introspect` to the falling-edge example above to read
`introspection.module_metrics.num_falling_edge_flops`. Seed 44 reports `3`
with the flag and `0` with the default clock. For a hierarchy, use
`introspection.design_metrics.num_falling_edge_flops` for the total. The
MCP `introspect` tool returns the same fields when sent the effective Config.

For resetless generation, the seed 44 example reports four retained
`num_resetless_flops`. A mixed seed 45 run with `--flop-resetless-prob 0.5`
and `--flop-sync-reset-prob 1` reports three resetless flops and one
synchronous-reset flop. The two counts describe the retained state.

The seed 11 enable example reports one `num_enabled_flops` with
`--introspect`. This field counts the flop in the emitted design, before
synthesis optimizes the circuit. Query `flop_reset_provenance` to find
the node that controls capture.

The focused matrix builds synchronous-reset, active-high asynchronous-reset,
falling-edge, resetless, and explicit-enable forms for each construction
strategy. It requires `saw_sync_reset_flops`, `saw_active_high_async_reset_flops`,
`saw_falling_edge_flops`, `saw_resetless_flops`, and `saw_enabled_flops`
from the generated designs.

<!-- book-test: skip — requires installed Verilator, Yosys, and Icarus -->
```bash
cargo run --release --bin tool_matrix -- --flop-forms-gate --yosys-mode both \
  --iverilog-compile --out .cache/scratch/flop-forms-gate
```

At base seed 0, each explicit-enable case retains four enabled flops.
All 15 cases pass without warnings through Verilator, Icarus and both
Yosys synthesis plans. The seed 42 hierarchy reports 12 enabled flops
across four definitions, with counts of 4, 4, 4 and 0.

A generated one-bit synchronous-reset example at seed 10 uses `i_1`
as the enable and `i_0` as the data. Yosys infers one `$sdffe` with a
falling clock and active-high reset and enable. The simulation observes
hold while disabled, capture while enabled, and reset on the falling edge
even when the enable is high. Both netlist synthesis plans prove the
fixture through three steps.

On the seed 44 example, Yosys `proc` and `opt` inferred three `$sdff`
cells and one `$sdffe` cell with synchronous reset. The default reset
form inferred three `$adff` cells and one `$adffe` cell. Each run split
one 28-bit logical flop into 15 bits without enable and 13 bits with enable.
The active-high case inferred the same asynchronous cell types with
`ARST_POLARITY = 1`, compared with `0` in the default. Icarus and Verilator
observed an off-edge reset on the asynchronous output and a reset on the
next rising edge on the synchronous output. The falling-edge run retains
the four asynchronous cells with `CLK_POLARITY = 0`, compared with `1`
in the default. Both simulators observe 33 changes to the registered values
on falling edges and produce the same 16 sampled rows.
[Yosys register cells](https://yosyshq.readthedocs.io/projects/yosys/en/v0.70/cell/word_reg.html)

This command generates a one-bit resetless capture from `i_1` to `o_0`.

```bash
cargo run --release -- --seed 15 --flop-resetless-prob 1 --flop-prob 1 \
  --max-flops-per-module 1 --flop-qfeedback-prob 0 --max-depth 1 \
  --min-inputs 2 --max-inputs 2 --min-outputs 1 --max-outputs 1 \
  --min-width 1 --max-width 1
```

Icarus reads `x` at startup. Driving `i_1` to `1` leaves `o_0` unknown
until the first rising edge. Driving `i_1` to `0` leaves `o_0` at `1`
through the falling edge, then the next rising edge captures `0`.
Yosys `proc` and `opt` retain one `$dff` with `D`, `CLK` and `Q`.
With a shared zero start, Icarus and Verilator agree on eight sampled values.

The single-domain default remains byte-identical to the earlier generator.
When `Module.clock_domains` is empty, the emitter uses the implicit clock
and reset returned by `Module::effective_clock_domains`. Set
`multi_clock_prob` above zero to let eligible modules gain a second domain.

## Why this discipline

A real synchronous digital design — the kind that ships in silicon —
has exactly this shape: one or more clocks, one or more resets, all
sequential elements within a domain clocked together, every
domain-crossing signal properly synchronized.

Forcing the discipline by construction — there is no IR field for
per-flop clock-source choice (only the domain tag) or per-flop
reset polarity — guarantees that no random choice can violate it.
During multi-clock promotion, the source flop stays in domain A. The first
stage of the one-bit synchronizer directly samples its Q output using
domain B's clock. Each later stage samples the preceding stage on the
same clock, and the final stage drives the selected output. The default
chain has two stages. Larger counts add stages in domain B.

## Cone boundaries

Without flops, every primary output is the root of one combinational
cone that recurses until it hits primary inputs. A module is one
forest of combinational cones, one per output.

With flops, a cone can terminate at a flop's Q output. From the
perspective of the cone being built, Q is a leaf — same as a primary
input. But the flop itself has a D input, which must be driven by
*another* combinational cone, generated separately.

The result is a circuit with multiple "cone regions" stitched together
by flops. This matches the standard definition of synchronous digital
logic: combinational logic between registers.

## The worklist

```text
flop_worklist = Queue::new()

# generate output cones first
for out in outputs:
    drive_cone(out, build_cone(...))

# drain flop worklist
while not flop_worklist.empty():
    flop = flop_worklist.pop()
    drive_cone(flop.d, build_cone(...))
```

Inside `build_cone`, when the recursion picks "this node is a flop":

1. Allocate a new `Flop` with the requested width.
2. Add it to the module.
3. Push it onto the worklist (its D-cone will be generated later).
4. Add its Q to the signal pool (so subsequent cones can share it).
5. Return the FlopQ node as the chosen sub-expression.

The worklist may grow during draining (a D-cone may itself contain
flops). The loop terminates because cone recursion has a finite depth
budget and module construction has a finite `max_flops_per_module`
budget; `flop_prob` may be set to `1.0` for stress profiles without
making the worklist unbounded.

## Flop reuse

Once a flop exists, subsequent cones (other outputs, other flops' Ds)
may pick that flop's Q from the signal pool. This is how sequential
circuits get *shared state* — multiple downstream signals reading the
same register.

Without reuse, every output would have its own private flop chain,
producing unrealistic and bloated designs. Reuse probability is
controlled by the `--share-prob` knob.

Under `identity_mode = node-id`, there is a second sequential-sharing
path after drain: if two flops ended up with the same emitted state
semantics over the same canonical leaf endpoints, they are merged even
if they were born as distinct registers. In the current generator flow,
this pass runs during leaf finalisation before the opt-in multi-clock
promotion pass, so promotion-added synchronizer flops are not
re-merged by this pass. The signature still includes
`Module::flop_domain`, so a library caller or future pass that runs
after explicit domain tags exist will not merge equal-looking flops
across domains. The proof is still bounded:
normalized structural proof first, plus a bounded semantic check for
small-support cones. The semantic branch has the same support/node/work
budget as the combinational merge proof, so shallow 12-endpoint-bit
cones can qualify and larger candidates fall back to structural proof.
That is stronger than exact `d: NodeId` equality, but still not full
sequential equivalence.

There is one deliberately narrow coinductive class: exact reset-defined
self-hold. If two flops have the same width, reset kind, reset value,
and clock/reset domain, and each D input is exactly its own Q, they can
share one state element:

```systemverilog
always_ff @(posedge clk or negedge rst_n) begin
    if (!rst_n) begin
        a <= 8'h00;
        b <= 8'h00;
    end else begin
        a <= a;
        b <= b;
    end
end
```

After reset, `a` and `b` are equal; each next state is its current
state, so equality is preserved forever. Resetless flops retain independent
startup values even when their D cones match. ANVIL does **not** extend that
reasoning to cross-domain self-hold, reset-value
mismatches, width mismatches, mutually-recursive registers, retiming, or
feedback that is only semantically equivalent after additional rewriting.

The same identity discipline now applies to deterministic generated FSM
blocks. FSMs reset to state 0 and carry explicit transition and
output tables, so two FSM blocks can share one state machine when
their selector proof, encoding, state count, transition table, output
table, and output width match. Memories stay opaque because their
stored contents are not reset-defined in the current template.

## Enum state declarations

Set `--fsm-state-enum` or `config.fsm_state_enum` to declare the state
and next-state variables of generated FSMs with a shared enum type.
Use `--fsm-prob` to select the FSM motif. The enum option defaults to
off. It uses the FSM's existing state values and consumes no random draws.

Each enumerator has an explicit, width-sized value from the selected
binary, one-hot or Gray encoding. Assignments use those enumerators or
a variable of the same type. The reset, next-state decode and Moore or
Mealy output logic use the same state transitions as the default form.

<!-- book-test: skip — runs the local CLI and writes an RTL sample -->
```bash
mkdir -p .cache/scratch
target/release/anvil --seed 7 --min-width 4 --max-width 8 \
  --fsm-prob 1 --fsm-state-enum --metrics > .cache/scratch/fsm-state-enum.sv
```

`num_emitted_fsm_state_enums` counts one typedef per retained FSM.
A design counts each emitted module definition once. In `fsm_provenance`,
`state_declared_as_enum` reports the declaration type for an individual FSM.

Paired simulations matched state and output over 12,300 observations
across Moore and Mealy examples for all three encodings. Verilator,
both Yosys synthesis paths and Icarus accepted the six examples and a
grouped design with two enum declarations. Icarus required an explicit
cast for the ternary assignment in a separate control.

[IEEE 1800-2017 §6.19](https://fpga.mit.edu/6205/_static/F23/documentation/1800-2017.pdf#page=117)

## Combinational FSM paths

Set `--stateful-cone-prob 1` alongside `--fsm-prob 1` to add logic before
and after an FSM. The machine uses `sel ^ select_mix` as its selector,
and `q` reports the decoded value XORed with `output_mix`. Each added input
matches the width of the signal it modifies. The clock, reset, state
encoding and transition and output tables follow the original FSM template.

```bash
cargo run --release -- --seed 3 --fsm-prob 1 --fsm-mealy-prob 1 \
  --stateful-cone-prob 1
```

In the Mealy form, the mixed selector affects both the next state and the
current decoded result. In the Moore form, the mixed selector affects
state transitions, and the decoded value changes when the state changes.
`output_mix` can change the final output between clock edges in either form.
`fsm_provenance` shows the selector's input support. `--introspect` reports
the two XOR gates.

## FSM outputs: Moore vs Mealy

A caller-built `Fsm` has one transition row per state and `2^sel_width`
entries per row. A one-bit selector needs two entries per state and a
two-bit selector needs four. A transition entry must identify a declared
state. The Moore output table has one value per state. The optional Mealy
table follows the same shape as the transition table. Every output value
fits `out_width`, and each `FsmOut` node matches that width. For example,
a one-bit output accepts table values 0 and 1.

`ir::validate::validate` returns `BadFsm` if the expected row size cannot
be represented as `usize` on the current host. It checks each row's
actual length when the expected size fits.

A generated FSM (the Phase-6 `fsm_prob` motif) is a **Moore** machine by
default: its output is decoded from the current state alone. The opt-in
`fsm_mealy_prob` knob turns the output **Mealy** — it then depends on the
current *input* as well as the current state. Both modes use the current
state and input selector to look up the next state. Both asynchronously
reset the state register to state 0. The mode controls the output decode.
Leaving the knob off preserves the default Moore RTL.

```bash
cargo run --release -- --seed 3 --fsm-prob 1.0 --fsm-mealy-prob 1.0 \
      --min-width 2 --max-width 4 --flop-prob 0.0 \
      --constant-prob 0.0 --max-depth 1
```

```systemverilog
    localparam logic [1:0] FSM0_S0 = 2'h1;
    localparam logic [1:0] FSM0_S1 = 2'h2;

    // Next state: input-dependent transition (case (state) -> case (sel))
    always_comb begin
        fsm_next_0 = fsm_state_0;
        case (fsm_state_0)
            FSM0_S0: case (sel)
                2'h0: fsm_next_0 = FSM0_S1;
                2'h1: fsm_next_0 = FSM0_S0;
                2'h2: fsm_next_0 = FSM0_S1;
                2'h3: fsm_next_0 = FSM0_S0;
                default: fsm_next_0 = FSM0_S0;
            endcase
            FSM0_S1: /* ... */ ;
            default: fsm_next_0 = FSM0_S0;
        endcase
    end

    // State register: asynchronous reset to state 0 in either mode
    always_ff @(posedge clk or negedge rst_n) begin
        if (!rst_n) fsm_state_0 <= FSM0_S0;
        else fsm_state_0 <= fsm_next_0;
    end

    // MEALY output: decodes (state, sel) — the output reads the input
    always_comb begin
        case (fsm_state_0)
            FSM0_S0: case (sel)
                2'h0: fsm_0 = 2'h2;
                2'h1: fsm_0 = 2'h1;
                2'h2: fsm_0 = 2'h0;
                2'h3: fsm_0 = 2'h3;
                default: fsm_0 = 2'h0;
            endcase
            FSM0_S1: /* ... */ ;
            default: fsm_0 = 2'h0;
        endcase
    end
```

The Mealy output is a per-`(state, sel)` constant table that mirrors the
transition table — the same nested-`case` form ANVIL already proves
synthesizable for the next-state decode, so a Mealy FSM stays inside the
synthesizable subset. The example passed Verilator `-Wall` in 1800-2012,
2017 and 2023 modes, both Yosys modes, and Icarus. The output uses the
existing `Node::FsmOut` in both modes. The generator builds the selected
table during construction and skips Mealy FSMs during FSM dedup. Emission is
counted by `num_mealy_fsm_modules` (introspection schema `1.13`,
`<= num_fsm_modules`) and gated downstream-clean by the repo-owned
`phase6_mealy_fsm` `tool_matrix` scenario (`saw_mealy_fsm_design`). See
[Knobs](knobs.md#opt-in-capability-knobs-default-off-cli-and---config-settable).

`num_fsm_modules` and `num_mealy_fsm_modules` count **module definitions**
in a design. The per-module `num_fsms` and `num_mealy_fsms` count FSM blocks
within a module. A flat run reports them under `introspection.module_metrics`.
Add `--introspect` to the seed-3 command to see `num_mealy_fsms` equal to `1`.
The depth-one example below reports one Mealy module definition in
`introspection.design_metrics.num_mealy_fsm_modules`. The wrapper instantiates
that definition twice, so `num_instances` is `2`.

```bash
cargo run --release -- --seed 7 --min-hierarchy-depth 1 --max-hierarchy-depth 1 \
      --min-child-instances-per-module 2 --max-child-instances-per-module 2 \
      --fsm-prob 1 --fsm-mealy-prob 1 --introspect
```

`fsms_merged` measures how many blocks the state-sharing pass removed. See
[Knobs](knobs.md#per-module-and-per-design-motif-metrics-are-different-questions).

## K=1 clock and reset shape

The default K=1 path declares one clock and one reset as ports of the
module whenever the module contains at least one flop:

```systemverilog
module mod_42_0007 (
    input  logic        clk,
    input  logic        rst_n,
    input  logic [7:0]  i_0,
    ...
    output logic [7:0]  o_0,
    ...
);

    always_ff @(posedge clk or negedge rst_n) begin
        if (!rst_n) begin
            flop_0 <= 8'h0;
            ...
        end else begin
            flop_0 <= add_3;
            ...
        end
    end
```

In this K=1 shape, every flop uses `clk` (posedge) and `rst_n`
(async, active-low). Reset value is chosen per flop, biased toward 0.
For K=N multi-clock modules, each flop's domain tag selects one of the
declared clock and reset pairs. All flops sharing a reset port use the
same assertion level. All flops sharing a clock use its declared edge.
The Rust IR accepts [falling-edge clock declarations](ir.md). Generated
DUTs use rising edges by default and can use falling edges with
`--falling-edge-clock`.

(Flop names are `flop_<id>` per Rule 12; the D-driving wire is a
gate named `<kind>_<N>` — `add_3` above stands in for whatever op
the generator picked. See [Rule 12](structural-rules.md) for the
full naming contract.)

When a module carries no sequential state anywhere, the `clk` and
`rst_n` ports are omitted from the port list. This avoids spurious
"unused input" lint warnings on pure comb-only modules.

Hierarchy wrappers expose the shared clock for their stateful children.
A wrapper whose children have clock-only state can forward just the clock.
Children with a reset declaration and configured parent-local state use a
shared reset.

### Multi-clock and CDC

Use `--multi-clock-prob` to give an eligible module a chance to gain a
second clock domain. `--cdc-synchronizer-stages` controls how many flops
synchronize the chosen crossing. You can also set both fields in a JSON
config. When the per-module roll fires, the generator's promotion pass
handles the crossing in the following steps.

1. Checks for a primary clock and reset pair, then picks the first one-bit
   output port directly driven by a flop's Q.
2. Allocates `clk_b` and `rst_n_b` by default, with `clk_n_b` for a falling
   clock and `rst_b` for active-high reset. Declares the two clock domains
   `a` and `b`.
3. Constructs a synchronizer chain in domain 1. The default
   `Config::cdc_synchronizer_stages = 2` calls the compatibility
   `src/gen/multi_clock.rs::construct_2flop_synchronizer` path; setting
   the config value to `N >= 3` uses the N-flop synchronizer extension.
   Every new stage uses domain B's clock and reset. The first stage's D
   input is the source flop's Q. Each later D input is the previous stage's Q.
4. Rewires the chosen output to the last stage's Q.

The hierarchy planner binds each stateful child to its declared controls. It
defers clock promotion until the design knows which definitions are
instantiated. An eligible top or standalone module can still gain a second
domain. Its clock and reset ports leave the data interface widths intact.
Promotion uses an existing primary clock and reset pair, so a clock-only
resetless module stays single-domain. A mixed module with a declared reset
can promote and give its synchronizer the destination domain's reset.

This standalone example gives promotion a one-bit flop-driven output.

<!-- book-test: skip — runs the local CLI and writes an RTL sample -->
```bash
anvil --seed 42 --min-width 1 --max-width 1 --flop-prob 1 \
  --multi-clock-prob 1 --out .cache/scratch/multi-clock-example
```

In `manifest.json`, the module reports `num_clock_domains: 2` and
`num_cdc_2_flop_synchronizers: 1`. Repeating with `--multi-clock-prob 0`
uses the implicit single clock and the manifest reports zero explicit
clock domains and zero synchronizers.

The result is a K=2 module whose B-domain output is synchronized from
the A-domain source flop. Both Verilator and Yosys accept the emitted SV
without configuration (`int_multi_clock_2flop_sync` and
`int_multi_clock_3flop_sync` scenarios in the default `tool_matrix`
sweep exercise the default and N-flop paths). The
`saw_multi_clock_design`, `saw_cdc_2_flop_synchronizer`, and
`saw_cdc_nflop_synchronizer` coverage facts surface in
`tool_matrix_report.json`.

The differential testbench drives both generated clocks with the same
period and samples the outputs after reset. The comparison builds each
Verilator model with one worker. In a seed-42 comparison,
Icarus Verilog and Verilator agreed on all 64 samples for each of the
two- and three-stage variants under that schedule.

For direct library use:

```rust,ignore
let mut cfg = anvil::Config {
    multi_clock_prob: 1.0,
    cdc_synchronizer_stages: 3,
    flop_prob: 1.0,
    min_width: 1,
    max_width: 1,
    ..anvil::Config::default()
};
let module = anvil::Generator::new(cfg).generate_module();
let metrics = anvil::metrics::compute(&module);
assert!(metrics.max_cdc_synchronizer_stages >= 3);
```

The pass is **rules-first** (`feedback_rules_first_generation.md`):
the synchronizer is constructed in place at the moment of the
domain-crossing decision; there is no post-pass filter.

Each promoted module gets one synchronized, one-bit flop-driven output.
The chain has two stages by default. Multi-bit, pulse and reset-domain
crossings remain future work.

## Combinational cycles

Forbidden by construction. The cone recursion only references signals
that already exist in the pool when picked. The pool only contains
primary inputs, flop-Qs, and previously-generated internal wires from
*earlier* recursions. Newly-created gates are added to the pool only
*after* their operands are resolved. Therefore no gate can transitively
reference itself through pure combinational logic.

Sequential cycles (state machines) are *expected*: a flop's D can
reference its own Q, and that's a valid storage element. The flop
breaks the loop temporally.

## Flop motifs: M-to-1 mux on D

Every flop's D input is driven by either:

- **M = 0** — no mux; D is generated by a single recursive cone of width N
  (the simplest case, equivalent to a standard register).
- **M >= 2** — an M-to-1 mux in one of two encoding styles. M = 1 is
  excluded by design (a 1-arm mux is just a wire).

The encoding style is picked per-flop (`flop_mux_encoding_prob` knob):

- **One-hot style**: M 1-bit select bits, each a recursion point. The
  design contract is that at most one select fires at a time. Assembled
  as `OR_i({N{sel_i}} & data_i)` plus an optional Q-feedback term.
- **Encoded style**: one select bus of width `ceil(log2(M))`, a single
  recursion point. Value `k` routes `data_k` onto D. When `sel` falls
  outside `[0, M)` (possible when M is not a power of 2), the
  fall-through routes 0 (ZeroDefault) or Q (QFeedback).

Within each encoding style, `FlopKind` further chooses the
"no-valid-selection" behavior (ZeroDefault vs QFeedback). The two axes
are orthogonal:

| Style    | Kind          | No-select behavior                          |
|----------|---------------|---------------------------------------------|
| OneHot   | ZeroDefault   | D = 0 when every sel is 0                   |
| OneHot   | QFeedback     | D = Q when every sel is 0                   |
| Encoded  | ZeroDefault   | D = 0 when sel >= M; D = data_k when sel=k  |
| Encoded  | QFeedback     | D = Q when sel >= M; D = Q when sel=0; D = data_k when sel=k for k in [1, M) |

In the Encoded + QFeedback case, the slot at index 0 is *replaced* by
Q — there is no `data_0` sub-cone; the recursion builds only M-1
data sub-cones (indices 1..M).

The one-hot variants below describe the assembled gate tree; the
encoded variants use a chained ternary over `Eq(sel, k)` for each k.

### Kind 1 — `ZeroDefault`
```text
D = ({N{sel_0}} & data_0) | ({N{sel_1}} & data_1) | ... | ({N{sel_{M-1}}} & data_{M-1})
```
When all M selects are 0, all AND-masked terms are 0 and D = 0. The
flop loads zero on the next clock edge.

### Kind 2 — `QFeedback`
```text
none_selected = ~(sel_0 | sel_1 | ... | sel_{M-1})
D = ({N{sel_0}} & data_0) | ... | ({N{none_selected}} & Q)
```
When all M selects are 0, `none_selected` is 1 and the Q-feedback term
holds: D = Q. The flop holds its current value.

### Recursion structure

When M = 0, the flop's D is built by a single recursive cone of width
N. When M >= 2, every one of the M N-bit data entries and every one
of the M 1-bit select bits is a **recursion point**:

```text
build_flop_d(width N, kind):
    M = pick_M()                              // 0 or 2..=max_mux_arms
    if M == 0:
        return build_cone_with_retry(N)    # Q can be a leaf freely
    arms = []
    for i in 0..M:
        data_i = build_cone_with_retry(N)  # Q can appear any number of times
        sel_i  = build_cone_with_retry(1)  # Q can appear any number of times
        arms.push(data_i, sel_i)
    return assemble(arms, kind, Q)
```

The assembly step builds `replicate-AND-OR` gate trees from the
recursively-generated leaves. Sub-cones may themselves spawn flops,
which are queued on the same worklist; the drainer loops to quiescence.

### One-hot is a contract, not enforced

The select bits are recursively generated and not constrained to be
mutually exclusive. The hardware *assumes* they are one-hot (this is a
design contract). When the contract is violated, multiple data paths
OR together — which is exactly what the gate structure produces. There
is no extra logic in the generator to enforce one-hot at runtime.

### Q-feedback in the D-cone is freely permitted

A flop's own Q may appear **any number of times** as a leaf inside
any of its data, select, or direct-D sub-cones. Q→D feedback through
arbitrary combinational logic is a legal synchronous pattern —
counters, toggles, accumulators, state machines all work this way.
The clock edge breaks the loop temporally: `Q[n+1]` depends on
`Q[n]` plus possibly other inputs.

This is independent of the explicit Q-feedback mux term in
`FlopKind::QFeedback`. The mux term fires when *no* select asserts
and is a structured fall-through path. The Q-in-sub-cone freedom
just makes Q a normal shareable leaf during cone construction.

Combinational self-reference within the Q→D logic is still impossible
— that is Rule 1 (Combinational no-loop) in the
[Structural Rules catalog](structural-rules.md).

See Rule 2 in the [Structural Rules catalog](structural-rules.md) for
the authoritative statement.

## Reset value selection

Reset values are chosen randomly per flop, with a bias toward zero
(zero is by far the most common reset value in real designs). The
current distribution: 50% zero, 25% all-ones, 25% other random value.

This is a knob if it ever needs tuning, but the default is sensible.

## Provenance

<!--provenance-->
- Multi-clock domains, synchronizer scope and CLI flags: `MULTI-CLOCK-CDC`, `MULTI-CLOCK-CDC.1` and `KNOB-ERGONOMICS-AND-PRESETS.2b.1`.
- Mealy FSM outputs: decision `0024`.
<!--/provenance-->
