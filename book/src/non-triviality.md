# Non-Triviality and Dependency Tracking

A generator that emits semantically valid SV is not enough. If a
synthesizer reduces the entire module to constants, the output is
useless — you have tested nothing downstream.

## The three levels of correctness

1. **Syntactic:** parses without error.
2. **Semantic:** elaborates, types check, names resolve.
3. **Functional:** outputs genuinely depend on inputs; logic survives
   constant propagation.

`anvil` targets level 3. This chapter is about how.

## Dep-set tracking

Each gate caches a `DepSet` of the input and state endpoints named by
its construction operands. A rewrite can leave an endpoint in the
cache even when the surviving expression has no path to it.

```text
Constant.deps     = {}
PrimaryInput.deps = {self}
FlopQ.deps        = { virtual_input_for_this_flop }  // see below
Gate.deps         = union(operand.deps for operand in operands)
```

At the cone root of each module output, the generator requires:

```text
output_node.deps.len() >= 1
```

(counting flop virtual inputs as contributing deps). During finalization,
an empty gate-root set or a proof that the output holds one value marks it
for repair. Structural validation accepts caller-built literal outputs and
constant expressions. [The circuit IR](ir.md) describes that validator.

## The flop virtual-input trick

A flop's Q output, from the perspective of the *combinational cone
feeding an output*, is a leaf — the cone terminates there. But the
flop itself is driven by some D-cone that reaches primary inputs
eventually.

If we counted flop-Q deps as empty (because the flop was just
instantiated and has no declared dependencies yet), every output
driven purely by a flop would fail the non-triviality check.

Solution: assign each flop a *virtual input ID*. The flop's Q node
has `deps = {virtual_id}`. The non-triviality check treats virtual IDs
as contributing dependencies. Later, when the flop's D-cone is
generated, we require the D-cone's deps to be non-empty too —
ensuring that every flop's D is a function of at least one endpoint
leaf: a primary input, another flop Q, or its own Q.

This ensures sequential circuits are structurally non-trivial: a flop
may be fed by primary inputs, by other flop Q endpoints, or by its own Q
under the Q-feedback freedom doctrine, but it is not accepted as a
purely constant cone.

## Structural anti-collapse rules

Cheap, local rules during generation prevent the obvious dead-logic
patterns. The current rule set, as enforced by
`violates_anti_collapse` in `src/gen/cone.rs`:

| Pattern                                | Why it collapses         | Rule                                                     |
|----------------------------------------|--------------------------|----------------------------------------------------------|
| `And/Or/Xor` with duplicate operand    | `x & x = x`, `x ^ x = 0` | Forbidden at any arity via operand-multiset distinctness |
| `Add/Mul` with duplicate operand       | `x + x = 2x`, `x * x = x²` (meaningful, but optional) | At `operand-unique` and above, set `operand_duplication_rate = 1.0` to permit repeats |
| `Sub` with equal operands (2-arity)    | `x - x = 0`              | Forbidden                                                |
| `Eq/Neq` with equal operands (2-arity) | `x == x = 1`, `x != x = 0` | Forbidden                                              |
| `Mux(s, a, a)`                         | = `a`                    | Forbidden by default (`mux_arm_duplication_rate = 0.0`); opt in with the knob |

Rules are checked after operand selection, *before* the gate is
committed to the IR. On rejection, `build_cone` restores its
pre-operand-construction snapshot and falls back to `pick_terminal`
— the operand sub-trees built for the rejected gate vanish from
the IR (Rule 18 α, ensuring no orphan gates).

**Identity / factorization gating:** operand-duplicate rejection for
`And` / `Or` / `Xor` and the default duplicate rejection for `Add` /
`Mul` are gated by
`factorization_level >= OperandUnique` inside `identity_mode = node-id`.
Below that rung, duplicate operands are permitted. The base local
degeneracy guards for `Sub`, `Eq`, and `Neq` still fire, and
`Mux(s, a, a)` is still governed by `mux_arm_duplication_rate`.
At `identity_mode = relaxed`, the dedup path is bypassed entirely, but
these generator-side local cleanup guards still prevent obvious emitted
degeneracies.

See [Structural Rules](structural-rules.md) Rule 8 for the
authoritative catalog entry.

## Algebraic residue

Local anti-collapse rules catch patterns inside one gate. They do
not catch algebraic identities spanning multiple gates:

- `(a + b) - b == a`
- `(a & b) | (a & ~b) == a`
- `(a + 1) + 1 == a + 2`  (associativity across the tree)

These require symbolic reasoning over the expression tree. A real
synthesizer will fold such patterns; the result will be smaller
than expected — but not trivially constant, because the surrounding
cone still references independent inputs.

**Factorization ladder.** `anvil` has started climbing this
ladder. The implemented layers — syntactic CSE (Rule 21),
operand uniqueness (Rule 8 extended), commutative normalization
(Rule 21b), associative flattening, constant folding, a narrow set of
peephole rewrites, and a bounded e-graph-style semantic merge fragment
— together close the *within-gate* duplication surface:
same AST ⇒ same NodeId, no duplicate operands (at default
knobs), `a+b` and `b+a` share identity, algebraic identities
such as `x + 0`, `x * 1`, `x & all_ones` collapse at intern
time, and fully-constant comparisons / full-width slices /
single-operand concats get rewritten away before landing as
literal gates.

Sequential state now gets one conservative extra layer after drain:
under `identity_mode = node-id` with effective level `>= cse`,
flops with identical exact emitted-state signatures (`width`,
reset, `d`) are merged too.

