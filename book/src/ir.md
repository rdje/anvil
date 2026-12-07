# The Circuit IR

> A name such as `anvil-<name>` identifies a recorded run. Use the command
> beside the result to repeat the run. The records under `docs/evidence/`
> and the evidence inventory describe the available results and older runs.

The IR is the circuit. Everything else — generator, emitter, validator —
operates on it.

## Core types

```rust,ignore
pub struct Design {
    pub top:     String,
    pub modules: Vec<Module>,
}

pub struct Module {
    pub name:    String,
    pub inputs:  Vec<Port>,
    pub outputs: Vec<Port>,
    pub clock:   Option<PortId>,
    pub falling_edge_clock_ports: BTreeSet<PortId>,
    pub reset:   Option<PortId>,
    pub active_high_reset_ports: BTreeSet<PortId>,
    pub nodes:   Vec<Node>,                // arena of internal signals
    pub flops:   Vec<Flop>,
    pub instances: Vec<Instance>,
    pub drives:  Vec<(PortId, NodeId)>,    // which node drives each output

    // Construction-time hash-consing tables (Rule 21).
    // Key → Vec<NodeId> where the vector length is capped at
    // `max_ast_instances`. Callers go through `intern_gate` /
    // `intern_constant` rather than pushing into `nodes` directly.
    gate_instances:  HashMap<(GateOp, Vec<NodeId>, u32), Vec<NodeId>>,
    const_instances: HashMap<(u32, u128),              Vec<NodeId>>,

    // Per-module knob mirrors (populated from Config at module
    // creation, immutable thereafter).
    pub max_ast_instances:        u32,                       // Rule 21
    pub mux_arm_duplication_rate: f64,                       // Rule 22
    pub operand_duplication_rate: f64,                       // Rule 8 extended
    pub identity_mode:            IdentityMode,              // Rule 21c coarse mode
    pub factorization_level:      FactorizationLevel,        // Rule 21c

    // --- Post-hoc telemetry (incremented live, surfaced via Metrics) --
    pub priority_encoder_built:    u32,   // block-build counters
    pub comb_mux_one_hot_built:    u32,
    pub comb_mux_encoded_built:    u32,
    pub case_mux_built:            u32,
    pub casez_mux_built:           u32,
    pub for_fold_built:            u32,
    pub fold_identities_applied:   u64,   // ConstantFold layer fires
    pub peephole_rewrites_applied: u64,   // Peephole layer fires
    pub flatten_associative_applied: u64, // Associative layer fires
    pub flops_merged:             u32,    // endpoint-aware flop merges
    pub semantic_gates_merged:    u32,    // bounded semantic gate merges
    pub nodes_compacted:           u32,   // compact_node_ids removals
    pub knob_rolls:                KnobRollCounters, // per-knob attempts/fires
}

pub struct Port {
    pub id:    PortId,
    pub name:  String,
    pub width: u32,
    pub dir:   Direction,                  // In | Out
}

pub struct Instance {
    pub id:     InstanceId,
    pub name:   String,
    pub module: String,                    // child module name
    pub inputs: Vec<(PortId, NodeId)>,     // child input port -> parent node
}

pub enum Node {
    PrimaryInput { port: PortId, width: u32 },
    Constant     { width: u32, value: u128 },
    FlopQ        { flop: FlopId, width: u32 },
    InstanceOutput { instance: InstanceId, port: PortId, width: u32 },
    Gate {
        op:       GateOp,
        operands: Vec<NodeId>,
        width:    u32,
        deps:     DepSet,
    },
}

pub enum GateOp {
    // Bitwise
    And, Or, Xor, Not,
    // Arithmetic
    Add, Sub, Mul,
    // Comparison (output is 1-bit)
    Eq, Neq, Lt, Gt, Le, Ge,
    // Structured
    Mux,                     // [sel, a, b]
    CaseMux,                 // [sel, data_0, data_1, ...]
    CasezMux,                // [sel, value_0, wild_0, data_0, ...]
    ForFold { kind: ForFoldKind, trip_count: u32, chunk_width: u32 },
    Slice { hi: u32, lo: u32 },
    Concat,                  // variadic
    // Reductions (output is 1-bit)
    RedAnd, RedOr, RedXor,
    // Shifts
    Shl, Shr,                // [value, amount]
    Signed(SignedOp),
}

pub enum SignedOp { Resize, LessThan, ShiftRight, ShiftLeft, Add, Subtract, Multiply, Negate }
pub enum ForFoldKind { Xor, Or, And, Add }

pub enum ResetKind { None, Sync, Async }

pub enum FlopKind {
    ZeroDefault,             // D = 0   when no select fires
    QFeedback,               // D = Q   when no select fires
}

pub struct MuxArm {
    pub data: NodeId,
    pub sel:  NodeId,        // 1-bit in OneHot; not used for Encoded
}

pub enum FlopMux {
    None,                                         // M = 0 — no mux
    OneHot(Vec<MuxArm>),                          // M >= 2, one-hot select
    Encoded { sel: NodeId, data: Vec<NodeId> },   // M >= 2, encoded select
}

pub struct Flop {
    pub id:         FlopId,
    pub width:      u32,
    pub d:          Option<NodeId>,               // filled by drain
    pub q:          NodeId,                       // the FlopQ node
    pub reset_val:  u128,
    pub reset_kind: ResetKind,
    pub enable:     Option<NodeId>,               // one-bit capture condition
    pub kind:       FlopKind,
    pub mux:        FlopMux,                      // filled by drain
}
```

### Authored signed operations

Use `GateOp::Signed(SignedOp::Resize)` to resize one two's-complement
operand to the node's width. `SignedOp::LessThan` takes two same-width
operands and returns one bit. `SignedOp::ShiftRight` keeps the left
operand's width and reads the shift amount as unsigned. An amount equal
to or larger than the left width gives every output bit the sign bit.
`SignedOp::ShiftLeft` fills with zeros, including when the amount reaches
the operand width. Signed addition, subtraction and multiplication take
two operands at the result width. Negation takes one. Each arithmetic
operation retains the low bits at that width.

