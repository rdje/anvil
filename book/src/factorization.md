# The Factorization Pipeline

Every gate that enters an anvil module passes through a single
chokepoint: `Module::intern_gate` in `src/ir/types.rs`. This
chapter walks through that pipeline layer by layer. It's aimed
at the reader who wants to know what *exactly* happens between
"build_cone picks an Add" and "a `Node::Gate` shows up in
`m.nodes`".

For the formal rule catalogue (which layer owns which rule), see
[Rule 21c in Structural Rules](structural-rules.md#21c--identity-mode--factorization-level-user-controllable-dial).
This chapter is the narrative complement.

## Why factorize?

The doctrinal anchor is the user's "full factorization" rule:
**`NodeId` is the identity of an expression.** Two expressions
that are the same in the mathematical or logical sense should
share one `NodeId`; different expressions should have different
`NodeId`s.

The perfect version of this is the e-graph problem — proving
semantic equivalence of arbitrary RTL trees — which nobody has
solved completely. So anvil climbs a ladder of approximations.
Each rung catches a specific class of "same expression, different
syntax" cases and collapses them to a shared `NodeId`. For
combinational nodes that mostly happens at intern time. There is now
one bounded post-construction combinational pass at the live `e-graph`
rung, and one conservative post-drain state pass: once the full cones
exist, endpoint-preserving proofs over the current normalized IR can be
merged.

Why mostly at intern time and not as a post-pass? Three reasons:

1. **Rule-based generation** doctrine — we never materialise a
   gate and then filter it out, because the construction-time
   rule IS the statement. A post-hoc filter can be bypassed; a
   construction-time rule defines the IR.
2. **Reproducibility** — intern-time rewrites are deterministic
   in the seed: the same input RNG path produces the same
   factorized output. Post-hoc passes that work over `m.nodes`
   would need their own determinism story.
3. **Some proofs need the finished cone** — a flop's identity is not
   fully knowable when `build_flop_leaf` allocates its Q, and bounded
   semantic proof of a gate cone only makes sense once the whole cone
   exists. So the strongest live sharing rules necessarily run after
   construction for those cases.

## The ladder

`IdentityMode` + `FactorizationLevel` in `src/config.rs`:

```text
identity_mode: node-id | relaxed
```

`node-id` (default) means `NodeId` is expression identity, which
implies full factorization by definition. `relaxed` is the coarse
off-switch: it is the only intentional mode where equivalent
expressions may keep different `NodeId`s, and the ladder is forced to
`none` regardless of the requested rung.

Within `identity_mode = node-id`, the ladder is:

```text
none → cse → operand-unique → commutative → associative →
constant-fold → peephole → e-graph (default)
```

Each level implies all lower ones. Default is `e-graph` — the
theoretical ceiling. `effective()` walks down from the requested
level and returns the highest layer that is actually implemented
in the current build. Today that's the bounded live `e-graph`
fragment: `e-graph` activates everything currently live plus every
future layer for free.

Interpretation note: this ladder does **not** redefine what
`identity_mode = node-id` means. It is the current build's
implementation/proof-depth dial inside the full-factorization
doctrine. In other words, `none`, `cse`, `operand-unique`, and the
higher rungs are staged approximations and stress/debug settings, not
alternate meanings of `NodeId` identity.

Selection via `--identity-mode`, `--factorization-level`, the
convenience aliases `--full-factorization` /
`--no-full-factorization`, or `Config::{identity_mode,
factorization_level}` in a config file.

## Pipeline, in execution order

When `intern_gate(op, operands, width, deps)` is called, the
following runs in sequence. Each step is gated on
`self.effective_factorization_level() >= <LayerThreshold>`.

### 1. Associative flattening (`>= Associative`)

[`Module::flatten_associative`] splices operand trees:
`Add(a, Add(b, c))` becomes `Add(a, b, c)` with the inner `Add`
left unreferenced.

Per-op semantic normalisation runs after the splice, because
splicing can create operand-list shapes that pre-splicing rules
would never have allowed:

- `And` / `Or`: deduplicate (idempotent — `a & a = a`, `a | a = a`).
- `Xor`: pair-cancel (self-inverse — `a ^ a = 0`). Count each
  operand's occurrences, drop even-count operands entirely, keep
  one copy of each odd-count operand.
- `Add` / `Mul`: **skip** the flatten entirely when it would
  produce duplicates under strict `operand_duplication_rate`.
  Dropping duplicates would silently change semantics
  (`x + x = 2x`, `x * x = x²`), so we preserve the nested shape
  instead.

Short-circuits:
- 0 operands remain (only reachable for `Xor`-all-cancel) →
  return the zero constant.
- 1 operand remains → return that operand's `NodeId` directly.
- ≥ 2 operands → rewrite the operand list in place; the caller
  proceeds through subsequent layers.

Runs BEFORE commutative sort so the flattened list is what gets
sorted.

### 2. Commutative sort (`>= Commutative`)

For `And`/`Or`/`Xor`/`Add`/`Mul`, operands are sorted
ascending by `NodeId`. This collapses
`Add(a, b)` and `Add(b, a)` into the same canonical form
(Rule 21b).

### 3. Constant folding (`>= ConstantFold`)

[`Module::fold_constants`] applies algebraic identities and evaluates supported
all-constant expressions at intern time.

**Associative ops (`And`/`Or`/`Xor`/`Add`/`Mul`):**

| Op    | All-const evaluation                | Identity drop   | Absorbing                              |
|-------|-------------------------------------|-----------------|----------------------------------------|
| `And` | bitwise AND over values             | drop `all_ones` | `0`                                    |
| `Or`  | bitwise OR over values              | drop `0`        | `all_ones`                             |
| `Xor` | bitwise XOR over values             | drop `0`        | —                                      |
| `Add` | sum mod 2^width                     | drop `0`        | —                                      |
| `Mul` | product mod 2^width                 | drop `1`        | `0`                                    |

All-const evaluation supersedes the absorbing and identity-drop
paths for the all-const subcase — e.g. `Add(3, 5)` folds to 8
directly without going through identity-drop. Mixed operand
lists (one constant + one primary input, say) reach the
identity-drop / absorbing paths.

**Non-commutative 2-arity ops:**

| Op    | All-const evaluation                             | Rhs-zero identity |
|-------|--------------------------------------------------|-------------------|
| `Sub` | `(lhs - rhs) mod 2^width`                        | `a - 0 → a`       |
| `Shl` | `(lhs << rhs) mod 2^width` (over-shift → 0)      | `a << 0 → a`      |
| `Shr` | `lhs >> rhs` (over-shift → 0)                    | `a >> 0 → a`      |

ANVIL stores a constant's payload in an unsigned 128-bit integer, even
when the RTL signal is wider. The literal is zero-extended to the
signal width. For example, `256'h1 << 8'd128` remains a shift because its
result sets bit 128. A logical right shift of the literal `256'h1` by
128 bits folds to zero. A right shift of a wide **signal** can bring its
high bits into the result, so the 128-bit interval analysis keeps it
outside the proof.

A wide sum, product, or difference stays in the RTL if its result cannot
fit in the constant payload. For example, `256'h0 - 256'h1` sets all 256
bits. The same rule applies during the later pass that combines constants
after rewiring. For mixed bitwise gates, an all-ones literal can serve as
an identity or absorbing operand only when it covers the entire signal.
The low 128 ones of a 256-bit mask still clear the upper half in an AND.

**Absorbing and orphan safety:** turning the whole expression into a
constant can orphan `Node::Gate` operands, but module finalisation now
runs `compact_node_ids`, so those dead gates are removed before
emission. That makes mixed dynamic absorbing (`x & 0`, `x | all_ones`,
`x * 0`) safe again.

Non-commutative ops fold only the rhs-constant case for the
identity shortcut. `a - 0` is `a`, but `0 - a` isn't — we don't
silently rewrite it. All-const evaluation doesn't have this
restriction because both operands are known constants.

### 4. Peephole rewrites (`>= Peephole`)

[`Module::apply_peephole`] applies local identities keyed on the
outer operator. The current catalogue:

**For `Not` (1 operand):**
- `Not(c) → ~c & mask(width)` when the width fits the literal payload.
  Complementing a wider literal sets its upper bits, so the gate stays.
- `Not(Not(x)) → x` — involutive collapse. Inner `Not` may be
  orphaned.
- `Not(Eq(a, b)) → Neq(a, b)` and symmetric flips for
  `Neq`/`Lt`/`Gt`/`Le`/`Ge` — cross-gate comparison inversion.
  The inner comparison gate may be orphaned; the inverted
  comparison is interned through the full pipeline so it picks
  up CSE, constant folding, etc.

**For comparison ops `Eq`/`Neq`/`Lt`/`Gt`/`Le`/`Ge`:**
- All-constant evaluation: if both operands are same-width
  constants, return a 1-bit constant with the evaluated
  boolean.
- Unsigned boundary tautologies:
  - `x < 0 → 0`, `x >= 0 → 1`
  - `x <= all_ones → 1`, `x > all_ones → 0`
  - `0 > x → 0`, `0 <= x → 1`
  - `all_ones < x → 0`, `all_ones >= x → 1`

**For `Mux(sel, a, b)` (3 operands):**
- Constant selector: `Mux(0, a, b) → b`, `Mux(1, a, b) → a`.

**For `Slice { hi, lo }` (1 operand):**
- Full-width slice (`lo == 0`, `hi + 1 == src_width`) → src.
- Constant operand: `(c >> lo) & mask(hi - lo + 1)`.

**For `Concat` (1 or more operands):**
- Single-operand with matching width → that operand.
- All-constant bit assembly: every operand is a constant →
  pack MSB-first into one output constant (matches SV emit
  convention, `{c1, c2, c3}` places `c1` in the high bits).
  The operand widths must sum to the gate width and the result must fit
  the literal payload. For example, `{1'b1, 128'h0}` stays as a
  concatenation.

**For reductions `RedAnd`/`RedOr`/`RedXor` (1 operand):**
- Constant operand:
  - `RedAnd(c) → (c == all_ones(src_width)) as 1-bit`. A zero-extended
    literal wider than 128 bits always reduces to 0 under AND.
  - `RedOr(c) → (c != 0) as 1-bit`
  - `RedXor(c) → popcount(c) & 1` as 1-bit.

Every rule is an unambiguous local identity. Broader cross-gate
rewrites like `(a + b) - b → a` or `(a & b) | (a & ~b) → a`
require symbolic reasoning over the expression tree (the e-graph
problem) and aren't implemented here.

### 5. Level-None bypass (`== None`)

A deliberate escape hatch: at `FactorizationLevel::None`, every
`intern_gate` / `intern_constant` call creates a fresh `NodeId`,
no dedup, no CSE, no fold. Useful for stress-testing downstream
CSE in consumer tools — does Yosys produce the same gate count
whether anvil hands it a factorized tree or a fully-expanded one?

### 6. AST-cap + CSE dedup (`>= Cse`)

With the final operand list, look up `(op, operands, width)` in
`m.gate_instances`. The cap is `max_ast_instances` (default 1,
strict uniqueness). On cap hit, return the most recently created
instance (`is_new = false`). Otherwise append a new `Node::Gate`
and register it.

This is the oldest layer in the ladder — the one that implements
Rule 21 directly. Everything above it exists to make sure
syntactically-different-but-semantically-equivalent expressions
both land on the same dedup key.

### 7. Post-construction bounded semantic gate merge (`identity_mode = node-id`, effective `>= EGraph`)

After every output cone and flop D-cone exists,
[`crate::ir::compact::merge_equivalent_gates`] walks the gate arena and
builds an endpoint-preserving proof for each combinational cone:

- same `width`
- same canonical leaf endpoints (`PrimaryInput`s / `FlopQ`s)
- same proof of functionality over those endpoints

The proof is structural over the normalized IR by default. For
small-support cones, ANVIL also computes a bounded semantic proof by
enumerating every endpoint assignment and keying the cone by its truth
table. Every node in an enumerated cone must fit within 128 bits.
After enumeration, functionally-unused endpoints are removed
from the proof. That means a syntactic helper variable that provably
cancels out does not keep the expression artificially distinct.

If two gates match, later users are rewired to the canonical gate and
compaction removes the dead duplicate subtree. The canonical node does
not have to be another gate: if a gate is proven equal to an already-
existing endpoint or constant, it is rewired to that node directly.

Example:

```systemverilog
assign y = a & (b | ~b);
```

The bounded semantic proof enumerates `a` and `b`, observes that `b`
does not affect the output, reduces the proof to endpoint `a`, and
rewires `y` to the existing `a` node at the `e-graph` rung. No new
user knob is required: this is part of
`--identity-mode node-id --factorization-level e-graph`.

The endpoint list is part of the identity, not just an implementation
detail. A cone shaped like `a & (b | !b)` and another shaped like
`c & (d | !d)` both reduce away their helper endpoints, but they still
reduce to different canonical roots: the first rewires to `a`, the
second to `c`. They do not merge with each other merely because the
local shape or local truth table looks the same.

This is the first live `e-graph` fragment. It is intentionally bounded:
full semantic equivalence across arbitrary-width cones is still future
work. The current merge proof can enumerate up to **12 canonical
endpoint-support bits**, but only while the cone stays shallow enough
to fit the work budget. Concretely, merge proofs require:

- output width no wider than 128 bits;
- canonical endpoint support no wider than 12 bits;
- at most 128 unique nodes in the candidate cone; and
- `assignment_count * cone_node_count <= 131072`.

That last rule is why a tiny 12-bit cone can be proven, while a larger
12-bit cone falls back to the structural proof path instead of turning
module finalisation into an expensive truth-table evaluator. This is a
capability boundary, not a user knob: wider or deeper cones may still
share by structural/normalised identity, but they are not semantically
truth-table-proven by this bounded fragment.

The settled-graph exact-value cleanup that feeds these remaps is also
allowed to reason through narrow `Slice` results even when the source
cone exceeds the small finite-set engine's direct domain but fits the
128-bit proof representation. For a known source, it selects the
requested bits once. With an unknown source, it keeps every value of
the slice width possible. For example, `data[31]` on a 32-bit primary
input can be either 0 or 1, so a comparison of that bit to zero stays
dynamic. The general exact-value fallback is stricter than the merge proof: output
width up to 8 bits, no more than 3 canonical endpoints, endpoint
support up to 12 bits, at most 64 cone nodes, and
`assignment_count * cone_node_count <= 65536`.

The cleanup proof can count the bits a cone reads from a primary input.
An input declared as `logic [28:0] data` contributes four support bits
to a cone that only reads `data[3:0]`. A cone that also reads
`data[28]` needs the full 29-bit prefix and exceeds the support limit.
Every non-slice read also needs the full width. This affects the proof
assignments. Port declarations and output repair follow the usual
finalization rules.

After mixed-constant folding on the settled graph, the default mux policy checks
for two literal data operands with the same width and value. For example,
`sel ? 8'h9c : 8'h9c` becomes `8'h9c`, including when `sel` is X or Z.
This check reads the two literals directly, so the selector cone size
and the general proof limits do not affect it. A positive mux duplication
rate leaves these cases available for stress testing.

When that check folds a mux, ANVIL runs bounded exact cleanup again
before checking the output roots. A zero mux result can make a
replication constant, and an AND that reads the replication can also
fold. The extra pass uses the same proof limits and normalizes any
operand remaps before finalization continues.

Later remap-producing passes can themselves create fresh legal
associative opportunities by changing which already-built node an
operand points at. For example, semantic gate merge or a constant-
selector mux rewrite can turn an outer `Add` operand into another
same-width `Add` even though the intern-time Associative layer had
already normalized the original shape. ANVIL therefore re-runs a
settled-graph associative normalization pass
(`flatten_posthoc_associative_gates`) after remap-producing cleanup
passes. It uses the same duplicate policy as the intern-time layer:
`And`/`Or` dedup, `Xor` pair-cancels, `Add`/`Mul` flatten only when the
flat list is still legal at the current `operand_duplication_rate`.
In addition, candidate remaps are pruned if they would directly create
duplicate operands inside strict addition or multiplication, including
their signed forms, or merge the two data branches of a mux at
`mux_arm_duplication_rate = 0.0`. The cleanup pass
also preserves those branch IDs while examining intermediate rewrites.

### 8. Post-drain endpoint-aware flop merge (`identity_mode = node-id`, effective `>= Cse`)

`intern_gate` only sees combinational nodes. Flops are born before
their D-cones exist, so their identity cannot be decided at birth.
After `drain_flop_worklist` finishes, `generate_leaf_module` runs
[`crate::ir::compact::merge_equivalent_flops`].

The current proof is intentionally conservative:

- both flops have a reset that establishes the initial state
- same `width`
- same `reset_kind`
- the same structural enable condition when enabled
- same `reset_val`
- same `Module::flop_domain` value (the K=1 default is domain 0)
- either the same D-cone proof form after the current normalization
  ladder (commutative canonicalization, associative flattening, constant
  fold, peephole, etc.) has done what it can, or exact reset-defined
  self-hold on both sides (`D == own Q`)
- for D-cone proofs, the same canonical leaf endpoints
  (`PrimaryInput`s / `FlopQ`s)
- for small-support cones, an extra bounded semantic proof:
  enumerate every assignment over the canonical endpoint bits and key
  the cone by its resulting truth table

The exact self-hold class is the one coinductive exception to the
"same canonical leaf endpoints" rule. If two flops in the same domain
have the same width, reset kind, and reset value, and each has
`D == own Q`, reset makes the Q values equal and the transition relation
preserves equality forever. This is reset-defined equality, not arbitrary
state-machine equivalence.

Resetless flops keep independent startup values. For example, two
resetless registers can have the same D input and start at `0` and `1`.
They agree after the first capture, but the output can observe either
value before that edge. The exact pass keeps both registers.

If those match, every consumer of the duplicate Q is rewired to the
canonical Q, virtual flop deps are remapped, surviving flops are
renumbered densely, and the later compaction pass drops the now-dead
duplicate Q nodes.

At `mux_arm_duplication_rate = 0.0`, a merge keeps both Qs when a mux
selects between them. For example, an equivalent pair `q_a` and `q_b`
stays distinct in `sel ? q_a : q_b`. An equivalent third flop can still
share `q_a` if no mux requires its separate Q. Positive rates allow the
merge to produce muxes with two references to the same Q.

What it deliberately does **not** do yet:

- prove arbitrary semantic equivalence across larger or unreduced
  D-cone forms;
- merge cones that depend on different canonical leaf endpoints;
- merge cross-domain state; or
- merge wider sequentially-equivalent machines such as retimed state or
  state that only converges after one or more cycles. (The
  mutually-recursive / non-exact-feedback class is now reachable through
  the **opt-in** bisimulation pass below — section 8b — but stays off by
  default.)

### 8b. Opt-in bounded bisimulation flop merge (`bisimulation_flop_merge`, node-id / effective `e-graph`)

The exact pass in section 8 keeps two flops apart whenever their D-cones
reference *different* state, because each cone is keyed by its concrete
`FlopQ` endpoints. That is exactly why two **mutually-recursive
registers** — `D_f = Q_g`, `D_g = Q_f`, same reset — never merge there,
even though equal reset makes them provably equal for all time. Enable
`--bisimulation-flop-merge` to check such flops by comparing their reset
behavior and whether their transitions preserve equality.

When enabled — and only under `identity_mode = node-id` with effective
`factorization_level = e-graph` — `generate_leaf_module` runs
[`crate::ir::compact::merge_bisimilar_flops`] **after** the exact flop
merge and **before** the FSM merge. It is a greatest-fixpoint partition
refinement (Kanellakis–Smolka):

1. **Base case.** Bucket flops by `(width, reset_kind, reset_val,
   clock_domain)`; different buckets are never identified. **Resetless
   flops are excluded** — with no reset there is no provable equal initial
   state, so a state correspondence has no base case. Both merge passes
   preserve independent resetless state.
2. **Refinement step.** Rewrite **every `FlopQ` endpoint to its current
   class representative**. Within a bucket, compare the structural enable
   conditions and check the D-cones with the bounded
   endpoint-preserving proof used everywhere else (12-bit support /
   128-node / 131072-work budget; over-budget cones take the structural
   fallback). A difference in either input splits the class. Repeat until stable.
3. **Soundness (coinduction).** At the fixpoint the partition is a
   bisimulation: reset makes every class equal at `t = 0`, and the stable
   quotient transition preserves equality, so corresponding `Q`s are equal
   for all time — merging them is observationally sound.

The exact self-hold (`D == Q`) and same-endpoint classes fall out as the
identity-correspondence special cases, so this **generalizes** section 8
rather than replacing it; nothing is retired. The merge count is exposed
as `Metrics::bisimulation_flops_merged`. The knob is **default-off**, so
emitted RTL is byte-identical unless explicitly requested, and
`--identity-mode relaxed` remains the real off-switch. Worked example: the
mutual swap of two equal-reset registers collapses to a single
self-holding register, which is downstream-clean across Verilator, both
Yosys modes, and Icarus.

The bisimulation pass uses the same default-rate mux constraint as the
exact flop pass. It applies the constraint before renumbering state or
rewiring consumers.

### 9. Post-construction deterministic FSM merge (`identity_mode = node-id`, effective `>= Cse`)

Generated FSM blocks are also state, but unlike memories they are
reset-defined and fully described by ANVIL-owned tables:

- reset state is always state 0;
- `encoding` and `num_states` define the state register values;
- `transitions[state][sel]` defines the next-state function;
- `outputs[state]` defines the registered Moore output; and
- `sel` is a normal `NodeId` cone with the same endpoint-preserving
  proof machinery used by flop merging.

After flop merging, `generate_leaf_module` runs
[`crate::ir::compact::merge_equivalent_fsms`]. If two FSM blocks have
the same selector proof, selector width, encoding, state count,
transition table, output table, and output width, consumers of the
duplicate `FsmOut` leaf are rewired to the canonical block. Virtual FSM
dependencies are remapped, surviving FSM ids are renumbered densely,
and compaction removes the now-dead duplicate `FsmOut` node.

The default-rate mux constraint also applies to Moore FSMs. The pass
checks the state behind each branch because authored IR can use several
`FsmOut` nodes for one FSM's output. When a mux requires a separate FSM,
every reference to that block continues to resolve to its output.

Memories deliberately stay outside this pass. The current inferrable
memory template does not reset array contents, so two memories with the
same address/data cones are not treated as one proven state object.
ANVIL also does not silently replace that template with a reset-all
array reset. A reset-all probe is accepted by Verilator, but Yosys emits
a warning and replaces the memory with a list of registers instead of
preserving the warning-clean `$mem_v2` memory-inference lane. A future
reset-defined register-file motif would need to be explicit, separately
documented, and downstream-clean.
That boundary is regression-protected: under node-id/e-graph
factorization, two independent memories with identical source cones must
still survive as two `Memory` blocks and two `MemRead` leaves after the
state-sharing passes and compaction.

### 9b. Opt-in whole-module sequential equivalence (`hierarchy_sequential_module_dedup`, node-id / effective `e-graph`)

Sections 8/8b/9 share *state inside one module*; the **module** dedup
passes share *whole module definitions*. The combinational module dedup
(`dedup_semantic_modules`) proves two **stateless** modules equal by a
whole-module truth table. Enable `--hierarchy-sequential-module-dedup`
to compare eligible leaf modules whose state consists entirely of flops.
The proof checks their transitions and observable outputs. With zero
flops, this reduces to the combinational comparison.

When enabled — and only under `identity_mode = node-id` with effective
`factorization_level = e-graph` — `generate_design` runs
[`crate::ir::dedup::dedup_sequential_modules`] after the structural and
combinational module-dedup passes. To decide whether two candidate
modules `A` and `B` are equivalent,
[`crate::ir::compact::modules_sequentially_equivalent`] reuses the
section-8b machinery on a *combined* module:

1. **Interface base case.** `A` and `B` must have identical input and
   output ports by `(PortId, width)` — so rewriting instances of one to
   the other preserves every parent-side binding.
2. **State correspondence.** Materialize `A.nodes ++ B.nodes` /
   `A.flops ++ B.flops` (B's ids offset), keeping B's
   `PrimaryInput {port, width}` so A's and B's primary inputs **unify for
   free** in the shared endpoint vocabulary. Run the *same*
   greatest-fixpoint bisimulation partition (section 8b) on the **union**
   state. Same-class flops — possibly from *both* modules — provably hold
   equal values for all time.
3. **Output equality.** For every output port, A's drive cone equals B's
   drive cone under the *final* quotient, by the same bounded
   endpoint-preserving proof.

By coinduction (reset base case + stable quotient transition + equal
output cones), `A` and `B` emit identical outputs for every input
sequence — observationally equivalent — so instances of one are rewritten
to the other and the merged-away definition is pruned, exactly as the
combinational pass already does.

First cut, each a separately-recorded boundary (none retired): modules
with memories, FSMs, child instances, width parameters, packed
aggregates, multiple clock domains, or any resetless flop are skipped.
The proof reuses the 12-bit / 128-node / 131072-work budget; an
over-budget cone, interface mismatch, or unprovable correspondence
conservatively **fails to merge** (never a guess). The knob is
**default-off**, so emitted RTL is byte-identical unless requested, and
`--identity-mode relaxed` remains the real off-switch. Worked example:
two two-cycle delay lines — one built with a redundant `~~in` first-stage
cone so they are structurally distinct yet sequentially equivalent —
collapse to one definition, and the merged multi-module design is
downstream-clean across Verilator, both Yosys modes, and Icarus.

## What "full factorization" still means

The strong-form user doctrine is:

- assign one identity to one expression;
- if two expressions are equivalent, they should not end up with
  different `NodeId`s; and
- sharing across output cones should be as high as the current build
  knows how to prove.

In roadmap terms, that means the fanin cones of different outputs and
flop-D inputs should eventually share gates, blocks, modules, and flops
whenever those structures are equivalent.

Today, ANVIL is **part-way there**:

- combinational expressions are canonicalized through the intern-time
  ladder described above;
- endpoint-preserving duplicate flops merge once their D-cones exist;
- the opt-in `bisimulation_flop_merge` pass additionally merges flops
  proven sequentially equivalent *up to a state correspondence* (e.g.
  mutually-recursive registers), via bounded greatest-fixpoint
  bisimulation (section 8b);
- deterministic duplicate FSM blocks merge when their selector proof and
  table/encoding/output signatures match;
- the opt-in `hierarchy_sequential_module_dedup` pass merges whole
  **stateful flops-only leaf modules** proven sequentially equivalent by a
  bounded cross-module bisimulation (section 9b); but
- whole-module sequential equivalence *for modules with memories / FSMs /
  child instances / parameters / aggregates / multiple clock domains*,
  retimed-state equivalence, memory-state merging beyond the current
  instance-local boundary, and hierarchy identity beyond canonical
  structural module signatures are still open work.

This remains deliberately user-controllable:

- `--identity-mode relaxed` turns the identity contract off and forces
  the effective ladder to `none`;
- `--identity-mode node-id` keeps the identity contract live; and
- `--factorization-level` selects how strong the currently implemented
  canonicalization should be within `node-id`.

So "full factorization" is not marketing shorthand for "already solved";
it is the direction of travel for the strongest `node-id` mode. New
identity work should always strengthen the IR's proof that two
structures are the same, never blur genuinely different structures into
one `NodeId`.

## Orphan safety: the compaction pass

Layers 1, 3, and 4 can leave gates unreferenced. When
`Not(Not(x)) → x` fires, the outer `Not` short-circuits but
the inner `Not` was already materialised and is now held by
nobody. Rule 18 (zero orphan gates) would fail.

To resolve this, `src/gen/module.rs` calls
[`crate::ir::compact::merge_equivalent_flops`] and then
[`crate::ir::compact::compact_node_ids`] at the end of
`generate_leaf_module`, after all cones and flop D-cones are
built. `merge_equivalent_flops` is the conservative stateful
sharing step; `compact_node_ids` then:

1. BFS from output drive-roots.
2. When the walk reaches a live `FlopQ`, mark the owning flop
   live and pull in its `d` / mux-held nodes.
3. Marks reachable nodes and reachable flops.
4. Rewrites `m.nodes`, keeping only reachable nodes in their
   existing relative order. That order is not fully topological:
   a gate's constant operand can have a higher id than the gate
   (see [Generation by Construction](by-construction.md)).
5. Rewrites `m.flops`, dropping dead state elements whose `Q`
   was never reached by the live graph.
6. Remaps every `NodeId` / `FlopId` holder plus virtual flop
   deps in surviving gate dep-sets and the dedup tables.

Result: Rule 18 is re-established at module finalisation, and
dead sequential state does not survive into emitted SV just
because it happened to be allocated earlier. The count of
removed nodes is exposed as `Metrics::nodes_compacted`.

A subtle consequence: without this pass, each of layers 1, 3, 4
would have to be *orphan-suppressed* — either not firing when
orphaning would occur, or recording the orphan as a permitted
exception. With the pass, they can fire freely.

At `operand_duplication_rate < 1.0`, exact folding, associative flattening,
mixed-constant folding and gate merging guard late aliases against collisions
in `Add` and `Mul` operand lists. For example, if `u` simplifies to `b` and
both already appear in a product, the settled rewrite keeps distinct operand
IDs in `u * b` and `b * u`. Aliases with no arithmetic collision still apply.

### Compaction regression checks

A library run on December 4, 2026 passed 139 tests covering compaction,
cone reasoning and settled IR invariants. Each deliberate edit below
compiled in a separate test run and triggered assertion failures.

| Deliberate edit | Tests that failed |
|---|---:|
| Return zero without compacting the node arena | 17 |
| Skip remapping the surviving flops' clock domains | 1 |
| Skip rewriting the surviving flops' signal references | 8 |

For example, the clock-domain test removes an unused flop before a live
one, then checks that the live flop retains its original domain after
its ID moves. These results cover the three sampled edits.

## Empirical counters

Each layer exposes a counter on `Module`, surfaced via `Metrics`:

| Layer | Counter | Metric field |
|-------|---------|--------------|
| Associative | `flatten_associative_applied: u64` | `Metrics::flatten_associative_applied` |
| ConstantFold | `fold_identities_applied: u64` | `Metrics::fold_identities_applied` |
| Peephole | `peephole_rewrites_applied: u64` | `Metrics::peephole_rewrites_applied` |
| Semantic gate merge | `semantic_gates_merged: u32` | `Metrics::semantic_gates_merged` |
| Flop merge (exact) | `flops_merged: u32` | `Metrics::flops_merged` |
| Flop merge (bisimulation, opt-in) | `bisimulation_flops_merged: u32` | `Metrics::bisimulation_flops_merged` |
| FSM merge | `fsms_merged: u32` | `Metrics::fsms_merged` |
| Compaction | `nodes_compacted: u32` | `Metrics::nodes_compacted` |

Hierarchy/module identity exposes design-level metrics rather than a
per-`Module` counter:
`DesignMetrics.semantic_module_signatures` records the bounded
whole-module proof hash for each module that fits the pure-combinational
proof boundary, and `num_semantically_duplicate_module_pairs` records
how many proof-equal module pairs remain in the design. Enabling
`Config::hierarchy_semantic_module_dedup` can reduce that pair count to
zero for supported non-top leaves and bounded pure-combinational
hierarchy wrappers; unsupported stateful, memory, FSM, parameterized,
aggregate-projected, too-large, too-many-instance, out-of-bound child,
or ancestor/descendant wrapper groups are skipped.

The sequential analogue (section 9b) is the same shape:
`DesignMetrics.sequential_module_proof_signatures` records a sequential
proof-class id for each **stateful flops-only leaf** module inside the
cross-module bisimulation boundary (two modules sharing an id were proven
sequentially equivalent), and `num_sequentially_duplicate_module_pairs`
records how many such pairs remain. Enabling
`Config::hierarchy_sequential_module_dedup` reduces that pair count to
zero for supported pairs; both metrics are RTL-invisible, and the count
is derived from the *same* grouping the dedup pass uses, so it always
equals what the pass would collapse.

Plus a structural post-construction metric:
`nested_associative_operand_count` — the number of operand slots
on associative gates whose operand is itself a same-op same-width
gate. At default knobs with Associative live, this is **0** — direct
empirical validation that the combined intern-time plus post-remap
associative normalization is exhaustive for legal flattening
opportunities. See the
`nested_associative_opportunities_flatten_to_zero` regression test.

Empirical baseline (seed 42, default knobs):

| Metric | Value |
|--------|-------|
| `flatten_associative_applied` | 268 |
| `fold_identities_applied` | 91 |
| `peephole_rewrites_applied` | 31 |
| `nodes_compacted` | 96 |
| `nested_associative_operand_count` | 0 |

Dump them via `--metrics` for single-module runs or look at
`manifest.json` for multi-module runs.

## Turning layers off

Useful for isolating the effect of a single rung:

```bash
# Disable every factorization layer — stress test CSE downstream.
cargo run --release -- --seed 42 --factorization-level none

# CSE only, no operand uniqueness. Shows why CSE alone isn't enough.
cargo run --release -- --seed 42 --factorization-level cse

# Walk up one rung at a time.
for lvl in none cse operand-unique commutative associative \
           constant-fold peephole e-graph; do
    echo "=== $lvl ==="
    cargo run --release -- --seed 42 --factorization-level "$lvl" --metrics 2>&1 \
        | grep -E 'num_gates|flatten_associative|fold_identities|peephole|nodes_compacted' \
        | head -6
done
```

Higher rungs usually reduce named-node count on a broad seed sweep, but
one fixed seed is not a strict monotonic proof: enabling a lower rung can
change retry paths, compaction opportunities, and legal operand shapes.
Use the metrics as evidence for each rung's effect rather than assuming
per-seed gate-count monotonicity.

## Pointers

- Rule 21c in [Structural Rules](structural-rules.md#21c--identity-mode--factorization-level-user-controllable-dial)
  — the formal rule catalogue and per-level table.
- [Non-Triviality and Dependency Tracking](non-triviality.md)
  — how the factorization layers interact with the Rule 18
  zero-orphans invariant via compaction.
- [Sharing](sharing.md) — CSE in the wider context of
  intra-module signal sharing.
- [Knobs and Reproducibility](knobs.md) "Per-knob roll-rate
  validation" — how the probability-roll counters complement
  the factorization counters for the measurability doctrine.
- Source: `src/ir/types.rs` (`intern_gate`, `fold_constants`,
  `flatten_associative`, `apply_peephole`) and
  `src/ir/compact.rs` (the compaction pass).

## Provenance

<!--provenance-->
- Bounded flop merge and whole-module sequential equivalence: `IDENTITY-DEEPENING`, decisions `0007` and `0008`.
<!--/provenance-->