NodeId compaction is a post-construction pass that walks from
roots and drops any gate that no longer has a consumer. It's
the infrastructure piece that lets rewrites such as
`Not(Not(x)) → x` and associative flattening fire without
violating Rule 18 — an inner gate may be left unreferenced by
the outer call's short-circuit or splice, and compaction cleans
it up at module finalisation. The count is surfaced via
`Metrics::nodes_compacted`.

Associative flattening (Layer 4) landed on top of compaction:
at intern time, any `And`/`Or`/`Xor`/`Add`/`Mul` operand that
is itself a same-op same-width gate is spliced into the outer
operand list, so `Add(a, Add(b, c))` becomes `Add(a, b, c)`.
Per-op semantic normalisation runs after the splice:
`And`/`Or` dedup (idempotent), `Xor` pair-cancel (self-
inverse), and `Add`/`Mul` conservatively skip the flatten when
duplicates would result (to preserve `x + x = 2x` /
`x * x = x²` under the strict `operand_duplication_rate`).
Fires are counted in `Metrics::flatten_associative_applied`,
and the complementary `nested_associative_operand_count`
metric — the post-construction count of flattening
opportunities — sits at zero at default knobs, a direct
verification that the layer is exhaustive there.

The remaining aspirational work lives in the top rung of
`FactorizationLevel`: cross-gate identities like
`(a + b) - b → a` need symbolic reasoning over the expression
tree. That's the e-graph problem proper — the asymptote we
climb toward without claiming to have reached.

**Syntactic vs semantic identity.** What's already implemented
covers the promise that **two syntactically identical
expressions share one node** — same AST key, same commutative
permutation, one NodeId. The ladder above extends that toward
**two semantically equivalent expressions share one node** — a
strictly harder problem that synthesis tools themselves solve
incompletely. We climb toward it one layer at a time rather than
trying to land the theoretical ceiling in one leap.

See `book/src/structural-rules.md` Rule 21c for the dial, and
`DEVELOPMENT_NOTES.md` "Full factorization doctrine" for the
`NodeId = expression identity` framing.

### A shift that can only produce zero

Some constants only appear when you reason about value ranges across
several gates. Here is the shape, reduced from a generated module:

```systemverilog
wire [7:0] masked_b = {8{b}} & 8'h4e;
wire [7:0] masked_c = {8{c}} & 8'h4b;
wire [7:0] amount   = (masked_b | masked_c) + 8'h1f;
assign y = x >> amount;   // x and y are 17 bits wide
```

`y` is always zero. An `Or` cannot set a bit above the highest bit any
operand can have, so `masked_b | masked_c` is at most `8'h7f`. Adding
`8'h1f` gives at most `8'h9e`, so the sum cannot wrap, and `amount` is
at least 31. Shifting a 17-bit value right by 31 or more leaves nothing.

Yosys proves this and warns *"result of shift operation is always
constant"*. ANVIL's cleanup pass, which runs after construction, proves
this shape too and replaces the shift with a literal, and the gates that
only fed it are then swept away.

Some right shifts need a fact about the register driving the amount.
The original duplication-profile seed 20 shifted a 2-bit value right by
the 8-bit sum `flop_31 + 79`. The register resets to zero and its update
keeps bit 7 clear. That bounds the sum to 79 through 206 after reset, so
the shift yields zero. Generation uses this bound before output repair
and compaction. With a free register, a value of 177 would make the sum
wrap to zero and the shift could return its input. The post-reset proof
covers defined data after reset. The free-state proof has a separate scope.

Run the same seed and historical profile settings to see the cleaned RTL.

```bash
cargo run --release -- --seed 20 --operand-duplication-rate 0.5 \
      --mux-arm-duplication-rate 0.5 --comb-mux-prob 0.3 --share-prob 0.5
```

The proof also accounts for arithmetic that can wrap. For example, two
unsigned 128-bit operands equal to `128'h80000000000000000000000000000000`
produce zero under either addition or multiplication at that width. A
shift by that result leaves its input intact. When bounds for several
variable terms indicate that the sum or product could overflow, the
proof uses the full width range for that operation.

The cleanup proof also uses a covering bound for XOR. For example,
`(a & 32'h7fff_ffff) ^ (b & 32'h0000_0003)` is at most
`32'h7fff_ffff`. Adding 31 stays within 32 bits and always overshifts
a 6-bit source. Adding an extra XOR operand of `32'h8000_0000` can set
the top bit. With `a = 32'h7fff_ffe1` and `b = 0`, the XOR reaches
`32'hffff_ffe1`, and adding 31 wraps to zero. The cleanup pass keeps
that shift.

On December 6, 2026 this bound changed two of the 220 designs generated
from the historical warning-census profiles. Both used `deep-hierarchy`.
Yosys proved that each removed shift produced zero even when flop
outputs were unconstrained. The six canonical examples and all 200
default-seed outputs in the comparison kept their exact bytes.

**Two readings of the same `Or`.** Construction and the late comparison
proof use a conservative upper bound for a multi-term OR. The cleanup
proof for shifts uses the tighter covering mask. Tightening the shared
bound changed 27 of 200 default modules on November 6, 2026. A separate
shift-cleanup change folded shifts on three of those 200 seeds. SAT
confirmed each replaced shift is zero with flops left free, and the
paired simulation agreed over 4,000 cycles.

The December 6 comparison at `d41aa307` changed just the shared OR
bound in an isolated build. It changed 26 of 200 default outputs and
changed the declared input count on nine. The comparison and repair
counts gave the same reason to keep the current policies. The shared
change emitted 62 more comparisons and left the count of output-root
repairs identical for every seed.