For example, resizing four-bit `4'h8` to five bits gives `5'h18`.
Shifting `4'h8` right by one gives `4'hc` with `SignedOp::ShiftRight`
and `4'h4` with `GateOp::Shr`. Both results are bit vectors that can enter
an ordinary unsigned gate. The validator rejects zero-width signed gates,
bad arity and mismatched operand widths. The emitter applies explicit
casts, including a symbolic size when the result uses a width parameter.

For example, negating the four-bit minimum value `4'sh8` produces
`4'h8`. Inline negation uses a signed local wire and returns an unsigned
view of its result bits. Projected function and task bodies apply
`$signed` to the formal operands. A constant read directly as a signed
operand emits a signed literal, so widening `4'shf` gives `5'h1f`.

The gate and whole-module proofs evaluate signed operators with the same
bounded bit-vector calculations. Each signed operation has a distinct
structural identity and appears by name in metrics and introspection.
The `signed_arithmetic_prob` setting enables these operations in random
DUT construction. [Signed scalar operations](knobs.md#signed-scalar-operations)

### Guarded unsigned arithmetic contract

Use `GateOp::Guarded(GuardedOp::Divide)` for division and
`GateOp::Guarded(GuardedOp::Remainder)` for remainder. Each takes two
unsigned operands with the same positive width as the result. The
divisor expression
`candidate | W'(candidate == '0)` changes zero to one and preserves
other defined values. With a four-bit dividend of 13, a candidate
divisor of zero gives quotient 13 and remainder zero. A candidate of
four gives quotient three and remainder one.

The inline, function and task emitters use the same guard, including the
module's width parameter when the gate is parameterized. Bounded gate
and module proofs use the same divisor semantics. Metrics and IR
analysis name the operations `guarded_div` and `guarded_rem`.

`GateOp::Power(PowerExponent::Square)` and
`GateOp::Power(PowerExponent::Cube)` take one base and keep the low bits
at the base width, from one to eight bits. For a four-bit base of five,
the square is `4'h9` and the cube is `4'hd`. The emitter evaluates
each table entry with `**` during elaboration. Gates with the same width
and exponent share one table, and the base selects the runtime result.
A symbolic width uses the same table rule. Its legal override range
ends at eight bits or below. Metrics and IR analysis name these gates
`square` and `cube`.

Concrete table widths can be declared in an accompanying package with
`--package-power-widths`. The module uses the qualified width to compute
its entry count as `1 << package_name::WIDTH_n`. The table indexing and
power expressions retain their original widths.

Both Yosys synthesis plans map the four- and eight-bit reference with
these tables. The four-bit netlists have also passed equivalence
against the RTL. The authored reference can be simulated independently
of the generator with Icarus Verilog.

<!-- book-test: skip — runs the authored fixture with Icarus Verilog -->
```bash
mkdir -p .cache/scratch
out=$(mktemp -d .cache/scratch/guarded-contract-XXXXXX)
export TMPDIR="$PWD/$out"
iverilog -g2012 -DANVIL_GUARDED_ARITHMETIC_TEST -s guarded_arithmetic_contract_tb \
  -o "$out/reference.vvp" tests/fixtures/guarded_arithmetic_contract.sv
vvp "$out/reference.vvp"
```

`guarded_arithmetic_prob` enables these forms during ordinary scalar DUT
construction. [Guarded arithmetic operations](knobs.md#guarded-arithmetic-operations)

[IEEE 1800-2023 §§11.4.3 and 11.6.1](https://standards.ieee.org/ieee/1800/7743/)

### Extended logic contracts

`GateOp::Logic` carries eight operations. All operands and results have
positive widths. Assignments, functions and tasks share the expression
renderer.

| Gate kind | Operands | Result |
| --- | --- | --- |
| `logical_and`, `logical_or` | Two vectors, possibly of different widths | One bit from `&&` or `\|\|` applied to the reduction OR of each vector |
| `red_nand`, `red_nor`, `red_xnor` | One vector | One bit from `~&`, `~\|` or `^~` |
| `xnor` | Two vectors of equal width | A vector of that width from `~^` |
| `case_eq`, `case_neq` | Two vectors of equal width | One bit from `===` or `!==` |

For `a = 4'b1000` and `b = 3'b010`, `(|a) && (|b)` is `1'b1`.
For `a = 4'b0x00`, reduction OR is `1'bx`. A defined one elsewhere
in the vector makes that reduction `1'b1`.

Case comparisons compare every state, including X and Z, and always
return a defined bit. `2'bx0 === 2'bx0` returns `1'b1`, and
`2'bx0 !== 2'bz0` returns `1'b1`. On binary inputs they have the same
truth tables as `==` and `!=`. The bounded IR evaluators and the ordinary
stimulus use binary values. Generated case comparisons exercise HDL
operator handling, and four-state tests can drive X and Z at the ports.

An Icarus check reused the eight expression forms from the seed 42 RTL
and drove all 4,096 pairs of three-bit four-state operands. Replacing
`===` with `==` failed at `000` and `00x`. Testing just the least
significant bits in `&&` failed at `001` and `010`.

[IEEE 1800-2017 §§11.4.5, 11.4.7–11.4.9](https://fpga.mit.edu/6205/_static/F25/documentation/1800-2017.pdf#page=265)

### Bit query contracts

`GateOp::BitQuery` takes one positive-width operand. A population
count uses the number of bits needed to represent the operand width
as its result width. An eight-bit operand therefore returns four
bits and can represent the count eight. The one-hot predicates
each return one bit.

The bounded IR evaluators count binary ones. The emitted SystemVerilog
functions count bits equal to `1'b1`. For example, `3'bx1z`
has population one, so both predicates return true. A vector
containing only X and Z has population zero, so `$onehot0` is true.

[Combinational bit queries](knobs.md#combinational-bit-queries)

### Flop domains and enables

The emitter groups caller-built flops by clock domain and reset kind. The
table uses the default active-low reset input, `rst_n`.

| Reset kind | `always_ff` event | Behavior |
| --- | --- | --- |
| `Async` | `posedge clk or negedge rst_n` | Reset when `rst_n` falls, and check reset on each rising clock edge. |
| `Sync` | `posedge clk` | Check `rst_n` on the rising clock edge. |
| `None` | `posedge clk` | Apply the data update on each rising clock edge. |

`Flop::enable` can point to any one-bit node in the module. When it
is `None`, the flop captures D on each active edge outside reset.
With an enable, the flop captures D when the condition is 1 and
holds Q when it is 0 or unknown. The declared reset has priority.
For example, `enable: Some(en_node)` emits `if (en) flop_0 <= d;`
when those nodes have signal names `en` and `d`.

To declare an active-high reset, insert its `PortId` into
`Module.active_high_reset_ports`. Declare the reset as `Module.reset` for
the implicit domain or use the existing `ClockDomain.rst_n` field for an
explicit domain. The input name is independent of the declaration. For
example, a port named `reset` declared active-high emits
`always_ff @(posedge clk or posedge reset)` and `if (reset)` for an
asynchronous flop. A synchronous flop uses `posedge clk` and the same
condition. FSMs use the polarity of `Module.reset` for their state register.

To declare a falling-edge clock, insert the clock's `PortId` into
`Module.falling_edge_clock_ports`. The ID must be the primary `Module.clock`
or a declared `ClockDomain.clk`. An asynchronous flop in that domain can
emit `always_ff @(negedge clk or negedge rst_n)` with the default reset.
FSMs and memories use the declared edge of `Module.clock`.

A module with only resetless flops can set `Module.clock` and leave
`Module.reset` unset when it uses one implicit domain. The RTL leaves these
flops uninitialized. A four-state simulator reads `x` until the active edge
captures a defined D value. If D still depends on unknown state, the clock
edge can leave Q unknown.

Run `anvil::ir::validate::validate` on a caller-built module before emission.
It checks each flop's domain index and requires a one-bit clock input for
that domain. `Async` and `Sync` flops also require a one-bit reset input.
Each active-high declaration must name a declared one-bit reset input.
Each falling-edge declaration must name a declared one-bit clock input.
Each enable must reference an existing one-bit node.
`validate_design` applies the same checks to each module in a hierarchy.

For contributors, `python3 scripts/validator_rule_coverage.py` lists the
places where these validators reject a module or a design. The inventory
includes checks in their local helpers. Each row points to the exact
source location used by the library test-coverage review.
The isolated calibration runs those library tests against selected
single-return guards and records which tests actually reach them.
The initial witness replay detected all 41 guards it exercised. The
casez constant-pattern check had only a valid fixture at the time.
Two direct rejection tests now replace the pattern and wildcard
operands independently and assert the validator's error for each.
Both tests detect the disabled check in an isolated control, and the
valid fixture passes with the check enabled or disabled.

Direct tests also cover the branches that establish node or port
bindings, return a required value, or terminate a cycle check. For
example, a memory read referring to an undeclared memory reports
`DanglingMemRead`, and a missing FSM selector reports `UndefinedFsmSel`.

### Instances and designs

The hierarchy slice is intentionally narrow, but it is no longer just
placeholder structure:

- `Design` is real, not aspirational.
- `Module.instances` and `Node::InstanceOutput` are real parent-side
  IR surfaces.
- Parent modules now build parent-side composition layers over child
  `InstanceOutput` leaves, combinational by default and optionally
  stateful when `hierarchy_parent_flop_prob` is requested.
- The generator supports both the legacy exact depth-1 wrapper lane and
  the bounded recursive hierarchy lane, with library/on-demand child
  sourcing, sibling-routed child-input bindings, parent-composed
  child-input cones, parent-cone helper instances for parent-composed
  child-input cones, direct sibling routes, direct registered
  sibling-route D sources, registered child-input D cones, and
  parent-output cones, including helper sources routed through
  parent-local state for parent outputs and unregistered
  parent-composed child-input logic,
  explicit per-parent helper budgeting, and optional local parent flops.

The remaining open hierarchy work is richer parent-local behavior
beyond the landed state/helper surfaces: helper placement beyond the
current parent-composed child-input / stateful parent-composed
child-input / direct sibling / direct registered sibling / registered
D-cone / parent-output / stateful parent-output seams, broader registered
hierarchy routing, and
hierarchy-aware identity/factorization.

## Node construction: `intern_gate` / `intern_constant`

All `Node::Gate` and `Node::Constant` creation in the generator
goes through two methods on `Module`:

```rust,ignore
impl Module {
    pub fn intern_gate(
        &mut self,
        op: GateOp,
        operands: Vec<NodeId>,
        width: u32,
        deps: DepSet,
    ) -> (NodeId, /* is_new: */ bool);

    pub fn intern_constant(
        &mut self,
        width: u32,
        value: u128,
    ) -> (NodeId, /* is_new: */ bool);
}
```

### CSE semantics (Rule 21, bottom of the ladder)

- The pair `(op, operands, width)` is the **gate AST key**.
  The pair `(width, value)` is the **constant AST key**.
- Each key maintains a `Vec<NodeId>` of instances already
  created. On call:
  - If `vec.len() < max_ast_instances`: create a new
    `Node::Gate` / `Node::Constant`, append its `NodeId` to the
    vector, return `(node_id, true)`.
  - Otherwise: return `(*vec.last(), false)` — route the caller
    to the most-recently-created existing instance.
- Default `max_ast_instances = 1` → strict CSE (one AST = one
  node). Higher values permit bounded duplication;
  `u32::MAX` disables dedup.
- Callers that also maintain a `SignalPool` must call
  `pool.add(node_id, width, deps)` only when `is_new` is true.

Why the dedup tables live on `Module`: they are the authoritative
record of what ASTs exist. A bare `Vec<Node>` can have two
structurally-identical entries; with the tables, CSE is
structurally enforced and observable (via metrics —
`max_gate_ast_multiplicity`, `max_constant_ast_multiplicity`).

### The full intern pipeline (Rule 21c)

CSE is the bottom of the factorization ladder. The coarse switch
above it is `identity_mode`: at `Relaxed`, the effective level is
forced to `None` and every call allocates a fresh node; at
`NodeId`, the full-factorization doctrine is selected and
`intern_gate` runs the current-build ladder below before the
dedup-table lookup so syntactically-different-but-semantically-
equivalent expressions land on the same CSE key. Lower rungs are
implementation/debug settings inside that doctrine, not a different
meaning of `NodeId`:

1. **Associative flattening** (`>= Associative`): splice
   same-op operands, normalise per-op semantics.
2. **Commutative sort** (`>= Commutative`): sort operands of
   `And`/`Or`/`Xor`/`Add`/`Mul` by `NodeId`.
3. **Constant folding** (`>= ConstantFold`): drop identity
   operands (`x + 0`, `x * 1`, `x & all_ones`, …), substitute
   absorbing constants, with dead gate operands later cleaned up by
   compaction.
4. **Peephole rewrites** (`>= Peephole`): local identities —
   `Not(Not(x))`, `Not(cmp) → inverted cmp`, constant-selector
   `Mux`, unsigned comparison-boundary tautologies, all-constant
   evaluation for comparisons / `Not` / `Slice` / reductions,
   full-width `Slice`, single-operand `Concat`.
5. **Level-None bypass**: at `FactorizationLevel::None`, skip
   every layer above and append a fresh node (diagnostic/stress mode
   inside the `node-id` matrix, not the doctrinal meaning of
   `NodeId` identity).
6. **AST-cap + CSE dedup**: described just above.

Post-construction sharing has two additional steps outside
`intern_gate`: at effective level `e-graph`, finalisation may merge
small-support combinational cones proven equivalent over the same
canonical leaf endpoints, with shallow 12-endpoint-bit truth-table
proofs admitted only inside the current node/work budget, and may fold
a proven gate to an existing endpoint or constant when irrelevant
helper endpoints cancel out; after every flop's `d` exists,
finalisation may also merge flops by emitted-state meaning under
`identity_mode = node-id` with effective level `>= cse`.

Each layer except the bypass can short-circuit the call to a
pre-existing or synthesised node, in which case `is_new` is
`false` or reflects `intern_constant`'s result for synthesised
constants.

The full layer-by-layer narrative with per-rule tables and
orphan-safety reasoning lives in
[The Factorization Pipeline](factorization.md). Rule 21c in
[Structural Rules](structural-rules.md#21c--identity-mode--factorization-level-user-controllable-dial)
is the formal rule catalogue.

### Orphan safety: the compaction pass

Layers 1, 3, and 4 can leave gates unreferenced. Rule 18
(zero orphan gates) is restored at module finalisation by
`crate::ir::compact::compact_node_ids`. The reachability walk starts from
output drives, instance bindings, retained memory inputs and FSM selectors.
Every live consumer of a flop also keeps its update inputs alive. The pass
rewrites the retained nodes and their references to the new dense IDs.
Without this pass, layers 1/3/4 would have to suppress any
rewrite that orphans an intermediate gate; with it, they fire
freely.

### Snapshot contract

`build_cone_with_retry` rewinds `nodes`, `flops`, pool, and
worklist on empty-dep-root retries. It **must** also restore
`gate_instances` and `const_instances` — otherwise stale keys
point at now-truncated `NodeId`s, and a subsequent intern call
returns a different node than the key promises. This is a
load-bearing invariant.

## Why a flat `Vec<Node>`

`Module.nodes` is a simple `Vec<Node>` indexed by `NodeId: u32`. This
serves two purposes simultaneously:

1. **Arena semantics** — many `NodeId` references can point at the same
   node, enabling cheap DAG sharing (a wire computed once, consumed
   many times). A naïve tree `Box<Node>` representation would force
   copies for fanout.
2. **Serde-friendly** — the IR serializes to JSON one-shot without
   dealing with arena rehydration.

Indices are stable for the lifetime of a `Module` because we only ever
push, never remove. The bounded retry in `build_cone_with_retry`
rewinds by `Vec::truncate`, which is safe because no other code holds
`NodeId`s referring to the rewound region.

## Dependency sets

```rust,ignore
pub struct DepSet(BTreeSet<u32>);
```

Indexed by primary-input `PortId` (plus virtual ids for flops, tagged
with the high bit set to live in a disjoint numeric space).

Every `Node::Gate` caches its `DepSet` at construction time. The cache
keeps dependency propagation cheap through arbitrarily deep gate trees
and can retain dependencies from operands removed by rewrites.

`FlopQ` is treated as a virtual dep source — its deps are
`{virtual_id(flop)}`. For the *current* combinational cone's
non-triviality, a flop-Q reference contributes one dep; the flop's
D-cone enforces its own non-triviality separately when drained.

## Invariants

Generator constructors preserve the invariants below as they build the IR.
The validator checks the finished IR before emission.

In the generator:

1. `Gate.operands[i].width` matches the per-op rule (see
   `book/src/algorithm.md`).
2. The gate's dependency cache starts from the union of its operand dependencies.
3. Every `NodeId` referenced as an operand exists in `Module.nodes`.
4. Every `PortId` in `drives` is an output port.
5. Every drive-root `NodeId` exists in `Module.nodes`.
6. Each output port appears in `drives` exactly once.
7. Each `Flop::d` is filled before emission (worklist drained).
8. Each `Flop::q` points at a `Node::FlopQ` whose `flop` backref and
   `width` match the owning flop.
9. Every `Node::FlopQ` is the canonical `q` node of a real flop.
10. Each flop's `mux` matches its assembled D shape and only
    references live `NodeId`s.

In `validate.rs`:

- Gate operands and drive roots refer to existing nodes. Each declared
  output has exactly one drive. A missing drive and a duplicate connection
  report `DriveCount` with the affected port and its actual count.
- Caller-built outputs can be literals or constant expressions. For example,
  `2'h1` and `{1'b0, 1'b1}` both pass the same structural checks. The
  generator enforces its output non-triviality policy during finalization.
  [Non-Triviality and Dependency Tracking](non-triviality.md) describes that policy.
- `m.flops[idx].id == idx` for every dense flop-table slot.
- Flop D, Q and mux references point at existing nodes. The same rule
  checks the selector and data references in `FlopMux::Encoded`.
- Per-gate **arity**: each `GateOp` variant has a fixed or
  variadic-with-min operand count.
- Per-gate **output width**: `Eq`-family gates produce 1-bit;
  reductions also produce one bit. `Slice` takes one source, requires
  `hi >= lo`, and produces `hi - lo + 1` bits. `Concat` takes at least
  one source and produces the sum of its operand widths.
- Derived widths must fit `u32`. `Slice` checks the result and minimum
  source widths, `Concat` checks the operand-width sum, and `ForFold`
  checks the packed source width `trip_count * chunk_width`. Validation
  returns `GateWidthOverflow` when a derived width cannot fit.
- Per-gate **operand widths**: `Mux` takes one 1-bit selector and two
  arms at the output width; comparisons require equal operand widths;
  `Slice` source width must exceed `hi`; bitwise/arithmetic operands
  equal output width; etc.
- Dense instance ids inside each module.
- Every instance input binding points at a live node.
- Every `Node::InstanceOutput` points at a real local instance.
- At the design level: unique module names, real top module, complete
  child input bindings, valid child output exposures, width matches
  across bindings/exposures, and an acyclic module graph.
  The parent may leave a child output unconnected.

Violation of any of these is a generator bug. The constructors do
not panic; the validator rejects with a rich error variant (port,
flop field, node id, op, operand index, expected vs got widths).

## Emitter contract

The emitter now has two layers:

- `emit::to_sv(&Module)` for leaf-only modules, and
- `emit::to_sv_in_design(&Module, &Design)` /
  `emit::to_sv_design(&Design)` for hierarchy-aware emission.

It assumes all invariants hold. It does not validate. It does not
reject anything. If the IR/design is valid, the emitted SV is valid.

Name generation is deterministic and **typed per gate kind** (Rule 12):

- `clk`, `rst_n`, `rst` — the clock and the selected reset input on a
  sequential module or a wrapper that carries sequential state. A second
  domain uses `clk_b` and the selected reset name with `_b` appended.
- `i_0`, `i_1`, … — primary data inputs.
- `o_0`, `o_1`, … — primary outputs.
- `<gate_kind>_<N>` — internal gate wire. `<gate_kind>` is the
  lowercase `GateOp` name (`and`, `or`, `xor`, `not`, `add`,
  `sub`, `mul`, `eq`, `neq`, `lt`, `gt`, `le`, `ge`, `mux`,
  `slice`, `concat`, `red_and`, `red_or`, `red_xor`, `shl`,
  `shr`), and `<N>` counts per kind from 0 within the module.
- `flop_<id>` — flop register, indexed by `FlopId`.
- `instout_<instance>_<port>` — named wire for a child instance output
  inside a parent module.

An [instance array](hierarchy.md#instance-arrays) groups compatible
instances at emission time. The IR retains every logical instance ID,
driver, parameter binding, and output wire. Metrics and the HDL element
map use the same group iterator as the emitter.

When [gate primitives](synthesizability.md#bitwise-gate-primitives) are
enabled, eligible concrete bitwise gates drive the same wires with
scalar terminals. The gate's output width determines the number of
primitive lanes. The emitter and metrics share the same selection.

Each kind carries its own counter — `and_0`, `mux_0`, `slice_0`
coexist without collision. Per-kind counts are assigned by a
single walk of `m.nodes` at emission time (`build_names` in
`src/emit/sv.rs`); the walk's output is a pure function of
declaration order, which is a pure function of `(seed, knobs)`.

Deterministic names make diffs between seeds readable. The
`<gate_kind>_<N>` naming also makes the gate mix visible at a
glance — a module header full of `and_0…and_12; mux_0…mux_3;
flop_0…flop_9` tells you the shape of the logic without further
inspection.

### Elaboration of output assignments

`--output-generate-form if` uses named `if` and `else` generate arms.
`--output-generate-form case` uses a `case` generate with a `1'b1` arm
and a default arm. The module declares `ANVIL_OUTPUT_SELECT` as a local
constant. An even number of driven outputs selects the true arm, and an
odd number selects the other arm. The selected arm uses the original IR
drivers. The unselected arm assigns zero.

`--unbased-output-select` writes `'0` or `'1` in the same declaration.
The declared `logic` type fixes the fill width to one bit, preserving
the selector's value and the chosen arm.

For example, one driven output selects the default case arm.

```systemverilog
localparam logic ANVIL_OUTPUT_SELECT = 1'b0;
generate
    case (ANVIL_OUTPUT_SELECT)
        1'b1: begin : g_outputs_true
            assign result = '0;
        end
        default: begin : g_outputs_false
            assign result = result_node;
        end
    endcase
endgenerate
```

Both forms apply to leaf and hierarchical DUT modules. Connection bindings
and internal logic retain their module scope. The `direct` form drives
outputs at module scope. With `--bare-generate`, the `if` or `case`
appears directly in the module with the same named blocks and selector.

The example contributes one `num_emitted_output_generate_cases` to its
module metrics. An `if` form contributes one `num_emitted_output_generate_ifs`.
Modules with zero output drives contribute zero to both counters. See
[Emitted generate syntax](api-introspection.md#emitted-generate-syntax-schema-154).

At seed 42, both forms passed the same Icarus input vectors as their
direct controls for one-output and two-output flat modules and a
three-module design. Verilator lint and both Yosys synthesis plans passed
all six comparisons. Yosys proved each elaborated result equivalent to
its direct control.

## Extensions beyond the core scalar IR

The core IR is deliberately minimal — typed scalar vectors plus
flops, drawn from the synthesizable SV subset. Most of the
structural extensions once tracked here as roadmap goals have
since **landed**: Phase 5 parameterization, Phase 5b packed
aggregates, Phase 6 memories and FSMs, and the Phase 7–9 non-DUT
artifact lanes (oracle-backed micro-design, source-level
frontend/elaboration accept, and the multi-artifact umbrella).
The subsections below keep their original design rationale for the
record and tag each with its delivered phase. A few items remain
genuinely future or were deliberately not pursued, and are marked
inline.

### Parameters and generics (Phase 5)

**Delivered (Phase 5, 2026-05-17).** Modules can carry a width
`parameter` and be instantiated at multiple widths via `#(.W(v))`,
rules-first and downstream-clean. The original design sketch is
retained below; the "future work" caveat now refers only to
parameter-aware child selection and parameter-dependent parent
generation, which remain open-ended post-Phase-5 work.

The DUT IR declares one width parameter per parameterized module. A
child instance may supply one in-range value for that declaration.
Validation resolves that value before it checks the connections to
parameterized ports. An omitted override keeps the template widths.
The named and positional emitters consume the same resolved value.

The port declaration style is a rendering choice. Non-ANSI declarations
use the same symbolic or concrete widths and the same emitted port order.
Width parameter declarations can use `int`, inference from an untyped
decimal value, or signed 32-bit `logic`. The bound value and symbolic
width expressions use the same `ParamEnv` in all three forms.
[Width parameter types](knobs.md#width-parameter-types)

Goal: emit modules that take `parameter` declarations and are
reused at multiple widths / depths. Requires:

- A **width-expression language** in the IR. Today widths are
  `u32`; parameterised widths are arithmetic expressions over
  parameter symbols (`W`, `W+1`, `$clog2(N)`, `2*W-1`, …).
  Candidate: small expression-tree enum
  `WidthExpr::{Literal(u32), Param(ParamId), Add, Sub, Mul, Div,
  Clog2, Max, Min}`.
- A **parameter environment** per module describing the legal
  ranges for each parameter, plus a substitution pass at
  instantiation time that resolves `WidthExpr` → `u32`.
- **Emitter changes**: render parameter declarations in the
  module header and substitute symbolic widths in `logic [W-1:0]`
  where appropriate.
- **Prerequisite now satisfied in useful form:** Phase 4 hierarchy is
  live enough that parameters have a real place to attach
  (instantiation), across both the legacy depth-1 wrapper lane and the
  bounded recursive hierarchy lane. It is still not the full parameter
  story: parameter-aware child selection and parameter-dependent parent
  generation remain future work.

Value: stresses the parameter-resolution and elaboration code
paths in every downstream tool. Generator output becomes
reusable across widths.

Cost: significant. The width-expression language propagates
through every width check, every gate constructor, every
validator rule, and the emitter.

### Synthesizable aggregates

Aggregates split into four sub-questions with very different
economics. Recorded here so the decision trail survives future
sessions.

- **Packed `struct` / `union` / `array`** — syntactically
  distinct, semantically equivalent to a flat bit vector
  (synthesis treats them as concatenation with named
  field-access sugar). Adding them is **mostly an emitter-layer
  change**: declare a struct type, render field access as
  `.field` instead of `[hi:lo]`, keep the IR flat. No width-
  expression machinery required; no Phase-4 dependency. The
  primary value is **parser / elaboration coverage** in
  downstream tools, not new synthesis behavior. Cheap, standalone,
  can land early (roughly Phase-3-adjacent).

  **Delivered (Phase 5b, 2026-05-18).** This is implemented as the
  opt-in `aggregate_prob` knob (default `0.0` → byte-identical).
  When it fires, a non-instantiated module's contiguous
  same-direction *data* ports are folded into one packed-`struct`
  port via a post-construction `Module.aggregate_layout`
  annotation that the emitter renders as a `typedef struct packed`
  + a single aggregate port + boundary alias wires/assigns — the
  flat IR body, validators, CSE and the dedup signature are all
  untouched (a module and its projected twin dedup-collapse). The
  scaffold is scoped to non-instantiated modules and skips Phase 5
  parameterized modules; parent-side aggregate connections and the
  param/aggregate cross-product are recorded follow-on sub-slices.
  Closed against the `Phase4Hierarchy` matrix gate
  (`phase5b_packed_aggregate` scenario, downstream-clean — Verilator
  + both Yosys). See `book/src/knobs.md` `aggregate_prob`,
  `docs/tasks/PHASE-5B-AGGREGATES.md`, and the `ROADMAP.md` Phase 5b
  exit criteria.

  **Packed-array variant.** The opt-in `aggregate_array_prob` knob (default `0.0`
  → byte-identical) selects the `AggregateKind::ArrayPacked` projection
  for a **uniform-width** group: `typedef logic [N-1:0][W-1:0] <name>;`
  with positional `<port>[i]` boundary aliases, which is
  LRM-bit-equivalent to the field concatenation. It fires only when
  every projected group is internally same-width; a mixed-width group
  falls back to `struct packed`. This adds a second, distinct
  synthesizable aggregate surface (indexed packed array vs named packed
  struct) to stress parser/elaboration paths. Generated packed-array
  designs were proven downstream-clean with the matrix's exact
  invocations (Verilator `--lint-only --top-module` + Yosys
  `synth -noabc; check`). The projection keeps distinct ports as
  distinct fields in the packed value. See
  `book/src/knobs.md` `aggregate_array_prob` and
  `docs/tasks/AGGREGATE-ARRAY-PACKING.md`.

  [Direct packed-array ports](knobs.md#direct-packed-array-ports) put
  these same dimensions on the port declaration for elements wider
  than one bit. The indexed aliases and flat bit ordering apply to
  both spellings. Instantiated library children retain their flat
  interface after the hierarchy finalizes its bindings.

  [Packed output unions](knobs.md#packed-output-unions) overlay the
  signed and unsigned views of each output drive before the value
  reaches the port. Both members share the port width expression.
- **Unpacked arrays** — `logic [W-1:0] mem [0:D-1]` — are the
  **memory-inference pattern**. Stresses memory-inference
  heuristics in synthesizers (SRAM vs flops, single-port vs
  dual-port). **Delivered (Phase 6, 2026-05-18).** Implemented as a
  first-class `Memory` block in `Module.memories`. A `MemoryWritePort`
  holds the enable, address and data node IDs for one write port, plus its
  byte-enable source when present.
  `Memory::read_addresses` holds the read address IDs in port order.
  A registered `Node::MemRead` is an opaque leaf identified by its
  memory ID and read slot. Each retained memory keeps its port sources
  through compaction, including when its read output has no consumer.

  A simple-dual-port memory with an eight-bit word can bind one
  `MemoryWritePort { enable: we, address: waddr, data: wdata, byte_enable: None }` and
  set `read_addresses` to `vec![raddr]`. Its output leaf is
  `Node::MemRead { mem: 0, read_port: 0, width: 8 }` for memory zero.
  Validation checks the memory table slot, positive address and data
  widths, port count, read slot and each source width. A read leaf must
  have the memory's data width. A four-bit read node on this eight-bit
  memory reports `MemReadWidthMismatch`.
  An authored `MemKind::AsyncRead` uses the same port bindings and reads
  continuously from the selected address. Its write port uses the module
  clock. Validation follows local address dependencies so a continuous
  read cannot feed a cycle back into its address.
  Analysis counts the continuous word selection as one combinational step.
  It follows the address cone and retains the read's memory-state identity.

  For `MemKind::ByteWrite`, set `byte_enable: Some(mask)`. The word must
  contain at least two whole bytes, and the mask has one bit per byte.
  With a 16-bit word and mask `2'b01`, an enabled write updates bits
  `[7:0]` and preserves `[15:8]`. A disabled write preserves both bytes.
  A same-edge read of the written address returns the old word. The
  `memory_provenance` query exposes the mask's cone as `byte_enable_support`
  with target `mem:<id>.byte_en`.

  For `MemKind::TrueDualPort`, put A and B in `write_ports` and put those
  two ports' address node IDs in `read_addresses` in the same order. Each
  port reads from its own address on the module clock. Both reads sample
  the old word on that edge. When both ports write different addresses,
  both writes take effect. When both write address 3, the word at address
  3 takes B's data. The read slots have separate endpoint identities
  (`mem:0` and `mem:0.1` for memory zero), and `memory_provenance` reports
  B's address, write data and enable under `port_b`.

  Generate a memory with `--memory-prob 1`, then select its port timing
  with `--memory-form`. The default `legacy` selector chooses between
  `SinglePort` and `SimpleDualPort`. The explicit selectors are
  `async-read`, `byte-write` and `true-dual-port`. Yosys can infer these
  port layouts as `$mem_v2`. Each memory owns its stored words.

  The memory contents are not reset-defined; reset-all
  array templates are not used in this lane because Yosys lowers them to
  register lists with a warning instead of preserving warning-clean
  memory inference. The current template is proven downstream-clean
  against the
  `Phase4Hierarchy` matrix gate (`phase6_inferrable_memory`
  scenario — 219 scenarios / 876 designs, `coverage_gaps = []`,
  876/0 Verilator + both Yosys).

  See `book/src/knobs.md`
  `memory_prob`, `docs/tasks/PHASE-6-ADVANCED-MOTIFS.md`, and the
  `ROADMAP.md` Phase 6 entry. **Phase 6 is now done** (2026-05-20):
  the generated-encoding FSM motif also landed (first-class `Fsm`
  block + opaque `Node::FsmOut` + encoding-derived emitter + opt-in
  `fsm_prob`; binary / one-hot / gray encodings; Moore outputs;
  verified downstream-clean on the same `Phase4Hierarchy` gate —
  closing artifact `anvil-tool-matrix-phase6-fsm-p1`: 222
  scenarios / 888 designs, `coverage_gaps = []`, 888/0 Verilator
  + both Yosys, `saw_fsm_design = true`). Multi-clock promotion is
  available through `--multi-clock-prob` on eligible modules. It adds a
  second clock domain and a synchronizer for a one-bit flop-driven
  output. [Multi-clock and CDC](sequential.md#multi-clock-and-cdc)
- **Oracle-backed micro-design lane** — Phase 7, completed May 20, 2026.
  A separate top-level module `src/microdesign/`
  carries its own *source-level* IR (const-expr / parameter
  dependency DAG with a construction-time evaluator), `.sv`
  emitter (parameters held symbolic), JSON manifest emitter
  (resolved values + widths + generate-branch decisions +
  package constants), and parity comparator core
  (`ToolReport`/`Divergence` × 17 variants per axis ×
  direction / `FactCategory`/`ParityScope` /
  `compare_manifest_to_tool_report_in_scope`).

  The generator
  IS the oracle: every value is resolved once at construction
  time (one `ChaCha8` stream per seed) and shipped in the
  manifest while held symbolic in the `.sv`. A repo-owned
  parity gate (`tests/microdesign_parity.rs::parity_against_real_yosys_write_json`,
  `#[ignore]`-gated to keep the portable suite tool-less) drives
  the deterministic 5-seed corpus through yosys 0.64 `write_json`
  and asserts exact agreement on the yosys-supported categories
  (Seed/Top/Params/Widths/Generate; localparams + package
  constants are folded by yosys and remain visible only to a
  future microdesign-specific richer-AST extractor — recorded as
  a post-Phase-7 follow-up that does NOT retract closure). The
  DUT lane stays byte-identical by construction (microdesign
  is never invoked from the DUT generate path; default-off).
  See `docs/tasks/PHASE-7-ORACLE-MICRODESIGN.md` and the
  `ROADMAP.md` Phase 7 entry.
- **Source-level frontend / elaboration accept lane** —
  Phase 8, completed May 20, 2026. A separate
  top-level module `src/frontend/` carries its own
  *source-level* AST IR (`SourceUnit` → `Package` →
  `Module` → `ModuleItem` with `Instance` and
  `GenerateIf` arms; depth-1 instance tree sufficient
  to stress every elaboration axis the parity gate
  checks), a construction-time elaboration-evaluator
  (`elaborate(&mut SourceUnit)` resolves every
  `ParamDecl.value`/`ParamBinding.resolved`/
  `GenerateIf.taken` from a single `ConstExpr`
  evaluation — the builder IS the oracle), un-elaborated
  SV emitter (parameter ports / localparam definitions
  / instance bindings / generate predicates all
  kept symbolic), elaborated-facts JSON manifest
  (instance tree path → `child_module` → resolved
  bindings + per-label generate-branch decisions + per-
  package constants), and a hierarchy-aware parity
  comparator (`ToolReport`/`InstanceToolReport`/
  `Divergence` × 23 variants — extending Phase 7's set
  with `Instance{MissingInTool, MissingInManifest,
  ChildModuleMismatch, BindingMissingInTool,
  BindingMissingInManifest, BindingMismatch}` — keyed
  by `(inst_name, binding_name)` for order-independent
  hierarchy-aware compares).

  **Cross-tree reuse** of
  Phase 7's `ConstExpr`/`eval`/`expr_to_sv` at the
  expression layer keeps the full-factorization
  doctrine satisfied and carried Phase 7's hard-won
  `.2c.2b.1` non-negative-modulo-idiom fix forward for
  free — Phase 8's parity gate against real yosys 0.64
  came back clean on the **first** real-tool run
  (contrast with Phase 7's fix-and-retry).

  Repo-owned
  gate `tests/frontend_parity.rs::parity_against_real_yosys_hierarchy_write_json`
  (`#[ignore]`-gated, Phase-1 doctrine) drives the
  deterministic 5-seed corpus through `yosys
  hierarchy -top acc_<seed>; write_json` (deliberately
  NO `proc; opt` — the empirical probe confirmed it
  collapses empty-bodied child instances out of
  `.cells`) and asserts exact agreement on the
  yosys-supported categories
  (Seed/Top/TopParams/Instances/GenerateBranches; the
  load-bearing per-instance per-binding values are
  read from yosys's `.cells[<inst>].parameters`).

  Yosys folds top-level localparams and package constants. The optional
  `parity_against_real_verilator_json_frontend_ast` test in
  `tests/frontend_parity.rs` checks those facts using Verilator builds
  that support `--json-only`.
  That extractor reads top GPARAMs, top LPARAMs, package
  constants, specialized child-module GPARAMs reached
  through each top `CELL.modp`, and surviving
  `GENBLOCK` names.

  Its scope is `ParityScope::all()`,
  so it checks all 7 manifest categories:
  Seed/Top/PackageConstants/TopParams/TopLocalparams/
  Instances/GenerateBranches. The local gate is clean
  across the same 5 reproducibility seeds; artifacts land
  in `target/tmp/frontend-parity-signoff-verilator-json`
  (Cargo's `CARGO_TARGET_TMPDIR`, so it follows
  `CARGO_TARGET_DIR` if you override it).
  `slang` is not required for this path and was not present
  in the local tool environment. The DUT lane stays
  byte-identical by construction (`frontend` is never
  invoked from the DUT generate path; default-off). See
  `docs/tasks/PHASE-8-FRONTEND-ACCEPT.md`,
  `docs/tasks/SIGNOFF-SURFACE-EXPANSION.md`, and the
  `ROADMAP.md` Phase 8 entry.

  Optional real-tool parity gates:

  <!-- book-test: skip — requires external Yosys/Verilator and ignored cargo tests -->
  ```bash
  cargo test --test frontend_parity -- --ignored parity_against_real_yosys_hierarchy_write_json --nocapture
  cargo test --test frontend_parity -- --ignored parity_against_real_verilator_json_frontend_ast --nocapture
  ```
- **Multi-artifact umbrella selector** — Phase 9, completed May 20, 2026.
  The top-level module `src/umbrella/` carries the
  `ArtifactLane` trait (`name`/`validate_knobs`/
  `generate(seed)`/`check_plan`) + the `LaneArtifact`
  carrier. The carrier stores the top module name and an optional semantic
  manifest. `--out` uses the top module name for the filenames, including
  when the frontend lane emits child modules first. `CheckPlan` selects
  synthesis acceptance for the DUT lane and manifest parity for the
  micro-design and frontend lanes.

  Three lane impls — `DutLane`,
  `MicrodesignLane`, `FrontendLane` — wrap the existing
  three rules-first generators
  (`src/gen/`/`src/microdesign/`/`src/frontend/`)
  without modifying them; the explicit anti-goal from
  `.1` is preserved (the three lanes' generators stay
  decoupled; only their plumbing unifies).

  The `anvil`
  CLI gained a `--artifact <lane>` top-level flag with
  default `dut`; non-`dut` invocations dispatch via
  `Box<dyn ArtifactLane>` through the umbrella, while
  the default `--artifact dut` falls through to the
  historical code path UNCHANGED via an early-return
  guard at the top of `fn main`. The load-bearing
  byte-identical default-`dut` contract is enforced from
  `.2a` forward by
  `dut_lane_is_byte_identical_to_direct_generator_path`
  AND verified end-to-end at `.2c` by
  `tests/book_examples::every_runnable_book_bash_block_succeeds`
  passing 3/3 in 80s AFTER the CLI change. See
  `docs/tasks/PHASE-9-MULTI-ARTIFACT-UMBRELLA.md` and the
  `ROADMAP.md` Phase 9 entry. **All 9 numbered roadmap
  phases now delivered.**
- **Unpacked `struct` / `union` for datapath** — mostly
  non-synthesizable (tool-dependent). Not pursued.
- **Enums** — synthesizable but thin; they are typed constant
  sets with no distinct stress value beyond what constants
  already provide. Deprioritised.

### Blocks as first-class IR nodes

Not a data-type question but an organisational one: today every
"block" (comb mux, priority encoder, flop-with-mux) lowers to
`Node::Gate` / `Flop` at construction time, flattening into one
namespace. When blocks become first-class, the IR gains either a
`Node::Block { kind, instance_id, ports, internal_ids }` variant
or a scoped sub-module representation. Two emission modes must
both be supported (see session feedback memory):

- **Hierarchical** — block is its own `Module`, parent emits
  `block_kind u_<tag> (...)` with a port map.
- **Flatten with instance-tagged mangling** — internals inlined
  into the parent, names of the form
  `<block-type>_<block-ID>_<signalname>` to preserve identity
  and avoid collisions. Unprefixed flatten is forbidden.

The block-type abbreviation must not collide with any gate-kind
name (trivially true for multi-word names like `priority_encoder`,
`comb_mux`; a lint check goes into the block-kind registry when
the feature lands).

These three extensions are orthogonal. Parameters require
Phase 4 (hierarchy); packed aggregates and the block-emission
modes can land independently. Order is a scheduling decision,
not a technical one.

## Provenance

<!--provenance-->
- Run records and older evidence: decision `0030`.
- Packed arrays: `AGGREGATE-ARRAY-PACKING`.
- Micro-design, frontend and umbrella lanes: `PHASE-7-ORACLE-MICRODESIGN`, `PHASE-8-FRONTEND-ACCEPT` and `PHASE-9-MULTI-ARTIFACT-UMBRELLA`.
- Verilator frontend parity and artifact naming: `SIGNOFF-SURFACE-EXPANSION.2` and `LANE-OUT-FILENAME.1`.
<!--/provenance-->
