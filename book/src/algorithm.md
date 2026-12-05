# The Fanin Cone Algorithm

The heart of `anvil`. Written as pseudocode; the Rust implementation in
`src/gen/cone.rs` is a direct transcription.

> **Strategy note:** the pseudocode below describes the
> `sequential` construction strategy — cones built one output at a
> time in declaration order. It is the simplest recursion shape and
> the right starting point for understanding the generator. The
> default strategy is `interleaved` (a global frame queue driving
> all output cones in lockstep); `shuffled` is the same per-output
> recursion in random order. The retired `graph-first` is a silent
> alias for `interleaved`. See
> [Construction Strategies](construction-strategies.md) for the
> full comparison and retirement rationale.

## Module-level generation

```text
generate_leaf_module(rng, knobs, index):
    n_in  = rand(knobs.min_inputs,  knobs.max_inputs)
    n_out = rand(knobs.min_outputs, knobs.max_outputs)

    # Reserve port ids 0 and 1 for clk and rst_n. They are shared by
    # every flop in the module. They are NOT added to the signal pool,
    # so cones cannot terminate at them.
    module = Module::new(name = f"mod_{seed}_{index:04}")
    module.inputs += [Port(id=0, name="clk",   width=1, In)]
    module.inputs += [Port(id=1, name="rst_n", width=1, In)]
    module.clock = Some(0)
    module.reset = Some(1)

    # Primary data inputs: port ids 2..2+n_in
    data_inputs = [ fresh_input(port_id = 2 + i, rand_width())
                    for i in 0..n_in ]
    module.inputs += data_inputs

    # Primary outputs: port ids start after all inputs
    outputs = [ fresh_output(port_id = 2 + n_in + i, rand_width())
                for i in 0..n_out ]
    module.outputs = outputs

    pool = SignalPool::from(data_inputs)       # seed with data inputs
    worklist = FlopWorklist::new()

    # Build an output cone per primary output. `exclude = None` because
    # there is no flop Q to isolate at this level.
    for out in outputs:
        cone_root = build_cone_with_retry(
            width = out.width, exclude = None)
        module.drives += (out.id, cone_root)

    # Drain the flop worklist to quiescence. Each drain call may itself
    # enqueue more flops.
    drain_flop_worklist(pool, worklist)

    # Finalisation: drop construction-only mux operand metadata,
    # run the bounded post-construction semantic merge passes when
    # identity mode permits them, compact unreachable nodes, then
    # trim dead input surface.
    summarize_flop_mux_metadata(module)
    merge_equivalent_gates(module)
    merge_equivalent_flops(module)
    compact_node_ids(module)
    shrink_primary_inputs_to_live_width(module)
    prune_unused_input_ports(module)

    return module
```

## Cone recursion