| What the census counted | Current bound | Tighter shared OR bound |
|---|---:|---:|
| Comparisons proved constant during building | 29,973 | 30,149 |
| Comparisons left to interning during building | 29,629 | 29,826 |
| Comparisons folded during exact cleanup | 2,039 | 2,053 |
| Emitted comparisons | 20,881 | 20,943 |
| Emitted gates | 185,562 | 185,869 |
| Output-root repairs | 51 | 51 |

These are totals across the designs produced by each policy. An early
decision can change the rest of a seeded design. To rerun the comparison,
use a release binary from the measured revision or the commit that
adds the census. The script confirms all 200 reference files byte for
byte and reports the gate mix and repair counts.

<!-- book-test: skip — requires the measured git revision, a release binary and the pinned Rust toolchain -->
```bash
python3 scripts/or_bound_census.py
```

Run the review on two flat generated artifacts from the same seed and
configuration. It looks up each shift destination inside its own artifact
and reports shifts proved zero, shifts that can be nonzero, timeouts and
tool errors. The review requires Yosys and Icarus Verilog.

<!-- book-test: skip — requires paired generated artifacts, Yosys and Icarus -->
```bash
python3 scripts/default_output_review.py .cache/scratch/review/before.sv .cache/scratch/review/after.sv
```

Yosys treats each register output as a free value for this audit. The
individual shift proofs cover combinational cones in that model. The replay
asserts the active-low reset for the first clock edge, then applies the same
full-width pseudorandom inputs to both modules for 4,000 cycles. It checks
that every output is defined and agrees at each sample, and that each
output changes value at least once. It then inverts one candidate output
drive and checks that the same stimulus exposes a defined mismatch. The
report includes the seed so the trace can be repeated. Its `sample_scope`
counts whole output words per cycle, with separate totals for defined
samples, unresolved samples and defined differences. The totals cover one
paired input sequence. Outputs and cycles in that sequence share stimulus
and can depend on the same state.

On the saved pair for generation seed 95, the report shows three shifts
proved zero before the fold and two after. Both versions have 31 shifts
with a nonzero witness. All three outputs change and agree across 12,000
defined samples, 4,000 per output. Inverting `o_0` produces 4,000 defined
differences in a separate control.

### Measuring constants that survive cleanup

The cleanup pass uses bounded proofs and can leave constant logic in a
design. A December 6, 2026 census checked every retained gate and primary
output on the three default seeds from the shift review. Yosys
0.68+post treated each primary input and flop output as a free, defined
word. A constant verdict covers every assignment in that combinational
model. A varying verdict has two assignments that give different words.
The model leaves sequential reachability open.

| Default seed | Retained gates | Proved constant | Gates with two different values | Outputs with two different values |
|---|---:|---:|---:|---:|
| 95 | 1,122 | 185 | 937 | 3 of 3 |
| 131 | 1,191 | 185 | 1,006 | 4 of 4 |
| 159 | 1,131 | 180 | 951 | 2 of 2 |
| **Total** | **3,444** | **550** | **2,894** | **9 of 9** |

Every signal received a verdict. The constants include both zero and
other values. On seed 159, `shl_7 = 2'h3 << mul_16` always returns
zero. On seed 95, `shr_2 = and_17 >> 1'h0` always returns 28 because
its input is constant in the same model. Of the 2,894 varying gates, 180
showed only one value in the 24 sampled assignments. SAT found a second
value for each one. The three seeds were chosen for the earlier shift
review and describe only this corpus.

Revision `49deab31` emits the measured artifacts and includes both
the census and the cleanup replay.

With Yosys on `PATH` and a release build of ANVIL, rerun from the
repository root. The JSON report gives counts by gate kind, individual
signal verdicts and artifact hashes.

<!-- book-test: skip — requires the release generator and Yosys -->
```bash
python3 scripts/constant_gate_census.py
```

The Yosys warning census measures tool diagnostics. The SAT census
measures which signal words can change under its stated input and
state assumptions.

Replaying the built-in cleanup on those finished graphs folds 21 of the
550 proved constants. Each literal agrees with the SAT value. Two
were exposed when seed 95 folded a mux whose branches were already
equal literals. For 19 on seed 131, narrowing `i_3` from 29 bits to
4 let the cones fit the proof budget. Both stages ran after the last
scheduled exact cleanup in the measured revision.

Finalization now revisits the consumers of a mux when the equal-literal
fold changes it. For example, if `sel ? 1'b0 : 1'b0` becomes zero,
`{2{mux_value}}` can become `2'b00`, along with an AND that reads only
that replication and a zero literal.

Exact cleanup can also use a primary input's low-bit slices before
final port sizing. On a 29-bit input, a cone whose only read is
`data[3:0]` can be proved by enumerating those four bits. Reading bit 28
keeps that bit in the proof budget. The hardware continues to use the
normal live-input sizing rules.

The other 529 hit the bounded proof's limits. In order of the first
limit hit, 11 returned more than eight bits, 454 had more than three
input or flop endpoints, and 64 depended on endpoints totaling more
than twelve bits. General exhaustive cleanup remains bounded because
its cost grows with the number of assignments and the size of the
cone. The goal for this check is to fold constants that the bounded
proof can already reach.

To match the built-in replay to the measured artifacts, pass the
`report.json` path printed by the census. The replay verifies the
generated SystemVerilog bytes before comparing individual signals.

<!-- book-test: skip — requires the measured census report and release build toolchain -->
```bash
cargo run --release --example review_constant_cleanup -- .cache/scratch/constant-gate-census/run-EXAMPLE/report.json
```

### Comparisons at a shared bound

An unsigned two-bit input `x` ranges from `0` to `3`. In
`x >= 2'b11`, the input's maximum equals the constant's value. The
comparison is true when `x` equals `3` and false for `0`, `1`, or
`2`. ANVIL keeps a comparison gate for this case. A rule that proves
the result false when the left maximum is *at or below* the right
minimum would lose the equality case.

On December 4, 2026, the 139-test baseline detected deliberate edits
that inverted `casez` masking and accepted a wrapped interval after
adding a constant. The same tests passed when the greater-or-equal
proof treated touching bounds as disjoint. The added two-bit case
passes through the normal comparison builder and fails with the
deliberate edit, which returns a constant zero.

## How much of a design moves

Everything above is about whether an output depends on an input by its structure.
It does not promise that the logic moves when the design runs, and a net that holds
one value cannot reveal a wrong one, to a simulator or to a proof.
`scripts/activity_census.py` measures this. Each design runs under the same stimulus
as `--diff-sim`, and each net that never changes after reset is then looked up in the
netlist Yosys writes:

<!-- book-test: skip — requires Icarus and Yosys on PATH, and a full run takes over ten minutes; measured in docs/toolbox/activity-census.md -->
```bash
python3 scripts/activity_census.py --seeds 5
```

Each profile reports the number of designs measured out of the number attempted,
and how many it skipped. For a smaller machine-readable run, use
`python3 scripts/activity_census.py --seeds 1 --profiles default --vectors 32 --json`.
The JSON names the stimulus length and reports the net, output and memory totals
for measured designs. Each design contributes one simulation trace. Nets and
outputs within that trace can share stimulus, state and logic. The command keeps
each report in its own local directory and gives its location on stderr.

This is 5 seeds per profile over 256 vectors, measured on 2026-11-07:

| Profile | Nets that never move | Of those, constant in the netlist | Top outputs that never move | Of those, constant |
| --- | --- | --- | --- | --- |
| `arithmetic-heavy` | 27.9 % | 63.7 % | 1 of 10 | 0 |
| `default` | 28.1 % | 57.3 % | 0 of 10 | 0 |
| `types-max` | 39.2 % | 59.7 % | 0 of 7 | 0 |
| `duplication` | 39.8 % | 43.4 % | 2 of 10 | 0 |
| `qualifiers-max` | 41.2 % | 52.0 % | 0 of 10 | 0 |
| `deep-hierarchy` | 44.1 % | 42.0 % | 7 of 147 | 2 |
| `structured-emission-max` | 44.8 % | 43.0 % | 0 of 10 | 0 |
| `motif-max` | 46.7 % | 40.5 % | 0 of 8 | 0 |
| `dedup-identity` | 60.3 % | 59.1 % | 15 of 160 | 5 |
| `all-live` | 61.2 % | 31.0 % | 1 of 32 | 0 |