```text
build_cone(width, depth, exclude):
    leaf_prob  = depth / max_depth
    force_leaf = depth >= max_depth OR rand() < leaf_prob

    if force_leaf:
        return pick_terminal(width, exclude)

    # Flop branch: allowed up to max_flops_per_module.
    if m.flops.len() < max_flops_per_module
       AND rand() < flop_prob:
        return build_flop_leaf(width)           # enqueues this flop

    # Comb-mux block branch: M-to-1 combinational mux, OneHot or Encoded.
    # No Q-feedback (no state). See structural-rules.md Rule 15.
    if rand() < comb_mux_prob:
        return build_comb_mux(width, depth, exclude)

    # Priority-encoder block branch: chained ternary over N 1-bit
    # request bits. Skipped if no N ∈ [min_mux_arms, max_mux_arms]
    # satisfies ceil_log2(N) == width. See Rule 17.
    if rand() < priority_encoder_prob:
        result = try_build_priority_encoder(width, depth, exclude)
        if result is Some(node): return node

    # Gate branch.
    op = pick_gate(width)

    # Motif dispatch: coefficient / const-shift / const-comparand.
    # Each is a specialised compound form that replaces the generic
    # recursion for its op family. See structural-rules.md Rules
    # 19 (coefficient), 20 (dep-bearing source required in the
    # position variants).
    if op in {Add, Sub, Mul} AND rand() < coefficient_prob:
        return build_linear_combination(op, width, depth, exclude)
    if op in {Shl, Shr} AND rand() < const_shift_amount_prob:
        return build_shift_const_amount(op, width, depth, exclude)
    if is_comparison(op) AND rand() < const_comparand_prob:
        return build_comparison_const_comparand(op, depth, exclude)

    # Snapshot construction state before operand construction (Rule 18
    # enforcement). If the composed gate fails anti-collapse, we roll
    # back — operand sub-trees built for the rejected gate vanish from
    # the IR so they don't orphan.
    snap = Snapshot::of(m.nodes, m.flops, pool, worklist,
                       m.gate_instances, m.const_instances)

    operand_widths = input_widths_for(op, width)
    operands = []
    for w in operand_widths:
        # DAG-sharing fork: with probability share_prob, terminate
        # this operand at an existing pool entry instead of recursing.
        if rand() < share_prob:
            shared = try_share(pool, w, exclude)
            if shared is Some(node):
                operands.push(node)
                continue
        operands.push(build_cone(w, depth + 1, exclude))

    # Structural anti-collapse (Rule 8 extended): reject operand
    # multisets that degenerate algebraically. The check depends on
    # the effective identity mode / factorization rung — see below.
    # On rejection, restore snapshot and fall back to pick_terminal.
    if violates_anti_collapse(op, operands):
        snap.restore()
        return pick_terminal(width, exclude)

    # `intern_gate` enforces the effective identity mode: under
    # `identity_mode = node-id`, the requested factorization rung
    # selects the live ladder (CSE, operand uniqueness, commutative
    # sort, associative flattening, constant folding, peephole rewrites,
    # then the AST-instance cap). The settled graph also gets bounded
    # semantic merges at the e-graph rung during finalisation.
    (node, is_new) = m.intern_gate(op, operands, width, deps)
    if is_new:
        pool.add(node, width, deps)             # new gate is shareable
    return node
```

### Retry loop

`build_cone_with_retry` wraps `build_cone` with a bounded retry
(currently 4) that rejects trivial (empty dep-set) cone roots. On
rejection, the IR mutation is rolled back via `Vec::truncate` on
`m.nodes` and `m.flops`, and the pool, worklist, `gate_instances`,
and `const_instances` tables are restored from a clone.

After the retry budget is exhausted, the last attempt is accepted
(the validator will then reject the whole module if it is truly
trivial — but this has never been observed in practice with current
defaults).

Note the full snapshot: the dedup tables (`gate_instances`,
`const_instances`) must be restored alongside `m.nodes` or stale
entries would point at truncated NodeIds. A later `intern_gate` call
would then return a node of a different kind than its key promised.
This is a load-bearing invariant — see `DEVELOPMENT_NOTES.md`
"Construction-time CSE" for the failure mode.

## Flop worklist drain

Each flop on the worklist gets:

- A random M drawn from `{0, 2, 3, ..., max_mux_arms}` (M = 1 excluded).
- A random `FlopKind` (`ZeroDefault` | `QFeedback`).
- A random `FlopMux` style (`OneHot` | `Encoded`) via
  `flop_mux_encoding_prob`.

```text
drain_flop_worklist():
    while (flop_id = worklist.pop()) is Some:
        width    = m.flops[flop_id].width
        kind     = m.flops[flop_id].kind
        q_node   = m.flops[flop_id].q
        # Rule 2 (Q-feedback freedom): the flop's own Q may appear
        # freely as a leaf in any of its data / select / direct-D
        # sub-cones. No Q-exclusion — pass exclude = None.
        exclude  = None
        M        = pick_mux_arm_count()

        if M == 0:
            d = build_cone_with_retry(width, exclude)
            m.flops[flop_id].d   = Some(d)
            m.flops[flop_id].mux = FlopMux::None
            continue

        if rand() < flop_mux_encoding_prob:
            (d, mux) = drain_flop_encoded(width, kind, q_node, M, exclude)
        else:
            (d, mux) = drain_flop_one_hot(width, kind, q_node, M, exclude)
        m.flops[flop_id].d   = Some(d)
        m.flops[flop_id].mux = mux
```

See `book/src/sequential.md` for the one-hot and encoded assembly
shapes (OR-of-masks vs chained ternary over `Eq(sel, k)`).

## Terminal selection

```text
pick_terminal(width, exclude):
    # 1. Prefer matching-width pool entries with non-empty deps.
    with_deps = pool.of_width(width)
                    .filter(!excluded and deps non-empty)
    if with_deps:
        return random_pick(with_deps)

    # 2. Fall back to any matching-width entry (may be a constant).
    any_match = pool.of_width(width).filter(!excluded)
    if any_match:
        return random_pick(any_match)

    # 3. No matching width. Lazy width-adapter from the widest
    #    dep-bearing pool entry.
    src = pool.iter().filter(!excluded and deps non-empty)
                     .max_by(width)
    if src is Some:
        return make_width_adapter(src, width)   # Slice or Concat(+Slice)

    # 4. Last resort: emit a constant. Non-triviality retry will
    #    likely reject this cone and regenerate.
    return emit_constant(width)
```

## Width rules per gate

| Gate              | Output width W | Input widths                                |
|-------------------|----------------|---------------------------------------------|
| `and/or/xor/+/*`  | W              | [W, W, ...] (N ≥ 2; associative — Rule 14)  |
| `-`               | W              | [W, W] (strictly 2-arity; not associative)  |
| `not`             | W              | [W]                                         |
| `==/!=/</>/</>`   | W = 1          | [K, K] for chosen K                         |
| `mux`             | W              | [1, W, W]                                   |
| `slice[hi:lo]`    | W = hi-lo+1    | [K] for K > hi                              |
| `concat`          | W = sum(Wᵢ)    | [W₁, W₂, …]                                 |
| unary reduction   | W = 1          | [K] for chosen K                            |
| `<</>>`           | W              | [W, any]                                    |

Comparisons and reductions are the only ops where the parent width
does not directly determine input widths; for those, the generator
picks an internal operand width K freely. Shifts accept any-width
shift amounts.

The associative operators (`and/or/xor/+/*`) pick an arity N randomly
from `[cfg.min_gate_arity, cfg.max_gate_arity]` each time they are
chosen. See `book/src/structural-rules.md` Rule 14 for the full
operator-vs-block framing.

These rules are enforced both at construction (by
`input_widths_for`) and at validation (by
`ir::validate::check_gate_shape`). A mismatch between the two is a
generator bug caught at validation time.

## Dependency propagation

Every node carries a `DepSet` (ordered set of primary-input `PortId`s,
plus virtual ids for flop Qs):

- `Constant.deps     = {}`
- `PrimaryInput.deps = {self.port}`
- `FlopQ.deps        = {virtual_id(flop)}`
- `Gate.deps         = union(operand.deps)`

The cone root of each output must satisfy `deps.len() >= 1`. Flop-Q
virtual ids count toward non-triviality because fanin cones are allowed
to be functions of primary inputs and/or flop Q endpoints. Each flop's
D-cone is still required to be dep-bearing, but Rule 2 permits that
dependency to include the flop's own Q.

## Structural anti-collapse rules

Cheap to enforce during generation; catch the obvious constant-folding
cases. The exact rule set depends on the effective factorization
level:

At the default level (`e-graph`, now a bounded semantic
upgrade over `peephole`):