So a large design tests much less logic than its size suggests, and the profile that
turns the most on still moves the least, though [far less so than it
did](#what-held-all-live-still). Between 31.0 % and 63.7 % of what stands still is the
generator's doing and not the stimulus's: Yosys can prove it constant. The rest is either
still computed, so a better stimulus might move it, or removed as unused, which says
nothing either way.

**Memories were part of this, and not most of it.** In `all-live`, 19 of 27 memories
never returned a written value, because a parent could drive their write enable from
logic that never moved. Exposing that enable and the addresses took it to
[3 of 26](synthesizability.md#what-drives-a-memory-in-a-hierarchy). The share of nets
that never move only fell from 85.5 % to 84.4 %. So memories are not what held that
profile still. [A constant selector was](#what-held-all-live-still).

The activity census counts a memory as `live` when its read register takes at least
two distinct defined values after reset. A steady nonzero value is reported separately.
A read of `0, X, 0` is unresolved, while `0, X, 1` shows a defined change. When the
read stays at a defined zero, the census checks the ports before each rising edge.
An enabled write of `X` has unresolved data. A run of enabled writes with known
addresses and zero data gives `only zero written`.

**A top output can be constant too**, which is what [Rule 9](structural-rules.md)
says is useless. Rule 9 counts dependencies and not values, and each of these has
dependencies:

```systemverilog
assign case_mux_0 = 28'hbbd81a3;              // a case with a constant selector and a literal arm
assign o_0 = case_mux_0;

assign and_114 = add_53 & 8'h84 & add_57;     // the mask clears bits 6 to 3, whatever the adders do
assign slice_35 = and_114[6:3];
assign red_and_3 = &(slice_35);
assign o_2 = {8{red_and_3}};

assign and_1 = slice_0 & 17'h1ae69 & not_2;   // not_2 is ~slice_0, so this is x & ~x
assign o_1 = and_1;

always_ff @(posedge clk or negedge rst_n)     // holds its reset value on every cycle
    if (!rst_n) flop_0 <= 2'h0; else flop_0 <= flop_0 & i_1;
assign o_1 = flop_0;
```

So the repair for constant outputs now tracks each bit of a root: what it must be, whatever
the inputs do. A flop is reasoned about by induction. Assume each one holds its reset
value, evaluate its next-state logic under all those assumptions, drop any bit it does not
preserve, and repeat until nothing changes. What is left holds on every cycle after reset.

The constant-output census can measure the repair's initial pick. Its
`--call-rate` probe records whether that candidate is a literal constant
node. The generator then applies its value and activity checks before
choosing the final replacement.

Rule 9 repairs output roots. The unsigned right-shift cleanup also uses
the proven register ranges to prevent an always-zero overshift warning.
Other retained constant logic exercises tool optimizers. The
[Verilator shift bug](synthesizability.md#a-real-mismatch-worked-through)
was found in such logic.

**A child can be read under what its parent feeds it.** A repair of one module at a time
sees a child's output as free, but a parent's binding can fix most of what the child reads:

```systemverilog
assign and_0 = 3'h4 & i_5;     // bits 1 and 0 are 0, whatever i_5 does
mod_3_0005 u_0 (.u_1__u_0__i_2(and_0), .u_2__u_1__o_1(instout_0_32), ...);
```

So the analysis now evaluates a child under the bits its parent supplies, and reasons about
the child's flops under them too. An instance with a parameter, or a reset that is not the
parent's, reads as unknown. It also sees through a shift by literal zero, and cancels equal
operands in an XOR, which is what this golden's replaced output came down to, and it holds
one value whatever `for_fold_and_0` does:

```systemverilog
assign shr_0 = for_fold_and_0 >> 1'h0;
assign not_4 = ~shr_0;
assign or_3 = for_fold_and_0 | not_4;     // x | ~x, all ones
```

Constant top outputs fell from 40 of 393 to 8 of 393, on these seeds, and outputs that never
move from 65 to 33. Over 200 seeds at default knobs, 1 of 512 is left. A wrong claim here
would quietly replace a live output, so each one was checked two ways: 1,060,296 claimed bits
against a simulation of the whole hierarchy, cycle by cycle, and 101 claimed outputs in Icarus
on the text they were made about, none of which moved. Refusing a constant selector in four
profiles, [below](#what-held-all-live-still), then took the two figures to 7 of 404 and 26 of 404.

**What is left is beyond this kind of analysis.** The 7 are in `deep-hierarchy` and
`dedup-identity`, and on every one the analysis stops at an input, a flop or a
child's output whose effect cancels only through a correlation between nets, such as
`x == 0 ? 1 : (x == 1 ? 1 : 0)` on one bit. Tracking each bit on its own cannot see that.

The output repair also samples supported replacement cones from reset.
In a seed-42 mux-focused DUT, eight input patterns left one replacement
at a steady one through 16 captures. A second replacement first moved
on capture five. The repair revisits the first selection and uses an
input slice while retaining the delayed candidate. See the
[output dependency rule](structural-rules.md) for the sampling limit.

### What held `all-live` still

`all-live` turns on the most, and 84.4 % of it used to stand still, against
28.1 % at `default`. The obvious suspect was how little reaches it: 80,170 nets over 4 designs
hung off 111 input bits. Across 50 designs, nets per input bit does track the share, with
a rank correlation of 0.71.

That suspect was innocent. Changing one thing at a time shows it, here over 4 seeds and
64 vectors, on the profile as it then was:

| Change to `all-live` | Nets that never move | Nets | Input bits |
| --- | --- | --- | --- |
| None | 80.0 % | 80,170 | 111 |
| No memories | 85.4 % | 111,608 | 98 |
| No cones built for child inputs | 82.0 % | 81,661 | 319 |
| No flops in parents | 74.7 % | 39,788 | 199 |
| No hierarchy | 62.6 % | 7,292 | 119 |
| `mux`, `case` and `casez` back at their default rates | 56.6 % | 19,689 | 187 |

Nearly three times the input bits made it slightly worse. The last row moves it most, and
those same three knobs alone take `default` from 31.5 % to 67.7 %.

The reason is how a `case` prints. A literal selector leaves nothing to decide, so the
emitter prints the one arm it picks, and that is all the design computes there:

```systemverilog
assign case_mux_1 = 1'h0;
assign case_mux_4 = 1'h1;
```

A net reading one of those cannot move, and neither can a net reading that one. Counting
where stillness starts, over the 56,661 still nets of `all-live` at 256 vectors: 4,662 have
an operand that moved, 4,444 read only literals, and the other 47,555 did not start it.
37,880 of those read only nets that never move, and 9,675 are ports, flops and instance
outputs, which take it from somewhere else. So 84 % of it is inherited, and 4,384 of the
literal-only nets are that one form.

`dynamic_decision_operand_prob` refuses a constant selector. It was built to remove signals
Verilator reports as read nowhere, and nobody had measured what it does for this. Over 4
seeds and 256 vectors:

| Profile | Never move, knob off | Knob on | Moving nets, knob off | Knob on |
| --- | --- | --- | --- | --- |
| `default` | 30.5 % | 33.0 % | 3,054 | 3,003 |
| `arithmetic-heavy` | 27.3 % | 21.6 % | 7,401 | 9,541 |
| `types-max` | 39.2 % | 34.6 % | 2,064 | 2,520 |
| `duplication` | 41.0 % | 31.7 % | 4,972 | 6,678 |
| `deep-hierarchy` | 43.8 % | 40.3 % | 53,729 | 55,598 |
| `dedup-identity` | 61.5 % | 56.0 % | 26,709 | 33,171 |
| `motif-max` | 63.4 % | 46.8 % | 1,262 | 2,939 |
| `structured-emission-max` | 68.2 % | 46.7 % | 9,651 | 19,272 |
| `qualifiers-max` | 67.2 % | 42.8 % | 7,934 | 16,327 |
| `all-live` | 79.9 % | 58.1 % | 16,103 | 58,714 |

It does the most where there are muxes to fold, and at `default` it does nothing useful. It
is not free of side effects either: top outputs that never move went from 0 of 8 to 1 of 8
at `default`, and from 7 of 122 to 11 of 142 at `deep-hierarchy`.

So it is on in `all-live`, `motif-max`, `qualifiers-max` and the `structured-emission-max`
preset, which exist to exercise that structure, and off everywhere else. `default` stays
byte-identical, and a fold is itself a path worth exercising, which the other profiles keep:
158 of 499 retained structured gates fold at `default`, over 5 seeds. The construction
counter is 917 across those runs and includes duplicates and gates later removed.
In `qualifiers-max` seed 1, 717 blocks used to print as a plain `assign` beside 715
procedural ones. Now none do, beside 2,049, and they read like this:

```systemverilog
unique case (flop_0)
    2'd0: case_mux_0 = 2'h1;
    2'd1: case_mux_0 = 2'h1;
    2'd2: case_mux_0 = 2'h3;
    default: case_mux_0 = 2'h0;
endcase
```

Moving nets in `all-live` went from 19,457 to 73,723 over the 5 seeds of the first table. That has
a cost:

- **Larger designs.** `all-live` grew from 13.1 MB to 24.6 MB over 5 seeds, and sweeping it
  took 217 s instead of 115 s.
- **`all-live` lost its netlist answer.** [Whether synthesis preserves
  behaviour](synthesizability.md#does-synthesis-preserve-behaviour) used to read 8 `proved` and
  2 `refines_unknown` there, and now reads 10 `timeout` at 30 s per question.

**What is left.** `all-live` still has 61.2 % of its nets standing still, the most of any profile.
Over the 4 seeds above, 77 % of that is inherited, and literal-only nets fell from 4,444 to 169.
The largest place it starts is now a `case` or `casez` that reads something moving and still
holds one value, at 7,702 of 15,256. Steering generation on this is still a proposal.

### Dataflow in `motif-max`

Memory and FSM templates can occupy a whole freestanding module. The `motif-max`
profile now uses one parent level around two child instances, leaving room for
general dataflow alongside those templates. Narrow outputs and more leaf flops
give clock-domain promotion a chance to find an eligible one-bit flop-driven
output. Over seeds 1–40, the number of designs with more than five gates rose
from 9 to 40. The new cohort included 30 with memories, 9 with FSMs, 4 with
Mealy FSMs, and one with a two-domain leaf and a two-flop synchronizer. The
profile self-test reads the emitted structures and counts designs with dataflow.

### Dataflow in `types-max`

The `types-max` profile puts parameterized leaves under a shallow parent that
can expose packed ports. The two- to four-bit width range allows three distinct
instance overrides and gives port groups a chance to share a width, as packed
arrays require. Over seeds 1–40, the number of designs with more than five gates
rose from 16 to 40. The new cohort contained 32 designs with width overrides,
17 with packed structs, and 7 with packed arrays. The profile self-test checks
the presence of these three features in the generated manifests.

### Language targets in the hunt profiles

`all-live` combines procedural, structured, type and hierarchy features at
IEEE 1800-2012. With nested generation enabled, seeds 1–5 emitted 148 nested
generate loops across the five designs. The `sv2023-upopts` preset targets
IEEE 1800-2023. It emitted 76 `union soft` overlays on the same seed numbers.
The Yosys netlist equivalence census excludes that preset by default.

Selector refusal stays enabled in `all-live`, `motif-max`, `qualifiers-max` and
`structured-emission-max`, where a constant selector can remove the procedural
form being exercised. The other profiles retain the default selector behavior
and continue to sample constant folds in their own subject areas.

### Deduplication in `dedup-identity`

The profile enables structural, semantic and sequential module deduplication
as well as bisimulation-based flop merging. Its node-ID identity and e-graph
factorization satisfy the three proof-driven passes' prerequisites. The earlier
relaxed profile bypassed those passes. The three seeds used to check the revised
profile emitted the same RTL with the three proof-driven passes enabled and
disabled. Directed tests exercise cases where each pass can merge a candidate.

### Repeated operands in `duplication`

The `duplication` profile uses the unrestricted arithmetic operand rate and a
0.5 mux-arm rate. Over seeds 1–20 it emitted 92 Add or Mul gates with a repeated
operand and 443 muxes with repeated arms. At the previous arithmetic rate of
0.5, the same seed numbers gave zero repeated arithmetic operands and 408
repeated-arm muxes. The profile self-test checks both emitted shapes.

### Five-seed hunt profile census

At `7cc0ef76` on 2026-12-03, each of the eleven profiles produced five designs
with more than five gates, for 55 designs total. The effective configs shared
48 of 96 keys. Counts below cover seeds 1–5 and sum across emitted modules
unless the row counts designs or gives a maximum.

| Profile | Measured shape |
| --- | --- |
| `default` | 167 folded `case`, `casez` and for-fold gates |
| `arithmetic-heavy` | 2,561 multiplication gates |
| `deep-hierarchy` | Maximum module depth 3 |
| `structured-emission-max` | 5,748 combinational functions and 22 nested generate loops |
| `sv2023-upopts` | 76 `union soft` declarations |
| `motif-max` | Four designs with memory. The 40-seed cohort above also observed FSMs and clock-domain promotion. |
| `types-max` | Four designs with width overrides, three with packed structs, and one with packed arrays |
| `qualifiers-max` | 4,841 `unique` cases and 2,351 `priority` cases |
| `dedup-identity` | Maximum module depth 3 with all four passes enabled. These seeds had zero bisimulation flop merges. |
| `duplication` | 21 arithmetic gates with repeated operands and 114 muxes with repeated arms |
| `all-live` | 148 nested generate loops, three designs with memories, two with FSMs, and three with width overrides |

`types-max` seed 5 emitted two two-dimensional packed array typedefs. For
example, its input type is `typedef logic [4:0][3:0] mod_5_0001_in_t;`.
The one-dimensional, one-bit-element spelling has a directed emitter test.
The default tool matrix also checks a three-stage clock-domain synchronizer.
In the hunt profiles the synchronizer defaults to two stages. Generating
`motif-max` seed 12 with `--cdc-synchronizer-stages 3` reported a maximum
synchronizer length of three in the module manifest.

From the repository root with a release binary, derive the configs, collect
knob rolls, and generate the first mixed design and its shape manifest. Repeat
the second command with seeds 2–5 and the other profile config files for the
rest of the cohort.

<!-- book-test: skip — requires the repository campaign script and a release binary -->
```bash
python3 scripts/hunt_sweep.py --derive-only --firing-seeds 5 \
  --config-dir .cache/scratch/hunt-breadth/config
target/release/anvil --config .cache/scratch/hunt-breadth/config/all-live.json \
  --seed 1 --out .cache/scratch/hunt-breadth/all-live/1
```

Verilator 5.054 accepted seed 1 of both `all-live` and `sv2023-upopts` through
the hunt sweep. Verilator and both Yosys 0.68+post (`c12172fb`) synthesis plans
accepted `motif-max` seeds 11 and 12, `types-max` seeds 5 and 6, `duplication`
seed 1, `dedup-identity` seed 2, and `all-live` seed 1. To repeat the mixed
profile's acceptance check, run this from the repository root.

<!-- book-test: skip — requires the repository campaign script, Verilator and Yosys -->
```bash
python3 scripts/hunt_sweep.py --profiles all-live --base-seed 1 --seeds 1 \
  --tools verilator,yosys --yosys-mode both --timeout 205 \
  --config-dir .cache/scratch/hunt-breadth/smoke-config
```

The August 2026 campaign (`39704c99`) used the earlier profiles. Ten profiles
completed 960 artifacts with 957 clean and three findings. `all-live` aborted
in the emitter on seed 47. The November 2026 warning census (`8f86949f`) also
used the earlier profiles. Of 440 Yosys attempts, 402 completed with zero
warnings and 38 rejected `union soft`. The table above measures emitted
shapes for the revised profiles. The earlier totals apply to their original
configurations and tool versions.

### Interpreting zero findings

When an ordinary profile sweep reports zero findings, it also counts
the distinct seeds that completed every requested check. A declined
seed or a skipped HDL tool leaves the seed out of this count. With
`--diff-sim`, a seed must also run the simulator comparison and compare
at least one defined value.

For `n` eligible seeds and a per-seed finding probability `p`, the
chance of seeing at least one finding is `1 - (1 - p)^n` under a model
with independent seeds and a common probability. The report gives the
rate `p` that reaches a 95% chance. Three eligible seeds give a
threshold of about 63.16%. With 220 eligible seeds, it drops to about
1.35%. A rate of one finding per 220 seeds gives about a 63% chance of
seeing a finding in a run of that size under the same model.

<!-- book-test: skip — requires the repository campaign script, a release binary and Verilator -->
```bash
python3 scripts/hunt_sweep.py --profiles default --base-seed 42 --seeds 3 \
  --tools verilator --timeout 15 --json \
  --config-dir .cache/scratch/campaign-sensitivity/example
```

In the JSON, `zero_finding_sensitivity` reports the number of eligible
seeds, the target detection probability and the corresponding minimum
finding rate. Zero eligible seeds gives a `null` rate. The estimate
applies to the checks and profile in that report.

### Yosys warning census

The warning census counts distinct completed seeds separately for each
profile and Yosys synthesis plan. A warning printed before a plan fails
still appears in the census. An unsuccessful exit leaves the seed out
of that plan's completed sample.

Each profile and plan with zero observed warnings has its own modeled
detection threshold. A design run through both plans contributes one
seed to each plan's count. The two counts describe separate estimates
over the same generated input. On Yosys 0.68+post, the following
one-seed sample completed both plans with zero warnings and a modeled
95% threshold in each plan.

<!-- book-test: skip — requires the repository warning census, the Rust toolchain, and Yosys -->
```bash
python3 scripts/yosys_warning_census.py --profiles types-max --seeds 1 --json
```

The JSON lists each profile and plan under `denominators.by_profile`.
The terminal report shows the completed seed count and the estimate
when the census observed zero warnings in that profile and plan.

Save the JSON when recording a numerical claim. `--check-claim` reads
the saved report and compares the stated attempts, completed runs and
warning lines with the evidence. It prints the report's SHA-256 digest
so readers can identify the exact run output.

<!-- book-test: skip — requires a saved warning census report -->
```bash
python3 scripts/yosys_warning_census.py --profiles types-max --seeds 1 --json \
  > .cache/scratch/types-max-warning-report.json
python3 scripts/yosys_warning_census.py --check-claim \
  .cache/scratch/types-max-warning-report.json 2 2 0
```

The checker uses each plan's run and failure totals and counts the warning
classes. An incorrect count exits `1`. Missing or inconsistent evidence
exits `2`. Keep the report in local scratch and record the checked counts
in the task tree or commit brief.

#### Accepted synthesis hint

Yosys can leave an indexed part-select unchanged when combining its shift
and index arithmetic would require too much padding. ANVIL accepts this
specific optimization hint and still fails acceptance on a separate warning,
including one printed in the same run.

With Yosys `0.68+post` at `c12172fbae8a`, a two-bit window of an eight-bit
word produced one hint per synthesis plan when its signed starting position
was reduced by five. At an offset of four the rewrite ran and neither plan
reported a warning. The fixture uses a five-bit signed index so the
subtraction retains its full result. [Yosys shiftadd matcher](https://github.com/YosysHQ/yosys/blob/c12172fbae8a/passes/opt/peepopt_shiftadd.pmg)

Run the directed check with this Yosys version on `PATH`. It runs both of
ANVIL's synthesis plans on both examples and checks their output and verdicts.

<!-- book-test: skip — requires the pinned Yosys diagnostic and both synthesis plans -->
```bash
cargo test --release --test yosys_shiftadd_hint -- --ignored
```

### Paired feature subsets

The campaign driver can test how omitting optional features changes the
downstream results. For each selected profile and generation seed, it
keeps one curated configuration and creates a second configuration with
some of the active optional probabilities set to zero. A stable hash of
the profile, seed and knob selects the omissions. Both arms use the same
generation seed, tool plans and time limit, so the configuration change
is explicit. The public resolver validates each input before it reaches
RTL generation.

<!-- book-test: skip — requires a release build and locally installed HDL tools -->
```bash
python3 scripts/hunt_sweep.py --swarm --profiles types-max --base-seed 5 \
  --seeds 1 --timeout 30 --json --config-dir .cache/scratch/swarm-review/config
```

The report names the omitted knobs and gives the config path for each
arm. Add `--derive-only` to inspect the two configs first. A rejected
configuration is recorded before any downstream tool runs for that arm.
For `types-max` seed 5, the subset omitted ten active knobs. Both arms
passed Verilator, both Yosys synthesis plans and Icarus.

The failure rates use pairs with complete coverage in both arms. A
rejected config, declined run, skipped tool or tool deadline remains
visible and leaves that pair out of the denominator. With
`--diff-sim`, a clean arm also needs a comparison of at least one
defined value. The report groups observed findings by tool, detection
and first diagnostic after normalizing generated file locations. Each
finished arm is saved to `progress.jsonl` in the run directory.

For an arm with zero findings in comparable pairs, `swarm.comparison.profiles` gives
the [modeled sensitivity](#interpreting-zero-findings) for its own
profile. Both arms use the profile's matched seeds as their sample.

The December 4 comparison used three seeds from each of the eleven
profiles. It ran Verilator 5.054, Yosys 0.68+post in both modes and
Icarus 13.0 with a 15-second deadline per tool and 80 seconds per arm.

<!-- book-test: skip — requires a release build and locally installed HDL tools -->
```bash
ANVIL_TOOL_DEADLINE_SECS=15 python3 scripts/hunt_sweep.py --swarm \
  --profiles all --base-seed 1 --seeds 3 --tools verilator,yosys,iverilog \
  --yosys-mode both --timeout 80 --json \
  --config-dir .cache/scratch/swarm-review/config
```

| Arm | Clean on all selected plans | Language skips | At least one tool deadline |
| --- | ---: | ---: | ---: |
| Curated | 24 | 3 | 6 |
| Feature subset | 26 | 3 | 4 |

Both arms were clean in all 24 comparable pairs. The nine incomplete
pairs comprised three `sv2023-upopts` pairs with language skips and six
pairs with a Yosys deadline. The default profile contributed three
matched seeds and had a 63.16% modeled detection threshold in each arm.
`sv2023-upopts` and `all-live` had zero matched seeds, so their estimates
were unavailable. The comparison covers these seeds and tool settings.
The deadline counts belong to the observed runs.

The omission method follows the idea of randomized feature subsets in
[Swarm Testing](https://www.flux.utah.edu/paper/groce-issta12/).

#### Daily local soak

The local soak runs two adjacent seeds in `default` and `arithmetic-heavy`,
with two configuration arms for each profile and seed. It uses Verilator,
Icarus, and the differential simulation check. The UTC date selects the two
seeds. An ordinary invocation runs the cohort if there is no verdict for the
day. `--watch` checks every 15 minutes while the process runs. `--status`
reads the newest saved verdict.

<!-- book-test: skip — requires a release build, installed HDL tools and a host memory probe -->
```bash
python3 scripts/hunt_soak.py
python3 scripts/hunt_soak.py --watch
python3 scripts/hunt_soak.py --status
```

A lock excludes overlapping runs. The soak waits for a host memory reading
below 80% used and the runtime memory guard stops it at 85%. Each tool has
10 seconds, each arm 15 seconds, and the campaign 150 seconds. The command
uses the local release binary and `gtimeout`. Memory readings come from
`memory_pressure` on macOS and the kernel's memory counters on Linux.

Exit `0` confirms all eight arms were clean. Exit `1` reports a finding.
Exit `2` means evidence was incomplete or the host was unavailable. The
dated verdict and campaign JSON stay in `.cache/scratch/hunt-soak/`.
After interruption, the saved arm journal can still identify a finding.
Routine cleanup can remove the runner log while keeping the verdict and
the paths to the campaign and bundles.

## Why not use the oracle to filter?

An earlier design sketched an oracle (a Rust evaluator) that would run
random input vectors through the IR and discard modules whose outputs
never changed. This is both:

- **Unnecessary for our actual goal** (generating synthesizable RTL,
  not testing tools).
- **Expensive** (N vectors × M outputs × cone evaluation per module).

Dep-set tracking + structural rules get us to "almost never
trivially constant" for a tiny fraction of the cost. We drop the
oracle entirely. Users who want tool-testing workflows can run
downstream tools (Verilator, Yosys) against the output themselves.

That does **not** forbid explicit expected-facts manifests for scoped
artifact families. The microdesign and frontend lanes use manifests as
declared contracts for their generated files; what is still rejected is
a bundled general-purpose RTL interpreter used as a global filter over
all output.