- **Idempotent / self-inverse N-arity ops** (`And`, `Or`, `Xor`):
  any duplicate `NodeId` in the operand list is forbidden
  (`x & x = x`, `x | x = x`, `x ^ x = 0` at any arity). Operand-
  multiset distinctness, not just pairwise.
- **Subtraction (2-arity):** `x - x = 0` is rejected for both signed
  and unsigned subtraction.
- **Guarded remainder:** a repeated operand is rejected because the
  guarded remainder of a value by itself is zero.
- **`Eq`, `Neq` and signed less-than:** comparing a node with itself
  is rejected.
- **`Mux`:** `mux(s, a, a) = a` forbidden (gated on
  `mux_arm_duplication_rate`).
- **`Add` / `Mul`:** at `operand-unique` and above, values of
  `operand_duplication_rate` below `1.0` require distinct operands.
  Set `1.0` to allow `x + x` and `x * x`.

Lowering `factorization_level` relaxes the operand-uniqueness portion
of these rules *within* `identity_mode = node-id`. At levels below
`operand-unique`, duplicate operands in `And` / `Or` / `Xor` / `Add` /
`Mul` are permitted. The base local degeneracy guards for subtraction,
`Eq`, `Neq` and signed less-than still fire, and `Mux(s, a, a)` is governed by
`mux_arm_duplication_rate`. At `identity_mode = relaxed`, the dedup
path is bypassed entirely, but these generator-side local cleanup
guards still prevent the most obvious emitted degeneracies.

On rejection, `build_cone` restores its pre-operand-construction
snapshot and falls back to `pick_terminal`. This prevents the
rejected sub-trees from becoming orphans (Rule 18) — every gate in
the final IR has a consumer by construction.

Interleaved construction resolves operand frames before checking a
comparison for self-comparison. It delivers a one-bit constant when
that check rejects the comparison. Signed less-than of a node with
itself delivers zero, preserving the width expected by the consumer.

These rules do not catch algebraic identities deeper in the tree
(`(a + b) - b`, etc.). Those survive and show up in the output. The
factorization ladder now implements `associative`,
`constant-fold`, `peephole`, and a bounded live `e-graph` fragment;
only the fuller `e-graph` destination remains aspirational for deeper
cross-gate algebraic equivalence.

After cone construction, module finalisation does one more
alignment pass before emission: it drops construction-only
`Flop.mux` operand references, compacts unreachable nodes, then
shrinks/prunes primary inputs so the emitted port surface matches
the live logic instead of a provisional wider first draft.

## Construction-time coverage steering

Every probabilistic choice in the algorithm above — *is this leaf a flop?
a priority encoder? a sibling-routed child input?* — flows through one
primitive, `ir::knob_roll::roll_knob_into`, which takes exactly one seeded
`gen_bool(prob)` draw and records the attempt/fire for telemetry. **Coverage
steering** biases those choices toward under-exercised constructs by adjusting
that probability — and **only** that probability — *before* the draw:

```text
effective_prob = clamp01( prob * weight(knob) )    // weight defaults to 1.0
fired          = rng.gen_bool(effective_prob)        // still exactly ONE draw
```

`weight(knob)` is a deterministic lookup in the steering target (a
`SteeringConfig`): the per-knob weight if set, else the per-category weight, else
the neutral `1.0`. That is the entire mechanism, and the design choices that make
it safe are deliberate:

- **It is a prior, not a filter.** Steering bends the *distribution of a
  decision*; it never builds an artifact and discards it for missing a target.
  There is no rejection path and no second artifact — the project's first
  doctrine (*rules-first, no generate-then-filter*) holds by construction. A
  filter would be the forbidden mode; a probability multiplier is not.
- **The draw count is unchanged.** Exactly one `gen_bool` per roll, just as
  without steering — so output stays byte-stable per `(seed, knobs,
  steering-config)`.
- **Unsteered is byte-identical to today.** With no steering target every
  `weight` is `1.0`, and the primitive short-circuits to the exact
  `prob.min(1.0)` it always computed — so the default path is provably unchanged
  (the snapshot tests prove it), and even an *explicit* neutral weight of `1.0`
  reproduces the same bytes.
- **"One primitive" is enforced by the compiler, not by convention.** The roll
  counters live in the same module as the primitive, and the method that writes
  them is **private** to it. Rolling a knob anywhere else in the crate — bumping
  the counters directly, next to a bare `gen_bool` — does not compile. This is
  not decoration: for two months the hierarchy planner carried seven roll helpers
  of its own that recorded the identical telemetry while skipping the multiplier,
  which left `--steer hierarchy=…` silently biasing nothing. See
  [why the guard exists](#why-the-guard-is-a-compile-error).

The target is set programmatically (the `steering` block of `Config`, so it
rides every API call) or with the `--steer <key>=<weight>` CLI shim. A `key` is a
knob name (`flop_prob`) or one of the coarse categories — <!--enum:steer-categories-->`state`,
`selectors`, `datapath`, `terminals`, `sharing`, `hierarchy`, `motifs`,
`emission`, `qualifiers`<!--/enum:steer-categories--> — so one entry can emphasise a whole family.

The last two are worth distinguishing, because they sit at opposite ends of the
same pipeline and at opposite ends of *resolution*. **`motifs`** selects *what
kind of module this is* — a memory, an FSM, a parameterized leaf, a multi-clock
design — and rolls **once per module**. **`emission`** selects how an
already-built cone is *rendered* — the ten structured-emission surfaces — and
rolls **once per candidate gate**, so a single module contributes thousands of
attempts. They are deliberately separate categories: merged, any per-category
rate would be dominated by `emission` and would tell you nothing about the motif
knobs. The *achieved* coverage to steer toward is read back
from the introspection [`coverage_readout`](agent-mcp.md#anvil---introspect) /
the MCP `coverage` tool, and the
[measure → derive → re-steer loop](agent-mcp.md#coverage-steered-generation)
closes it.

Scope, stated precisely: **every knob that appears in the coverage readout is
steerable at every one of its decision sites** — the readout and the steering
surface are the same set of rolls, because one primitive produces both. Knobs
*outside* that set are not silently unsteerable; naming one is an error
(`--steer memory_prob=2.0` → `unknown steer key "memory_prob"`). Widening the set
to the remaining motif and emission knobs, so they gain telemetry *and*
steerability together, is a recorded follow-up.

### Why the guard is a compile error

Worth reading if you are extending the generator, because the failure it prevents
is invisible when it happens.

Steering's whole contract is *"the multiplier reaches every roll"*. That is a
property of a **set of call sites**, and a set of call sites is exactly the kind
of thing that grows a member nobody notices. It did: the steering multiplier was
added at what was then a **module-private** helper in the cone builder, so the
hierarchy planner — a sibling module that could not see it — had already written
seven roll helpers of its own. They recorded the same telemetry, so the coverage
readout looked complete; they skipped the multiplier, so six knobs and one whole
steering category silently ignored every weight for two months. A 9× weight left
the recorded fire counts bit-identical; an 800× spread emitted byte-identical SV.

Two design rules came out of that, and both are load-bearing:

1. **Guard the effect, not the wrapper.** Making the helper crate-visible would
   fix that fork and prevent no other: the next contributor still writes
   `rng.gen_bool(p)` followed by a counter bump, because that is the obvious
   thing to write. Making the *counter write* private means those two lines are a
   build error, whatever module they appear in.
2. **A private helper carrying a cross-cutting invariant is an invitation to fork
   it.** Module privacy is encapsulation for local detail; for an invariant that
   must hold everywhere, it is a fork generator.

The corresponding test rule is in [Knobs](knobs.md#per-knob-roll-rate-validation):
the steering proof is *per-knob* and spans both regions of the generator, because
a proof that samples one member of a set cannot detect that the set has been
partitioned — which is precisely why the original steering proof passed
throughout.
