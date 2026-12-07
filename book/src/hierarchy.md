# Hierarchy: Modules of Modules

> A name such as `anvil-<name>` identifies a recorded run. Use the command
> beside the result to repeat the run. The records under `docs/evidence/`
> and the evidence inventory describe the available results and older runs.

ANVIL no longer stops at isolated leaf modules only. Phase 4 is now
live in two deliberately scoped but real forms:

- the legacy exact **depth-1 wrapper** lane, and
- the newer **bounded recursive hierarchy** lane.

That means:

- ANVIL can generate a **library of leaf modules** with the existing
  leaf kernel,
- choose separate hierarchy-planning knobs depending on the lane,
- generate real parent modules above child modules,
- instantiate those children inside the parent, and
- build parent outputs from child instance outputs as real leaf
  variables.

This is genuine module composition. It exercises elaboration,
inter-module port binding, multi-file emission, and downstream top
selection. It is not yet the full future hierarchy story.

## Current live slice

The legacy exact wrapper entry point is:

```text
--hierarchy-depth 1 --num-leaf-modules N [--num-child-instances M]
```

The bounded recursive entry point is:

```text
--min-hierarchy-depth A --max-hierarchy-depth B
--min-child-instances-per-module C --max-child-instances-per-module D
--child-instances-per-depth DEPTH=MIN:MAX   # optional, repeatable
```

`num_child_instances = 0` preserves the legacy wrapper behavior:
instantiate every generated leaf definition exactly once. When it is
non-zero, the wrapper's child-instance count is chosen explicitly and is
allowed to differ from the library size.

Generation order today is:

```text
generate_design(rng, knobs):
    library = []
    for _ in 0..num_leaf_modules:
        library.push(generate_leaf_module(rng, knobs))

    instance_plan = plan_child_instance_indices(rng, library, knobs)
    top = generate_wrapper_top(library, instance_plan)
    return Design { top, modules: library + [top] }
```

The current wrapper planner intentionally covers three structurally
different cases:

- **Exact** — instantiate every definition once
  (`num_child_instances = num_leaf_modules`, or legacy `0`)
- **Under-instantiated** — instantiate only a shuffled subset of the
  library (`num_child_instances < num_leaf_modules`)
- **Reuse** — cover every definition once, then reuse definitions with
  replacement to reach the requested child count
  (`num_child_instances > num_leaf_modules`)

The bounded recursive planner follows a different rule set:

- it keeps every realized leaf depth inside `[A:B]`, and can now mix
  shallow and deep branches inside one tree when the interval is open
  and the structure allows it;
- every non-leaf module picks a child-instance count uniformly inside
  `[C:D]`, unless a per-parent-depth override is present;
- repeated `child_instances_per_depth` overrides are keyed by parent
  depth (`0` = top, `1` = its direct children, ...), and they take
  priority over the global fallback range at the matching depth;
- every direct child definition generated for a parent is instantiated
  at least once; and
- the resulting design metrics report the realized depth and branching
  numerically.

The current top planner is intentionally narrow but no longer a pure
pass-through shell:

- if the instantiated children carry sequential state, the wrapper gets
  a shared clock and the reset required by any child that declares one;
- each emitted child data input becomes a wrapper input (prefixed with the
  instance name), unless a later sibling input is routed from an
  earlier sibling instance output;
- every instantiated child output is still available as a real
  `Node::InstanceOutput` leaf in the parent IR;
- both wrapper and recursive parents now also expose a real
  combinational sibling-routing surface via
  `hierarchy_sibling_route_prob`, so later child inputs may bind from
  earlier sibling outputs through the same dep-bearing width-adaptation
  machinery used elsewhere in the generator;
- both lanes can also route a later child input through local parent
  flops via `hierarchy_registered_sibling_route_prob`. The default D
  source is an earlier sibling output; later routes may also use an
  earlier parent-local Q as the next flop's D source, creating a
  multi-stage registered child-to-child chain. The route stays separate
  from direct combinational sibling routing. When
  `hierarchy_parent_cone_instance_prob` also fires, the same direct
  registered route can use a helper instance output as the parent-flop
  D source;
- both lanes can also route a later child input through parent-local
  combinational logic over the full available parent source pool and
  then one local parent flop via
  `hierarchy_registered_child_input_cone_prob`. This route is separate
  from direct registered sibling routing because its flop D input is
  parent-composed logic, not a direct sibling output, and it can mix
  parent data inputs with sibling child outputs when both supports are
  live. Later registered parent-composed routes can also chain through
  earlier parent-local Qs when those are already available;
- both lanes can also bind child data inputs through parent-local
  combinational cones via `hierarchy_child_input_cone_prob`. Those
  cones are built over already-available parent sources: parent data
  inputs, earlier sibling instance outputs, and earlier parent-side
  route gates;
- both lanes can also instantiate helper children as internal sources
  for parent-composed child-input cones, direct sibling routes, direct
  registered sibling-route D inputs, registered child-input D cones,
  and parent-output cones via `hierarchy_parent_cone_instance_prob`.
  Helper instances are separate from planned child slots, their outputs
  can be routed directly, through parent combinational logic, or through
  one parent-local flop into later child inputs
  or parent outputs, and `max_parent_cone_instances_per_module`
  controls how many such helpers one parent may allocate. Parent-output
  composition can spend multiple helpers from that budget directly, and
  can route the required helper source through parent-local state when
  `hierarchy_parent_flop_prob` is enabled. Parent-composed child-input
  cones can also register a required helper source first, then consume
  the helper Q in unregistered parent logic. If a required helper-backed
  unregistered child-input cone would otherwise lack parent-port
  dependencies, the generator can add a parent-port companion so the
  same binding proves helper and parent-port mixed support, including
  when the helper support is consumed through a parent-local helper Q;
- both parent output cones and parent-composed child-input cones may
  now emit local parent flops when `hierarchy_parent_flop_prob` is
  non-zero. The default is `0.0`, so the hierarchy layer stays
  combinational unless the caller explicitly enables parent state;
- top outputs are now built from the full parent source pool by the
  existing cone builder, then repaired after finalization so every
  output retains child-output support and, when parent data inputs are
  live, can also carry parent-port support; and
- unused child outputs are left explicitly unconnected at the instance
  site (`.port()`) instead of being forced into fake top-level
  pass-throughs.

When cleanup removes a constant selector, an output may be left with
only child support. The parent-output repair can add a live parent
input to that branch. For example, on-demand seed 11 exposes a branch
driven by the complement of a child output. The repair adds the low
twelve bits of `u_0__i_2` to that branch and keeps its twelve-bit output
interface.

The clock follows sequential state up the instantiated ancestor chain.
The reset follows the children that declare one and the parent's own
reset-defined state. A clock-only child receives its clock and data ports
through the same binding rule used by parent-cone helpers. For example,
a leaf that captures `d` on `clk` can share `clk` with a sibling that
uses `rst_n`. The parent binds `rst_n` to the sibling's reset port.

So the current hierarchy slice is **real** but also **honest**: parent
modules are real parent-side composition layers over child outputs,
combinational by default and optionally stateful when requested. They
can now mix parent data inputs into parent outputs while preserving
child-output support, mix shallow and deep branches in one recursive
tree, route later child inputs from earlier sibling outputs directly or
through one parent-local flop, compose child input bindings through
parent-local logic, instantiate helper children as parent-cone sources,
use those helpers as direct sibling child-input sources or direct
registered sibling-route D sources, force those helper children into
parent-output composition, spend the
per-parent helper budget through parent-output-only composition, and
route parent-composed helper child inputs through parent-local state,
mix helper output support with parent-port support in the same
unregistered parent-composed child-input binding, mix helper-through-state
support with parent-port support in the same unregistered
parent-composed child-input binding, and add local parent
flops. Hierarchy-aware identity and dedup are a separate layer
described below.

## Choosing a hierarchy routing surface

For casual use, the important choice is whether the parent should only
wire children together, build combinational parent logic, or introduce
parent-local state. The defaults keep hierarchy mostly combinational.
The registered and local-parent-flop routes are opt-in so a user can
ask for state deliberately.

For advanced users and developers, each surface has a corresponding
metric contract. Those metrics are what the `tool_matrix` Phase 4 gate
uses to prove that a matrix did more than merely set a knob.

| Goal | Main knob | Shape produced | Metrics to inspect |
| ---- | --------- | -------------- | ------------------ |
| Bind later child inputs from earlier sibling outputs | `hierarchy_sibling_route_prob` | earlier child output -> later child input | `child_input_bindings_from_instance_outputs`, `instance_output_child_input_binding_fraction`, `top_instance_output_child_input_binding_fraction` |
| Let direct sibling routes use a helper child source | `hierarchy_sibling_route_prob` + `hierarchy_parent_cone_instance_prob` | helper child output -> later child input | `child_input_bindings_from_instance_outputs`, `child_input_bindings_from_parent_cone_instances`, `parent_cone_instance_child_input_binding_fraction`, `top_parent_cone_instance_child_input_binding_fraction` |
| Bind later child inputs through parent combinational logic | `hierarchy_child_input_cone_prob` | parent source(s) -> parent logic -> later child input | `child_input_bindings_from_parent_composed_logic`, `parent_composed_child_input_binding_fraction`, `top_parent_composed_child_input_binding_fraction` |
| Let parent-composed child-input cones instantiate a helper child source | `hierarchy_parent_cone_instance_prob` | helper child output -> parent logic -> later child input | `top_parent_cone_instances`, `hierarchy_parent_cone_instances`, `child_input_bindings_from_parent_cone_instances`, `parent_cone_instance_child_input_binding_fraction`, `top_parent_cone_instance_child_input_binding_fraction` |
| Let parent-composed helper child-input cones also mix parent data-port support | `hierarchy_child_input_cone_prob` + `hierarchy_parent_cone_instance_prob` | helper child output + parent port -> parent logic -> later child input | `child_input_bindings_from_parent_cone_instance_mixed_support`, `top_child_input_bindings_from_parent_cone_instance_mixed_support`, `parent_cone_instance_mixed_support_child_input_binding_fraction`, `top_parent_cone_instance_mixed_support_child_input_binding_fraction` |
| Let parent-output cones instantiate a helper child source | `hierarchy_parent_cone_instance_prob` | helper child output -> parent logic -> parent output | `top_outputs_reaching_parent_cone_instances`, `hierarchy_outputs_reaching_parent_cone_instances`, `top_parent_cone_instance_output_fraction`, `hierarchy_parent_cone_instance_output_fraction` |
| Let parent-output helper cones also mix parent data-port support | `hierarchy_parent_cone_instance_prob` | helper child output + parent port -> parent logic -> parent output | `top_outputs_reaching_parent_cone_instance_mixed_support`, `hierarchy_outputs_reaching_parent_cone_instance_mixed_support`, `top_parent_cone_instance_mixed_support_output_fraction`, `hierarchy_parent_cone_instance_mixed_support_output_fraction` |
| Route parent-output helper sources through parent-local state | `hierarchy_parent_cone_instance_prob` + `hierarchy_parent_flop_prob` | helper child output -> parent flop -> parent logic -> parent output | `top_outputs_reaching_parent_cone_instances_through_parent_flops`, `hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops`, `top_parent_cone_instance_flop_output_fraction`, `hierarchy_parent_cone_instance_flop_output_fraction` |
| Route parent-composed helper child inputs through parent-local state | `hierarchy_child_input_cone_prob` + `hierarchy_parent_cone_instance_prob` + `hierarchy_parent_flop_prob` | helper child output -> parent flop -> parent logic -> later child input | `child_input_bindings_from_parent_cone_instances_through_parent_flops`, `top_child_input_bindings_from_parent_cone_instances_through_parent_flops`, `parent_cone_instance_flop_child_input_binding_fraction`, `top_parent_cone_instance_flop_child_input_binding_fraction` |
| Route parent-composed helper child inputs through parent-local state and also mix parent data-port support | `hierarchy_child_input_cone_prob` + `hierarchy_parent_cone_instance_prob` + `hierarchy_parent_flop_prob` | helper child output -> parent flop -> parent logic + parent port -> later child input | `child_input_bindings_from_parent_cone_instance_flop_mixed_support`, `top_child_input_bindings_from_parent_cone_instance_flop_mixed_support`, `parent_cone_instance_flop_mixed_support_child_input_binding_fraction`, `top_parent_cone_instance_flop_mixed_support_child_input_binding_fraction` |
| Allow more helper children per parent | `max_parent_cone_instances_per_module` | multiple helper child outputs -> parent logic | `max_parent_cone_instances_per_internal_module`, `top_parent_cone_instances`, `hierarchy_parent_cone_instances` |
| Bind later child inputs through one parent flop | `hierarchy_registered_sibling_route_prob` | earlier child output -> parent flop -> later child input | `child_input_bindings_from_registered_instance_outputs`, `registered_instance_output_child_input_binding_fraction`, `top_registered_instance_output_child_input_binding_fraction` |
| Chain direct registered sibling routes through earlier parent state | `hierarchy_registered_sibling_route_prob` | earlier child output -> parent flop -> later parent flop -> later child input | `child_input_bindings_from_registered_multistage_instance_outputs`, `top_child_input_bindings_from_registered_multistage_instance_outputs`, `registered_multistage_instance_output_child_input_binding_fraction`, `top_registered_multistage_instance_output_child_input_binding_fraction` |
| Let direct registered sibling routes use a helper child source | `hierarchy_registered_sibling_route_prob` + `hierarchy_parent_cone_instance_prob` | helper child output -> parent flop -> later child input | `child_input_bindings_from_registered_instance_outputs`, `child_input_bindings_from_registered_parent_cone_instances`, `registered_parent_cone_instance_child_input_binding_fraction`, `top_registered_parent_cone_instance_child_input_binding_fraction` |
| Chain direct registered sibling helper routes through earlier parent state | `hierarchy_registered_sibling_route_prob` + `hierarchy_parent_cone_instance_prob` | helper child output -> parent flop -> later parent flop -> later child input | `child_input_bindings_from_registered_multistage_parent_cone_instances`, `top_child_input_bindings_from_registered_multistage_parent_cone_instances`, `registered_multistage_parent_cone_instance_child_input_binding_fraction`, `top_registered_multistage_parent_cone_instance_child_input_binding_fraction` |
| Bind later child inputs through registered parent-composed logic | `hierarchy_registered_child_input_cone_prob` | parent source(s), optionally including earlier parent Q -> parent logic -> parent flop -> later child input | `child_input_bindings_from_registered_parent_composed_logic`, `registered_parent_composed_child_input_binding_fraction`, `child_input_bindings_from_registered_mixed_support`, `registered_mixed_support_child_input_binding_fraction`, `child_input_bindings_from_registered_multistage_parent_composed_logic`, `registered_multistage_parent_composed_child_input_binding_fraction` |
| Let registered parent-composed child-input D cones instantiate a helper child source | `hierarchy_registered_child_input_cone_prob` + `hierarchy_parent_cone_instance_prob` | helper child output -> parent logic -> parent flop -> later child input | `child_input_bindings_from_registered_parent_cone_instances`, `top_child_input_bindings_from_registered_parent_cone_instances`, `registered_parent_cone_instance_child_input_binding_fraction`, `top_registered_parent_cone_instance_child_input_binding_fraction` |
| Let registered parent-composed helper D cones also mix parent data-port support | `hierarchy_registered_child_input_cone_prob` + `hierarchy_parent_cone_instance_prob` | helper child output + parent port -> parent logic -> parent flop -> later child input | `child_input_bindings_from_registered_parent_cone_instance_mixed_support`, `top_child_input_bindings_from_registered_parent_cone_instance_mixed_support`, `registered_parent_cone_instance_mixed_support_child_input_binding_fraction`, `top_registered_parent_cone_instance_mixed_support_child_input_binding_fraction` |
| Chain registered parent-composed helper routes through earlier parent state | `hierarchy_registered_child_input_cone_prob` + `hierarchy_parent_cone_instance_prob` | helper child output -> parent flop -> later parent logic -> later parent flop -> later child input | `child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances`, `top_child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances`, `registered_multistage_parent_composed_parent_cone_instance_child_input_binding_fraction`, `top_registered_multistage_parent_composed_parent_cone_instance_child_input_binding_fraction` |
| Allow parent cones to contain local flops | `hierarchy_parent_flop_prob` | parent source(s) -> parent cone with local flop(s) -> output or child input | `hierarchy_parent_local_flops`, `internal_module_occurrences_with_local_flops`, `top_local_flops`, `child_input_bindings_from_parent_flops` |

The registered parent-composed route now uses the full available parent
source pool. When both supports are live, the D side of the parent flop
can depend on parent data ports and sibling child outputs at the same
time. That is why the book distinguishes the broader
`registered_parent_composed_*` counters from the stricter
`registered_mixed_support_*` counters: the first proves registered
parent logic exists; the second proves that registered parent logic
actually mixed parent-port and child-output support.

The same route can also chain through earlier parent-local flops. In
that case the next registered D cone contains a prior parent Q and then
allocates a new parent flop for the child input. The
`registered_multistage_parent_composed_*` counters are the proof that
this first multi-stage registered parent-composed pattern appeared.

Direct registered sibling routing can chain too. In that narrower
shape, a later registered sibling route chooses an earlier parent-local
Q as the next flop's D source without inserting parent-composed logic.
The `registered_multistage_instance_output_*` counters prove that
registered child-to-child chain separately from the broader
parent-composed route above.

The direct registered helper route can chain in the same narrow form.
With a one-helper budget, the first registered sibling route can seed a
parent-local Q from a helper output, and later registered sibling routes
can reuse that Q as their next D source. The
`registered_multistage_parent_cone_instance_*` counters prove that
helper-sourced multi-stage route without conflating it with registered
parent-composed logic.

The parent-cone helper-instance route is separate from planned child
slots. It is opt-in, defaults to `0.0`, and the helper budget defaults
to one helper child per parent. Raise
`max_parent_cone_instances_per_module` to let the same parent allocate
multiple helper children; set it to `0` to suppress helper allocation
even when the probability fires. The budget is local to each parent, so
recursive designs can have `hierarchy_parent_cone_instances` above the
configured value across multiple internal modules. Use
`max_parent_cone_instances_per_internal_module` to verify the local
budget actually appeared.

Parent-output helper collection is intentionally output-proven. It
collects helper sources before building parent-output roots and then
selects a required helper source per output. For helper instances
created by this route, the helper child inputs are bound from
non-helper parent sources so `child_input_bindings_from_parent_cone_instances`
can remain zero in the focused output-only proof.
When `hierarchy_parent_flop_prob` is enabled, that required helper
source may be registered into parent-local state before the parent
output cone consumes it. The dedicated metrics
`top_outputs_reaching_parent_cone_instances_through_parent_flops` and
`hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops`
prove that the output route passed through parent-local state rather
than only through combinational parent logic.

Parent-composed child-input helper routing has its own stateful lane.
When `hierarchy_child_input_cone_prob`,
`hierarchy_parent_cone_instance_prob`, and `hierarchy_parent_flop_prob`
are all active, a required helper output may first be registered into a
parent-local Q and then combined with the unregistered child-input
parent logic. This produces a different shape from registered
child-input routing: the final child binding is parent-composed logic,
not a flop Q. Use
`child_input_bindings_from_parent_cone_instances_through_parent_flops`
and `parent_cone_instance_flop_child_input_binding_fraction` to prove
that helper-through-state path without conflating it with
`child_input_bindings_from_registered_parent_cone_instances`.

The same stateful child-input helper route can also prove mixed parent
support. In that shape, the child input remains an unregistered
parent-composed binding, but the helper support enters through a
parent-local Q and the final binding also depends on a parent data port.
Use `child_input_bindings_from_parent_cone_instance_flop_mixed_support`
and `parent_cone_instance_flop_mixed_support_child_input_binding_fraction`
to prove that stricter helper-through-state plus parent-port overlap
without conflating it with the registered helper mixed-support route.

Unregistered parent-composed helper child-input routing also has a
mixed-support lane. When `hierarchy_child_input_cone_prob` and
`hierarchy_parent_cone_instance_prob` are active, a required helper
output can be combined with parent-port support in the final
parent-composed child-input binding without inserting a parent-local
flop. Use
`child_input_bindings_from_parent_cone_instance_mixed_support` and
`parent_cone_instance_mixed_support_child_input_binding_fraction` to
prove the helper output and parent-port support appeared in the same
unregistered binding. The registered helper mixed-support counters stay
separate and require the final binding to be a `FlopQ`.

When helper placement combines with `hierarchy_sibling_route_prob`, the
helper output can be used directly as the later child input source. This
keeps the route unregistered; the registered helper counters remain zero
unless a parent-local flop is actually inserted.

When helper placement combines with
`hierarchy_registered_sibling_route_prob`, the helper output can be used
directly as the registered route's D source before the parent-local
flop. When helper placement combines with
`hierarchy_registered_child_input_cone_prob`, the helper output is
folded into the registered route's D cone before the final parent-local
flop. The plain `child_input_bindings_from_parent_cone_instances`
counter includes combinational and registered helper-sourced
child-input bindings; the stricter
`child_input_bindings_from_registered_parent_cone_instances` counter
proves the helper source appeared specifically on the registered D side,
whether the route came through direct registered sibling routing or
registered parent-composed logic.
When the registered parent-composed helper D cone also carries parent
data-port support, use
`child_input_bindings_from_registered_parent_cone_instance_mixed_support`
and
`registered_parent_cone_instance_mixed_support_child_input_binding_fraction`
to prove the helper source and parent-port support appeared in the same
registered D cone.

## Current IR shape

Hierarchy now lives directly in the circuit IR:

```rust,ignore
pub struct Design {
    pub top: String,
    pub modules: Vec<Module>,
}

pub struct Module {
    // ...
    pub instances: Vec<Instance>,
}

pub enum InstanceRole {
    PlannedChild,
    ParentCone,
}

pub struct Instance {
    pub id: InstanceId,
    pub name: String,
    pub module: String,
    pub role: InstanceRole,
    pub inputs: Vec<(PortId, NodeId)>,
}

pub enum Node {
    // existing leaf forms ...
    InstanceOutput { instance: InstanceId, port: PortId, width: u32 },
}
```

Two details matter:

1. `Instance.inputs` are keyed by the **child's input port ids**.
   Design validation checks that every emitted child input is bound
   exactly once and at the right width.
2. `Node::InstanceOutput` is a real node kind and now carries a real
   leaf-variable identity in dependency tracking, so parent modules can
   build new cones over child outputs instead of treating them as
   emitter-only wiring.

## Design validation

Local module validation still exists, but hierarchy needs a second
layer:

```rust,ignore
pub fn validate_design(d: &Design) -> Result<(), DesignValidateError>
```

The design-level validator checks:

- the top module exists,
- module names are unique,
- every module passes local validation,
- every instance references a real child module,
- each portless instance references a child that emits without a port list,
- planned data-input and output widths match the emitted interface,
- every child emitted input is bound exactly once,
- every referenced child output node names a real child output port at
  the right width, with at most one exposure of that port per instance,
- widths match at every binding/exposure point, and
- the module graph is acyclic.

For example, binding a four-bit parent signal to an eight-bit child
input reports `ChildInputWidthMismatch`. A child output may remain open.
If module `a` instantiates `b` and `b` also instantiates `a`, validation
reports `CyclicHierarchy`.

That separation is deliberate. `validate(&Module)` guards one module's
internal circuit invariants. `validate_design(&Design)` guards the
cross-module contract.

With `--metrics` on a single hierarchy run, the CLI writes the design
metrics object to stderr first, followed by one metrics object per
module. The RTL goes to stdout. When reading stderr programmatically,
decode the objects in order.

The contributor probe below reads the seed windows, strategies and
metrics from five native tests for sibling routes, parent-composed
routes, their registered forms and parent-local flops.

<!-- book-test: skip — this contributor command uses a prebuilt local release binary -->
```bash
python3 scripts/category_coverage_margin.py --hierarchy --seeds 64
```

In the recorded run, all 20 test and strategy pairs reached their
target at seed zero. Each native test has a 32-seed window, so the
measured margin was 31 seeds. The tests also validate the design graph
and check that the corresponding top-level metrics are consistent.

## Emission model

The emitter now has three entry points:

```rust,ignore
to_sv(&Module)
to_sv_in_design(&Module, &Design)
to_sv_design(&Design)
```

`to_sv(&Module)` remains the leaf-only path. Hierarchical modules must
be emitted with design context so child modules can be resolved and
instantiation wiring can be rendered.

Directory output in hierarchy mode defaults to:

- one `.sv` file per module in the design, and
- a `manifest.json` whose top-level payload uses `designs: [...]`
  rather than the old flat `modules: [...]` list.

Select [grouped design files](#grouped-design-files) to write all module
definitions of each hierarchy together.

The streaming manifest records each design after its files finish
writing. If a later design fails, the writer closes and flushes the
completed records, then returns the generation or file error.
The same rule applies to flat module output.

Module names come from one generator-global sequence. That matters for
`--count N --out DIR`: every leaf, intermediate parent, top parent, and
later design in the same run gets a fresh `mod_<seed>_<index>` name, so
multi-file hierarchy output does not overwrite an earlier module
definition.

Each design entry now carries both:

- `hierarchy` facts (leaf count, child-instance count, reuse /
  under-instantiation flags), and
- exact per-design `metrics` describing composition quality directly.

Those design metrics are the intended trust surface for the current
Phase 4 slice. They let you judge hierarchy quality without opening the
emitted `.sv`, including:

- library size vs instantiated child count,
- unique-instantiated-module count and unused-library count,
- reuse / coverage ratios,
- top interface shape,
- direct-pass-through vs parent-composed top-output counts,
- parent-port-composed output counts and fractions
  (`top_parent_port_composed_outputs`,
  `hierarchy_parent_port_composed_outputs`,
  `top_parent_port_composed_output_fraction`,
  `hierarchy_parent_port_composed_output_fraction`,
  `top_parent_port_composed_outputs_through_parent_flops`,
  `hierarchy_parent_port_composed_outputs_through_parent_flops`,
  `top_parent_port_composed_parent_flop_output_fraction`,
  `hierarchy_parent_port_composed_parent_flop_output_fraction`),
- whether top outputs actually depend on child outputs at all,
- average / maximum child-output support per top output,
- child-input provenance
  (`child_input_bindings_from_parent_ports`,
  `child_input_bindings_from_instance_outputs`,
  `child_input_bindings_from_mixed_support`,
  `top_child_input_bindings_from_mixed_support`,
  `child_input_bindings_from_constants`,
  `child_input_bindings_from_parent_composed_logic`,
  `child_input_bindings_from_parent_flops`,
  `child_input_bindings_from_registered_instance_outputs`,
  `child_input_bindings_from_registered_sibling_mixed_support`,
  `top_child_input_bindings_from_registered_sibling_mixed_support`,
  `child_input_bindings_from_registered_parent_composed_logic`,
  `child_input_bindings_from_registered_mixed_support`,
  `child_input_bindings_from_registered_multistage_parent_composed_logic`,
  `child_input_bindings_from_registered_multistage_instance_outputs`,
  `child_input_bindings_from_registered_multistage_parent_cone_instances`,
  `child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances`,
  `child_input_bindings_from_parent_cone_instances`,
  `child_input_bindings_from_parent_cone_instances_through_parent_flops`,
  `child_input_bindings_from_registered_parent_cone_instances`,
  `top_child_input_bindings_from_registered_parent_cone_instances`,
  `child_input_bindings_from_registered_parent_cone_instance_mixed_support`,
  `top_child_input_bindings_from_registered_parent_cone_instance_mixed_support`,
  `child_input_bindings_from_parent_cone_instance_mixed_support`,
  `top_child_input_bindings_from_parent_cone_instance_mixed_support`,
  `child_input_bindings_from_parent_cone_instance_flop_mixed_support`,
  `top_child_input_bindings_from_parent_cone_instance_flop_mixed_support`,
  `top_child_input_bindings_from_parent_cone_instances`),
- hierarchy- and top-level sibling-routing fractions
  (`instance_output_child_input_binding_fraction`,
  `top_instance_output_child_input_binding_fraction`),
- hierarchy- and top-level parent-composed child-input fractions
  (`parent_composed_child_input_binding_fraction`,
  `top_parent_composed_child_input_binding_fraction`),
- hierarchy- and top-level parent-flop child-input fractions
  (`parent_flop_child_input_binding_fraction`,
  `top_parent_flop_child_input_binding_fraction`),
- hierarchy- and top-level registered sibling-route fractions
  (`registered_instance_output_child_input_binding_fraction`,
  `top_registered_instance_output_child_input_binding_fraction`),
- hierarchy- and top-level direct registered sibling mixed-support
  route fractions
  (`registered_sibling_mixed_support_child_input_binding_fraction`,
  `top_registered_sibling_mixed_support_child_input_binding_fraction`),
- hierarchy- and top-level multi-stage registered sibling-route
  fractions
  (`registered_multistage_instance_output_child_input_binding_fraction`,
  `top_registered_multistage_instance_output_child_input_binding_fraction`),
- hierarchy- and top-level multi-stage registered helper-sourced route
  fractions
  (`registered_multistage_parent_cone_instance_child_input_binding_fraction`,
  `top_registered_multistage_parent_cone_instance_child_input_binding_fraction`),
- hierarchy- and top-level multi-stage registered parent-composed
  helper-sourced route fractions
  (`registered_multistage_parent_composed_parent_cone_instance_child_input_binding_fraction`,
  `top_registered_multistage_parent_composed_parent_cone_instance_child_input_binding_fraction`),
- hierarchy- and top-level registered parent-composed route fractions
  (`registered_parent_composed_child_input_binding_fraction`,
  `top_registered_parent_composed_child_input_binding_fraction`),
- hierarchy- and top-level registered mixed-support route fractions
  (`registered_mixed_support_child_input_binding_fraction`,
  `top_registered_mixed_support_child_input_binding_fraction`),
- hierarchy- and top-level multi-stage registered mixed-support route
  fractions
  (`registered_multistage_mixed_support_child_input_binding_fraction`,
  `top_registered_multistage_mixed_support_child_input_binding_fraction`),
- hierarchy- and top-level multi-stage registered parent-composed route
  fractions
  (`registered_multistage_parent_composed_child_input_binding_fraction`,
  `top_registered_multistage_parent_composed_child_input_binding_fraction`),
- hierarchy- and top-level parent-cone helper-instance route fractions
  (`parent_cone_instance_child_input_binding_fraction`,
  `top_parent_cone_instance_child_input_binding_fraction`),
- hierarchy- and top-level parent-cone helper mixed-support child-input
  fractions
  (`parent_cone_instance_mixed_support_child_input_binding_fraction`,
  `top_parent_cone_instance_mixed_support_child_input_binding_fraction`),
- hierarchy- and top-level parent-composed helper-through-state
  child-input fractions
  (`parent_cone_instance_flop_child_input_binding_fraction`,
  `top_parent_cone_instance_flop_child_input_binding_fraction`),
- hierarchy- and top-level parent-composed helper-through-state
  mixed-support child-input fractions
  (`parent_cone_instance_flop_mixed_support_child_input_binding_fraction`,
  `top_parent_cone_instance_flop_mixed_support_child_input_binding_fraction`),
- hierarchy- and top-level registered parent-cone helper route fractions
  (`registered_parent_cone_instance_child_input_binding_fraction`,
  `top_registered_parent_cone_instance_child_input_binding_fraction`),
- hierarchy- and top-level registered parent-cone helper mixed-support
  route fractions
  (`registered_parent_cone_instance_mixed_support_child_input_binding_fraction`,
  `top_registered_parent_cone_instance_mixed_support_child_input_binding_fraction`),
- hierarchy- and top-level parent-cone helper-instance output support
  (`hierarchy_outputs_reaching_parent_cone_instances`,
  `top_outputs_reaching_parent_cone_instances`,
  `hierarchy_parent_cone_instance_output_fraction`,
  `top_parent_cone_instance_output_fraction`,
  `hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops`,
  `top_outputs_reaching_parent_cone_instances_through_parent_flops`,
  `hierarchy_parent_cone_instance_flop_output_fraction`,
  `top_parent_cone_instance_flop_output_fraction`,
  `hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops_with_mixed_support`,
  `top_outputs_reaching_parent_cone_instances_through_parent_flops_with_mixed_support`,
  `hierarchy_parent_cone_instance_flop_mixed_support_output_fraction`,
  `top_parent_cone_instance_flop_mixed_support_output_fraction`),
- parent-cone helper-instance counts
  (`hierarchy_parent_cone_instances`, `top_parent_cone_instances`,
  `max_parent_cone_instances_per_internal_module`),
- local parent-state counts
  (`hierarchy_parent_local_flops`,
  `internal_module_occurrences_with_local_flops`,
  `top_local_flops`),
- control fanout to child instances,
- weighted child interface / node / flop load, and
- per-definition instantiation histograms,
- realized leaf depth / module depth,
- leaf-occurrence depth histogram,
- module-definition and module-occurrence depth histograms, and
- child-instance histograms plus per-depth instance-slot totals, and
- per-parent-depth branching summaries
  (`avg/min/max_child_instances_by_parent_depth`).

## Why the first slice started wrapper-only

This was a deliberate engineering choice, not a half-finished accident.

The original wrapper slice bought several important things immediately:

- real multi-module emitted RTL,
- real elaboration pressure in Verilator/Yosys,
- real design-aware validation and emission APIs, and
- a clean boundary above the leaf kernel instead of folding hierarchy
  into `generate_leaf_module`.

It also keeps the open work honest. The following is **not** live yet:

- hierarchy-aware `NodeId` identity/factorization.

What **is** now live beyond the original smoke is the repo-owned Phase 4
hierarchy gate. The latest full downstream-clean bank is:

- `anvil-tool-matrix-phase4-hierarchy-r87/tool_matrix_report.json`
- `210` scenarios
- `4` designs/scenario
- `840` total designs
- `coverage_gaps = []`
- `Verilator 840/0`
- `Yosys without-abc 840/0`
- `Yosys with-abc 840/0`
- `saw_recursive_multiple_parent_cone_instances_per_parent = true`
- `saw_recursive_multiple_parent_cone_instances_per_parent_child_inputs = true`
- `saw_recursive_multiple_parent_cone_instances_per_parent_through_flops = true`
- `saw_recursive_hierarchy_registered_mixed_support_routing = true`
- `saw_recursive_hierarchy_registered_multistage_routing = true`
- `saw_recursive_hierarchy_registered_multistage_mixed_support_routing = true`
- `saw_recursive_hierarchy_registered_multistage_sibling_routing = true`
- `saw_recursive_hierarchy_parent_cone_instance_flop_outputs = true`
- `saw_recursive_hierarchy_parent_cone_instance_outputs = true`
- `saw_recursive_hierarchy_parent_cone_instance_mixed_support_outputs = true`
- `saw_recursive_hierarchy_direct_sibling_parent_cone_instance_routing = true`
- `saw_recursive_hierarchy_direct_registered_sibling_parent_cone_instance_routing = true`
- `saw_recursive_hierarchy_registered_multistage_parent_cone_instance_routing = true`
- `saw_recursive_hierarchy_registered_multistage_parent_composed_parent_cone_instance_routing = true`
- `saw_recursive_hierarchy_registered_parent_composed_parent_cone_instance_routing = true`
- `saw_recursive_hierarchy_registered_parent_cone_instance_mixed_support_routing = true`
- `saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_routing = true`
- `saw_hierarchy_parent_cone_instance_flop_mixed_support_outputs = true`
- `saw_recursive_hierarchy_parent_cone_instance_flop_mixed_support_outputs = true`
- `saw_hierarchy_parent_cone_instance_mixed_support_routing = true`
- `saw_recursive_hierarchy_parent_cone_instance_mixed_support_routing = true`
- `saw_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing = true`
- `saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing = true`
- `saw_hierarchy_registered_sibling_mixed_support_routing = true`
- `saw_recursive_hierarchy_registered_sibling_mixed_support_routing = true`
- `saw_hierarchy_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_stateful_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_stateful_parent_composed_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_parent_local_flops = true`
- `saw_recursive_hierarchy_depth_3_parent_local_flops = true`
- `saw_recursive_hierarchy_depth_3_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_3_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_3_stateful_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_3_stateful_parent_composed_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_4_parent_local_flops = true`
- `saw_recursive_hierarchy_depth_4_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_4_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_4_stateful_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_4_stateful_parent_composed_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_5_parent_local_flops = true`
- `saw_recursive_hierarchy_depth_5_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_5_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_5_stateful_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_5_stateful_parent_composed_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_6_parent_local_flops = true`
- `saw_recursive_hierarchy_depth_6_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_6_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_6_stateful_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_6_stateful_parent_composed_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_7_parent_local_flops = true`
- `saw_recursive_hierarchy_depth_7_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_depth_7_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_7_stateful_parent_port_composed_outputs = true`
- `saw_recursive_hierarchy_depth_7_stateful_parent_composed_mixed_support_child_inputs = true`
- `saw_recursive_hierarchy_three_stage_registered_parent_composed_chain = true`
- `saw_recursive_parent_cone_helper_budget_5 = true`
- `saw_recursive_hierarchy_canonical_module_signature_diversity = true`
- `saw_design_with_structurally_duplicate_modules = true`
- `saw_recursive_hierarchy_module_dedup_active = true`

Enable structural module deduplication with `--hierarchy-module-dedup`
or `Config::hierarchy_module_dedup`. The Phase 4 closing matrix ran the
same duplicate-prone scenario with the knob off and on for each
construction strategy. With it off, five definitions contained six
duplicate pairs. With it on, two distinct definitions remained.

The dedup pass now also performs a conservative reachability cleanup.
It snapshots the modules reachable from the design top before dedup;
after a structural merge and instance-rewrite pass, any module that was
previously reachable but is no longer reachable is pruned. If the pass
finds no duplicate module signature, it leaves existing
under-instantiated library definitions alone. The reachability cleanup
also leaves modules that were already unreferenced before dedup alone;
those modules can still be merged only if they have duplicate structural
signatures. The cleanup removes definitions made dead by the merge
itself.

`hierarchy_module_dedup` requires matching local structure, resolved
child definitions and instance parameter bindings. Each iteration rewrites
merged child definitions to the survivor, so their parents can merge on
the next iteration. For example, two wrappers can wire identical ports
to memories with different internal read addresses. The wrappers keep
their separate definitions even when their local signatures match.
Different gate sequences also keep their separate structural identities,
including `input` versus `Not(Not(input))`.

The default-off `--hierarchy-semantic-module-dedup` control can merge
combinational modules with different structures if they prove equal.
It runs only when all of the following are true:

- the config knob is `true`;
- `identity_mode = node-id`;
- the effective `factorization_level` is `e-graph`;
- the candidate module is non-top, pure combinational, concrete (not
  parameterized or aggregate-projected), and state-free;
- the emitted data input interface matches by **port id and width**;
- the total emitted data-input support is at most 12 bits;
- the reachable output cone has at most 128 nodes and stays inside the
  current work budget; and
- every output is at most 128 bits.

There are two supported proof classes:

- instance-free pure-combinational modules; and
- bounded pure-combinational wrappers with at most 8 child instances,
  where every child is itself inside the semantic proof boundary and
  every instance has concrete, non-parameterized bindings.

Those two classes stay separate. ANVIL does not merge a leaf module with
a wrapper even if both compute the same function, and it skips any
semantic merge group containing an ancestor/descendant pair. That
conservative rule prevents a module-rewrite from accidentally creating a
hierarchy cycle.

The port-id requirement is load-bearing. Module dedup rewrites
`Instance.module` names but leaves parent-side `(port_id, node)`
bindings unchanged, so two modules with the same width sequence but
different public port IDs must not merge.

Within that boundary, ANVIL enumerates the bounded input truth table for
every output and uses the full proof as the merge key. This means
`out = in` and `out = ~~in` can collapse to one module definition even
though their canonical structural signatures differ:

```rust,ignore
use anvil::{Config, Generator, metrics};
use anvil::config::{FactorizationLevel, IdentityMode};

let mut cfg = Config {
    seed: 42,
    hierarchy_depth: 1,
    num_leaf_modules: 4,
    num_child_instances: 4,
    min_inputs: 1, max_inputs: 1,
    min_outputs: 1, max_outputs: 1,
    min_width: 1, max_width: 1,
    max_depth: 1,
    terminal_reuse_prob: 1.0,
    constant_prob: 0.0,
    identity_mode: IdentityMode::NodeId,
    factorization_level: FactorizationLevel::EGraph,
    ..Config::default()
};

let off = metrics::compute_design(&Generator::new(cfg.clone()).generate_design());
assert!(off.num_semantically_duplicate_module_pairs > 0);

cfg.hierarchy_semantic_module_dedup = true;
let on = metrics::compute_design(&Generator::new(cfg).generate_design());
assert_eq!(on.num_semantically_duplicate_module_pairs, 0);
assert!(on.num_modules < off.num_modules);
```

Unsupported candidates are skipped, not partially simplified.
Sequential modules, memories, FSMs, parameterized templates,
aggregate-projected modules, mismatched interfaces, wider input-support
cases, larger cones, wrappers with too many instances, wrappers whose
children are outside the proof boundary, and ancestor/descendant merge
groups remain distinct unless the structural dedup pass matches their local
structure and child bindings.

`DesignMetrics.semantic_module_signatures` records a compact
deterministic hash of each module's bounded semantic proof (`null` for
modules outside the boundary), and
`num_semantically_duplicate_module_pairs` records how many proof-equal
module pairs remain in the emitted design.

The default-off `--hierarchy-sequential-module-dedup` control can merge
stateful leaf modules. It runs
under the same `node-id` / `e-graph` gate, after the structural and
combinational module-dedup passes, and lifts the "skip stateful modules"
boundary above for **stateful flops-only leaf modules** — proving two of
them observationally equivalent by a bounded *cross-module* bisimulation
rather than a truth table (memories, FSMs, child instances, parameters,
aggregates, multiple clock domains, and resetless flops stay excluded as
named boundaries). It is the sequential generalization of the
combinational pass (the zero-flop case *is* the combinational one); the
full proof discipline lives in
[Factorization §9b](factorization.md#9b-opt-in-whole-module-sequential-equivalence-hierarchy_sequential_module_dedup-node-id--effective-e-graph).
`DesignMetrics.sequential_module_proof_signatures` +
`num_sequentially_duplicate_module_pairs` mirror the combinational metric
pair, and the count is derived from the same grouping the pass uses.

The `phase4_hier1_structurally_duplicate_modules` scenario generates
duplicate definitions using one input, one output, width one, maximum
depth one and `terminal_reuse_prob = 1.0`. It leaves hierarchy-routing
probabilities at zero to exercise structural signatures on equivalent
leaf definitions. The recorded `r86` run established that the planner
can generate this case.

The earlier `r85` bank lands the first slice of hierarchy-aware identity by
adding per-module canonical signatures
(`DesignMetrics.canonical_module_signatures`,
`num_distinct_module_signatures`,
`num_structurally_duplicate_module_pairs`). The hash covers port shape,
node sequence, drive structure, flop structure, and instance interfaces
but intentionally excludes `instance.module` / `instance.name`, so
structurally-identical Modules with distinctly-named children share a
signature. Explicit domains and alternate reset forms include their
control bindings, reset kind, reset value, and assertion level in the
hash. The default implicit active-low asynchronous form with a zero
reset value keeps its established signature. The earlier focus scenario
`phase4_recur_d2_canonical_module_signatures` per construction strategy
anchors the instrumentation in the matrix.

Current signatures also cover each memory's dimensions and bound inputs,
and each FSM's clock and reset binding, encoding, selector, transitions and
emitted output table. Structural dedup preserves children with different
memory read addresses or different FSM output tables. Two children with
identical state definitions can still share one module definition.

The earlier `r84` bank extends the helper-budget axis above the previous
budget-3 baseline. The focus scenario
`phase4_recur_d2_parent_cone_instance_budget5` per construction strategy
uses depth 2, 4,4 child instances, and
`max_parent_cone_instances_per_module = 5` so a non-top internal parent
has ~8 child-input decision sites — enough demand to fully saturate the
budget-5 allocation per parent.

The earlier `r83` bank opens a chain-depth axis above the closed
depth-3..7 sweeps. The focus scenario
`phase4_recur_d3_registered_three_stage_parent_composed_chain` per
construction strategy uses depth 3, 4,4 child instances,
`max_flops_per_module = 128`, and `max_depth = 8` to give the planner
room to construct registered parent-composed child-input bindings whose
D-cones chain through three or more parent-local flop stages below the
top parent without helper instances.

The earlier `r82` bank closes the depth-7 sweep by extending the axis
to the stateful unregistered parent-composed mixed-support child-input
surface (r77's depth-6 territory) at depth 7 with parent-flop
probability 1.0, a 64-flop budget per module, and
`hierarchy_child_input_cone_prob = 1.0`. The focus scenario
`phase4_recur_d7_stateful_parent_composed_mixed_support_child_input`
per construction strategy uses 2,2 child-instance bounds (same
calibration as r77/r79).

The earlier `r81` bank extended the depth-7 axis to the stateful
parent-port-composed parent-output surface (r76's depth-6 territory)
at depth 7 with parent-flop probability 1.0 and a 64-flop budget per
module. The focus scenario
`phase4_recur_d7_stateful_parent_port_composed_output` per construction
strategy uses 2,2 child-instance bounds.

The earlier `r80` bank extends the depth-7 axis to the unregistered
parent-port-composed parent-output surface (r75's depth-6 territory)
at depth 7. The new focus scenario
`phase4_recur_d7_parent_port_composed_output` per construction strategy
uses `2,2` child-instance bounds, isolating the surface across six
intermediate parent layers below the top with no helpers, no flops, and
no child-input cones.

The earlier `r79` bank extends the depth-7 axis to the unregistered
parent-composed mixed-support child-input surface (r74's depth-6
territory) at depth 7. The new focus scenario
`phase4_recur_d7_parent_composed_mixed_support_child_input` per
construction strategy uses `2,2` child-instance bounds (continuing the
calibration from depth 6).

The earlier `r78` bank opens the depth-7 axis on top of the closed depth-6
sweep, mirroring how r73 opened depth-6 above the closed depth-5
sweep, r68 opened depth-5 above depth-4, and r63 opened depth-4 above
depth-3. The new focus scenario `phase4_recur_d7_parent_state` per
construction strategy uses `min/max_hierarchy_depth = 7` and `2,2`
child-instance bounds, isolating the parent-flop surface across six
intermediate parent layers below the top.

The earlier `r77` bank closes the depth-6 sweep with the stateful unregistered
parent-composed mixed-support child-input surface (r72's depth-5
territory, r67's depth-4 territory, r62's depth-3 territory) at
depth 6. The new focus scenario
`phase4_recur_d6_stateful_parent_composed_mixed_support_child_input`
per construction strategy uses `2,2` child-instance bounds (mirroring
r74's calibration) with parent-composed child-input cones at probability
1.0, parent-flop probability 1.0, and a 64-flop budget per module. The
depth-6 axis now has all five mixed-support cells gated as first-class
coverage facts, mirroring closed depth-3 (r58..r62), depth-4
(r63..r67), and depth-5 (r68..r72) sweeps.

The earlier `r76` bank extends the depth-6 axis to the stateful
parent-port-composed parent-output surface (r71's depth-5 territory,
r66's depth-4 territory, r61's depth-3 territory) at depth 6. The new
focus scenario `phase4_recur_d6_stateful_parent_port_composed_output`
per construction strategy uses `2,2` child-instance bounds with
parent-flop probability 1.0 and a 64-flop budget per module, isolating
the surface across five intermediate parent layers below the top while
still excluding helpers, sibling routing, registered routing, and
parent-composed child-input cones.

The earlier `r75` bank extends the depth-6 axis to the unregistered
parent-port-composed parent-output surface (r70's depth-5 territory,
r65's depth-4 territory, r60's depth-3 territory) at depth 6. The new
focus scenario `phase4_recur_d6_parent_port_composed_output` per
construction strategy uses `2,2` child-instance bounds, isolating the
surface across five intermediate parent layers below the top with no
helpers, no sibling routing, no registered routing, no parent-composed
child-input cones, and no parent-local state.

The earlier `r74` bank extends the depth-6 axis to the unregistered
parent-composed mixed-support child-input surface (r69's depth-5
territory, r64's depth-4 territory, r59's depth-3 territory) at
depth 6. The new focus scenario
`phase4_recur_d6_parent_composed_mixed_support_child_input` per
construction strategy uses `2,2` child-instance bounds — a calibration
choice (depths 3-5 used `4,4` for mixed-support cells; at depth 6 the
`4,4` case grew the design to 1365 internal module occurrences and
pushed the downstream-clean gate beyond a safe slice). The 2,2
calibration still proves the mixed-support surface at exact depth 6
across five intermediate parent layers below the top.

The earlier `r73` bank opened the depth-6 axis on top of the closed
depth-5 sweep, mirroring how r68 opened depth-5 above the closed
depth-4 sweep and r63 opened depth-4 above the closed depth-3 sweep.
The focus scenario `phase4_recur_d6_parent_state` per construction
strategy uses `min/max_hierarchy_depth = 6` and `2,2` child-instance
bounds, isolating the parent-flop surface across five intermediate
parent layers below the top.

The earlier `r72` bank closed the depth-5 sweep with the stateful unregistered
parent-composed mixed-support child-input surface (r67's depth-4
territory, r62's depth-3 territory) at depth 5. The new focus scenario
`phase4_recur_d5_stateful_parent_composed_mixed_support_child_input`
per construction strategy uses `4,4` child-instance bounds with
parent-composed child-input cones at probability 1.0, parent-flop
probability 1.0, and a 64-flop budget per module, isolating the
surface across four intermediate parent layers below the top while
still excluding helpers, sibling routing, and registered routing. The
depth-5 axis now has all five mixed-support cells gated as first-class
coverage facts, mirroring the closed depth-3 (r58..r62) and depth-4
(r63..r67) sweeps.

The earlier `r71` bank extended the depth-5 axis to the stateful
parent-port-composed parent-output surface (r66's depth-4 territory,
r61's depth-3 territory) at depth 5. The focus scenario
`phase4_recur_d5_stateful_parent_port_composed_output` per construction
strategy uses `2,2` child-instance bounds with parent-flop probability
1.0 and a 64-flop budget per module, isolating the surface across four
intermediate parent layers below the top while still excluding helpers,
sibling routing, registered routing, and parent-composed child-input
cones.

The earlier `r70` bank extended the depth-5 axis to the unregistered
parent-port-composed parent-output surface (r65's depth-4 territory,
r60's depth-3 territory) at depth 5. The focus scenario
`phase4_recur_d5_parent_port_composed_output` per construction strategy
uses `2,2` child-instance bounds, isolating the surface across four
intermediate parent layers below the top with no helpers, no sibling
routing, no registered routing, no parent-composed child-input cones,
and no parent-local state.

The earlier `r69` bank extended the depth-5 axis to the unregistered
parent-composed mixed-support child-input surface (r64's depth-4
territory) at depth 5. The focus scenario
`phase4_recur_d5_parent_composed_mixed_support_child_input` per
construction strategy uses `4,4` child-instance bounds, isolating the
surface across four intermediate parent layers below the top.

The earlier `r68` bank opened the depth-5 axis on top of the completed
depth-4 sweep. The new focus scenario `phase4_recur_d5_parent_state` per
construction strategy uses `min/max_hierarchy_depth = 5` and `2,2`
child-instance bounds, isolating the parent-flop surface across four
intermediate parent layers below the top. It carries forward the
entire depth-4 sweep (r63–r67), the depth-3 sweep (r58–r62), the
underlying depth-2 mixed-support proofs, and the helper-route proofs.

The earlier `r67` bank closed the depth-4 sweep by extending coverage
to the stateful unregistered parent-composed mixed-support child-input
surface (r62's depth-3 territory) at depth 4. The new focus scenario
`phase4_recur_d4_stateful_parent_composed_mixed_support_child_input`
per construction strategy uses `4,4` child-instance bounds and
`hierarchy_parent_flop_prob = 1.0`, forcing unregistered parent-composed
child-input cones that mix parent ports + child outputs + parent-local
Qs across three intermediate parent layers below the top. The depth-4
sweep is now complete across all five mixed-support cells:
parent-flops (r63), no-state child-input mixed-support (r64), no-state
parent-output mixed-support (r65), stateful parent-output mixed-support
(r66), and stateful child-input mixed-support (r67).

The earlier `r66` bank extended the depth-4 axis to the stateful
parent-port-composed parent-output surface (r61's depth-3 territory)
at depth 4. The new focus scenario
`phase4_recur_d4_stateful_parent_port_composed_output` per construction
strategy uses `2,2` child-instance bounds and `hierarchy_parent_flop_prob = 1.0`,
forcing parent-output cones that mix parent ports + child outputs +
parent-local Qs across three intermediate parent layers below the top.

The earlier `r65` bank extended the depth-4 axis to the
parent-port-composed parent-output surface (r60's depth-3 territory)
at depth 4. The new
focus scenario `phase4_recur_d4_parent_port_composed_output` per
construction strategy uses `2,2` child-instance bounds, isolating
parent-output cones across three intermediate parent layers below the
top.

The earlier `r64` bank extended the depth-4 axis to the unregistered
parent-composed mixed-support child-input surface (r59's depth-3
territory) at depth 4. The new focus scenario
`phase4_recur_d4_parent_composed_mixed_support_child_input` per
construction strategy uses `4,4` child-instance bounds, isolating the
surface across three intermediate parent layers below the top.

The earlier `r63` bank opened the depth-4 axis on top of the completed
depth-3 sweep. The new focus scenario `phase4_recur_d4_parent_state` per
construction strategy uses `min/max_hierarchy_depth = 4` and `2,2`
child-instance bounds, isolating the parent-flop surface across three
intermediate parent layers below the top. It carries forward the entire
depth-3 sweep (r58–r62), the underlying depth-2 mixed-support proofs,
and the helper-route proofs.

The earlier `r62` bank closed the depth-3 push by pushing the recursive
non-top stateful parent-composed mixed-support child-input surface
(r56's depth-2 territory) to exact hierarchy depth 3 without helpers. The new
focus scenario `phase4_recur_d3_stateful_parent_composed_mixed_support_child_input`
per construction strategy uses `4,4` child-instance bounds and
`hierarchy_parent_flop_prob = 1.0`, forcing unregistered parent-composed
child-input cones that mix parent ports + child outputs + parent-local
Qs across two intermediate parent layers below the top without helpers,
sibling routing, or registered routing. It carries forward the r61
depth-3 stateful parent-port-composed gating, the r60 depth-3 no-state
parent-port-composed gating, the r59 depth-3 mixed-support child-input
gating, the r58 depth-3 parent-flop gating, and the underlying
depth-2 mixed-support proofs. The depth-3 push is now complete across
all four mixed-support cells.

The earlier `r61` bank pushed the recursive non-top stateful
parent-port-composed parent-output surface (r55's depth-2 territory) to
exact hierarchy depth 3 without helpers. The new focus scenario
`phase4_recur_d3_stateful_parent_port_composed_output` per construction
strategy uses `2,2` child-instance bounds and `hierarchy_parent_flop_prob = 1.0`,
forcing parent-output cones that mix parent ports + child outputs +
parent-local Qs across two intermediate parent layers below the top
without helpers, sibling routing, registered routing, or
parent-composed child-input cones. It carries forward the r60 depth-3
no-state parent-port-composed gating, the r59 depth-3 mixed-support
child-input gating, the r58 depth-3 parent-flop gating, and the
underlying depth-2 mixed-support proofs.

The earlier `r60` bank pushed the recursive non-top parent-port-composed
parent-output surface (r54's depth-2 territory) to exact hierarchy
depth 3 without helpers or state. The new focus scenario
`phase4_recur_d3_parent_port_composed_output` per construction strategy
uses `2,2` child-instance bounds and forces parent-output cones across
two intermediate parent layers below the top with helpers, sibling
routing, registered routing, parent-composed child-input cones, and
parent-local flops all disabled. It carries forward the r59 depth-3
mixed-support child-input gating, the r58 depth-3 parent-flop gating,
the r57 first-class parent-local-flop gating, and the underlying
depth-2 mixed-support proofs.

The earlier `r59` bank pushed the recursive non-top unregistered
parent-composed mixed-support child-input surface from exact depth 2
(r53) to exact depth 3 without helpers. The new focus scenario
`phase4_recur_d3_parent_composed_mixed_support_child_input` per
construction strategy uses `4,4` child-instance bounds (distinct from
r58's depth-3 / `2,2` parent-state shape) and forces hierarchy depth 3
across two intermediate parent layers below the top with mixed-support
child-input cones enabled. It carries forward the r58 depth-3
parent-flop gating, the r57 first-class parent-local-flop gating, the
r56 stateful parent-composed mixed-support child-input proof, and the
r53/r54/r55 underlying mixed-support proofs.

The earlier `r58` bank pushed the recursive parent-state surface from
exact depth 2 to exact depth 3. The new focus scenario
`phase4_recur_d3_parent_state` per construction strategy uses `2,2`
child-instance bounds (distinct from r57's depth-2 / `4,4` shape) and
forces hierarchy depth 3 across two intermediate parent layers below the
top. It carries forward the r57 first-class parent-local-flop gating,
the r56 stateful parent-composed mixed-support child-input proof, the
r55 stateful parent-port-composed output proof, and the r53 / r54
no-helper parent-composed and parent-output mixed-support proofs
underneath.

The earlier `r57` bank promoted recursive non-top parent-local flops to
a first-class gated coverage fact, with a dedicated focus scenario
`phase4_recur_d2_parent_state` per construction strategy that isolates
the parent-flop surface (no helpers, no sibling routing, no
parent-composed child-input cones).

The earlier `r56` bank extended the accumulated mixed-support evidence with
recursive non-top unregistered parent-composed child-input cones that
mix parent data ports, child outputs, and parent-local Qs without helper
instances, while carrying forward the r55 stateful parent-port-composed
parent-output proof, the r54 no-state parent-port-composed output proof,
and the r53 unregistered parent-composed mixed-support child-input
proof.
The earlier `r50` bank promoted
the recent coverage-only mixed-support probes into full downstream-clean
evidence: stateful helper-backed parent outputs that also carry
parent-port support, unregistered parent-composed helper child-input
bindings that also carry parent-port support, and stateful
helper-through-flop child-input bindings that also carry parent-port
support. The coverage-only reports remain focused
policy breadcrumbs.

That gate proves the current representative hierarchy surface directly
from saved report facts:

- multifile hierarchy designs
- correct top-module tool invocation
- real child instances
- real `Node::InstanceOutput` use
- wrapper exact / reuse / under-instantiation profiles
- recursive depth `2`
- mixed recursive depth range `2:3`
- explicit child-sourcing modes `library` and `on-demand`
- child-instance profiles `2`, `4`, `2:3` and `1:3`
- the per-depth override profile `0=4:4,1=2:2`
- real per-depth branching metrics
- real mixed shallow/deep recursive realization
- real on-demand child sourcing
- exact profiled child-interface synthesis in the on-demand lane
- real sibling-routed hierarchy child inputs
- real parent-side composition above instance outputs
- mixed parent-port / child-output parent outputs
- real parent-composed child-input bindings
- registered sibling-routed child-input bindings
- direct registered sibling mixed-support child-input bindings
- recursive non-top direct registered sibling mixed-support child-input bindings
- registered parent-composed child-input bindings
- registered mixed-support child-input bindings that mix parent ports with child outputs
- recursive non-top registered mixed-support child-input bindings below the top parent
- multi-stage registered parent-composed child-input bindings that chain through earlier parent-local Qs
- recursive non-top multi-stage registered parent-composed child-input bindings that chain through earlier parent-local Qs below the top parent without helper instances
- multi-stage registered sibling-routed child-input bindings that chain through earlier parent-local Qs without parent-composed logic
- recursive non-top multi-stage registered sibling-routed child-input bindings that chain through earlier parent-local Qs below the top parent without helper instances
- recursive non-top multi-stage registered mixed-support child-input bindings that combine parent ports, child outputs, and earlier parent-local Qs below the top parent without helper instances
- real local parent flops
- parent-cone helper instances sourcing parent-composed child-input bindings
- parent-output helper instance composition
- recursive non-top parent-output helper routing
- recursive non-top parent-output multi-helper budget evidence
- recursive non-top child-input multi-helper budget evidence
- recursive non-top stateful multi-helper budget evidence
- stateful parent-output helper routing through parent-local flops
- stateful parent-output helper routing through parent-local flops with mixed parent-port support
- stateful parent-composed helper child-input routing through parent-local flops
- stateful parent-composed helper child-input mixed-support routing through parent-local flops
- recursive non-top direct sibling helper routing
- budgeted multi-helper allocation
- registered parent-composed helper-sourced child-input D cones
- direct sibling helper routing
- direct registered sibling helper routing
- multi-stage direct registered sibling helper routing
- unregistered parent-composed mixed-support child-input bindings without helpers
- multi-stage registered parent-composed helper routing
- recursive non-top multi-stage direct registered sibling helper routing
- recursive non-top multi-stage registered parent-composed helper routing
- recursive non-top registered parent-composed helper mixed-support routing
- unregistered parent-composed helper child-input mixed-support routing
- recursive non-top stateful parent-composed helper child-input routing through parent-local flops
- recursive non-top multi-stage registered parent-composed no-helper routing
- recursive non-top multi-stage registered sibling no-helper routing
- recursive non-top multi-stage registered mixed-support no-helper routing

The earlier coverage-only proofs at
`anvil-tool-matrix-phase4-recursive-direct-helper-r32/tool_matrix_report.json`
and
`anvil-tool-matrix-phase4-recursive-helper-state-r31/tool_matrix_report.json`
are now historical policy breadcrumbs. The older `r21` bank remains
historical pre-parent-output-helper evidence;
the clean `r22` run is root-cause evidence for the stale 126-design
budget mismatch that the per-scenario Phase 4 gate floor now prevents.
The `r23` full bank and the `r24` coverage-only direct-helper proof are
now historical breadcrumbs. The focused
proof artifact for that composed-parent
behavior remains:

- `anvil-hier-parent-compose-smoke-r1/manifest.json`
- clean in Verilator
- clean in Yosys `synth -noabc`
- clean in the repo-owned Yosys with-ABC path
- metrics proving genuine parent composition:
  - `top_parent_composed_outputs = 10`
  - `top_direct_instance_output_drives = 0`
  - `top_instance_output_dependency_fraction = 1.0`
  - `avg_instance_output_support_per_top_output = 2.5`

Current HEAD has widened the wrapper planner beyond the exact-once case,
and that broadened repo-owned rerun is now banked too. The focused
local proofs remain useful:

- `anvil-hier-reuse-smoke-r1` is clean in Verilator, Yosys
  `synth -noabc`, and the repo-owned ABC-enabled Yosys path, and proves
  repeated child-definition reuse;
- `anvil-hier-under-smoke-r2` is clean in the same three lanes and
  proves under-instantiation of the leaf library; and
- `anvil-hier-profiled-ondemand-smoke-r1/manifest.json` is clean
  in the same three lanes and proves exact profiled `on-demand`
  child-interface synthesis numerically:
  - `num_profiled_instance_slots = 3`
  - `profiled_instance_fraction = 1.0`
  - `profiled_instantiated_module_fraction = 1.0`
  - `dep_bearing_child_input_binding_fraction = 1.0`
- `anvil-hier-sibling-routing-smoke-r1/manifest.json` is clean
  in the same three lanes and proves sibling-routed child-input binding
  numerically:
  - `child_input_bindings_from_instance_outputs = 6`
  - `top_child_input_bindings_from_instance_outputs = 6`
  - `instance_output_child_input_binding_fraction = 0.75`
  - `top_instance_output_child_input_binding_fraction = 0.75`
- `anvil-hier-child-input-cone-smoke-r1/manifest.json` is clean
  in the same three lanes and proves parent-composed child-input binding
  numerically:
  - `child_input_bindings_from_parent_composed_logic = 13`
  - `top_child_input_bindings_from_parent_composed_logic = 13`
  - `parent_composed_child_input_binding_fraction = 0.9285714285714286`
  - `top_parent_composed_child_input_binding_fraction = 0.9285714285714286`
- `anvil-parent-cone-instance-smoke-r1/manifest.json` is clean in
  the same three lanes and proves parent-cone helper-instance routing
  into child-input bindings numerically:
  - `top_parent_cone_instances = 1`
  - `hierarchy_parent_cone_instances = 1`
  - `child_input_bindings_from_parent_cone_instances = 4`
  - `top_child_input_bindings_from_parent_cone_instances = 4`
  - `parent_cone_instance_child_input_binding_fraction = 0.4444444444444444`
  - `top_parent_cone_instance_child_input_binding_fraction = 0.4444444444444444`
- `cargo test hierarchy_parent_outputs_can_depend_on_helper_instance_outputs`
  proves the newer parent-output helper-instance route numerically:
  - `top_parent_cone_instances > 0`
  - `top_outputs_reaching_parent_cone_instances > 0`
  - `hierarchy_outputs_reaching_parent_cone_instances > 0`
  - `top_parent_cone_instance_output_fraction > 0.0`
- `cargo test recursive_hierarchy_parent_outputs_can_depend_on_helper_instances_below_top`
  proves parent-output helper routing below the top parent in an
  exact-depth-2 recursive hierarchy:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_cone_instances > top_parent_cone_instances`
  - `hierarchy_outputs_reaching_parent_cone_instances > top_outputs_reaching_parent_cone_instances`
  - `child_input_bindings_from_parent_cone_instances = 0`
  - `hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops = 0`
  This route is banked in the full downstream-clean `r45` Phase 4
  matrix through the dedicated
  `phase4_recur_d2_parent_output_cone_instance` scenario.
- `cargo test recursive_hierarchy_parent_outputs_mix_helper_instances_with_parent_ports_below_top`
  proves recursive non-top parent-output helper routing can also mix
  parent data-port support in the same helper-backed output cone:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_cone_instances > top_parent_cone_instances`
  - `hierarchy_outputs_reaching_parent_cone_instances > top_outputs_reaching_parent_cone_instances`
  - `hierarchy_outputs_reaching_parent_cone_instance_mixed_support > top_outputs_reaching_parent_cone_instance_mixed_support`
  - `child_input_bindings_from_parent_cone_instances = 0`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  - `hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops = 0`
  The route is banked in the full downstream-clean `r49` Phase 4 matrix
  through
  `saw_recursive_hierarchy_parent_cone_instance_mixed_support_outputs = true`.
- `cargo test hierarchy_parent_outputs_can_route_helper_instances_through_parent_flops`
  proves the stateful parent-output helper route numerically:
  - `top_outputs_reaching_parent_cone_instances_through_parent_flops > 0`
  - `hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops > 0`
  - `top_parent_cone_instance_flop_output_fraction > 0.0`
  - `hierarchy_parent_cone_instance_flop_output_fraction > 0.0`
  - `child_input_bindings_from_parent_cone_instances = 0`
- `cargo test recursive_hierarchy_parent_outputs_can_route_helper_instances_through_parent_flops_below_top`
  proves stateful parent-output helper routing below the top parent in
  an exact-depth-2 recursive hierarchy:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_cone_instances > top_parent_cone_instances`
  - `hierarchy_parent_local_flops > top_local_flops`
  - `hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops > top_outputs_reaching_parent_cone_instances_through_parent_flops`
  - `child_input_bindings_from_parent_cone_instances = 0`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  This route is banked in the full downstream-clean `r45` Phase 4
  matrix through the dedicated
  `phase4_recur_d2_parent_output_cone_instance_state` scenario.
- `cargo test hierarchy_parent_cone_helper_budget_allows_multiple_helpers`
  proves budgeted helper allocation through child-input routing
  numerically:
  - `top_parent_cone_instances = 3`
  - `max_parent_cone_instances_per_internal_module = 3`
  - `child_input_bindings_from_parent_cone_instances > 0`
- `cargo test hierarchy_parent_outputs_can_spend_helper_budget` proves
  budgeted parent-output-only helper composition numerically:
  - `top_parent_cone_instances = 3`
  - `max_parent_cone_instances_per_internal_module = 3`
  - `child_input_bindings_from_parent_cone_instances = 0`
  - `top_outputs_reaching_parent_cone_instances >= 3`
- `cargo test recursive_hierarchy_parent_outputs_can_spend_helper_budget_below_top`
  proves budgeted parent-output-only helper composition below the top
  parent in an exact-depth-2 recursive hierarchy:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `max_parent_cone_instances_per_internal_module = 3`
  - `top_parent_cone_instances = 3`
  - `hierarchy_parent_cone_instances > top_parent_cone_instances`
  - `hierarchy_outputs_reaching_parent_cone_instances > top_outputs_reaching_parent_cone_instances`
  - `child_input_bindings_from_parent_cone_instances = 0`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  This policy fact is banked in the full downstream-clean `r45` Phase 4
  matrix as `saw_recursive_multiple_parent_cone_instances_per_parent`.
- `cargo test recursive_hierarchy_parent_cone_helper_budget_allows_multiple_helpers_below_top`
  proves budgeted parent-composed child-input helper routing below the
  top parent in an exact-depth-2 recursive hierarchy:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `max_parent_cone_instances_per_internal_module = 3`
  - `top_parent_cone_instances = 3`
  - `hierarchy_parent_cone_instances > top_parent_cone_instances`
  - `child_input_bindings_from_parent_composed_logic > top_child_input_bindings_from_parent_composed_logic`
  - `child_input_bindings_from_parent_cone_instances > top_child_input_bindings_from_parent_cone_instances`
  - `child_input_bindings_from_parent_cone_instances_through_parent_flops = 0`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  This policy fact is banked in the full downstream-clean `r45` Phase 4
  matrix as
  `saw_recursive_multiple_parent_cone_instances_per_parent_child_inputs`.
- `cargo test metrics::tests::design_metrics_capture_multiple_parent_cone_instance_budget`
  now also proves unregistered parent-composed helper child-input mixed
  support numerically in the budgeted helper case:
  - `child_input_bindings_from_parent_cone_instance_mixed_support > 0`
  - `top_child_input_bindings_from_parent_cone_instance_mixed_support > 0`
  - `parent_cone_instance_mixed_support_child_input_binding_fraction > 0.0`
  - `top_parent_cone_instance_mixed_support_child_input_binding_fraction > 0.0`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  - `child_input_bindings_from_parent_cone_instances_through_parent_flops = 0`
  The coverage-only Phase 4 matrix probe at
  `anvil-tool-matrix-phase4-parent-helper-child-input-mixed-check/tool_matrix_report.json`
  first recorded this as
  `saw_hierarchy_parent_cone_instance_mixed_support_routing = true` and
  `saw_recursive_hierarchy_parent_cone_instance_mixed_support_routing = true`;
  the full downstream-clean `r50` bank now carries the same facts through
  Verilator and both repo-owned Yosys modes.
- `cargo test metrics::tests::design_metrics_capture_parent_composed_parent_cone_instance_flop_routes`
  now also proves stateful parent-composed helper child-input mixed
  support numerically in the unregistered helper-through-flop route:
  - `child_input_bindings_from_parent_cone_instance_flop_mixed_support > 0`
  - `top_child_input_bindings_from_parent_cone_instance_flop_mixed_support > 0`
  - `parent_cone_instance_flop_mixed_support_child_input_binding_fraction > 0.0`
  - `top_parent_cone_instance_flop_mixed_support_child_input_binding_fraction > 0.0`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  The coverage-only Phase 4 matrix probe at
  `anvil-tool-matrix-phase4-stateful-helper-child-input-mixed-check/tool_matrix_report.json`
  first recorded this as
  `saw_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing = true`
  and
  `saw_recursive_hierarchy_parent_composed_parent_cone_instance_flop_mixed_support_routing = true`;
  the full downstream-clean `r50` bank now carries the same facts through
  Verilator and both repo-owned Yosys modes.
- `cargo test recursive_hierarchy_parent_outputs_can_spend_stateful_helper_budget_below_top`
  proves budgeted stateful parent-output helper composition below the
  top parent in an exact-depth-2 recursive hierarchy:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `max_parent_cone_instances_per_internal_module = 3`
  - `top_parent_cone_instances = 3`
  - `hierarchy_parent_cone_instances > top_parent_cone_instances`
  - `hierarchy_parent_local_flops > top_local_flops`
  - `hierarchy_outputs_reaching_parent_cone_instances_through_parent_flops > top_outputs_reaching_parent_cone_instances_through_parent_flops`
  - `child_input_bindings_from_parent_cone_instances = 0`
  - `child_input_bindings_from_parent_cone_instances_through_parent_flops = 0`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  This policy fact is banked in the full downstream-clean `r45` Phase 4
  matrix as
  `saw_recursive_multiple_parent_cone_instances_per_parent_through_flops`.
- `cargo test hierarchy_registered_child_input_cones_can_use_helper_instances`
  proves registered helper-sourced child-input D cones numerically:
  - `child_input_bindings_from_registered_parent_cone_instances > 0`
  - `top_child_input_bindings_from_registered_parent_cone_instances > 0`
  - `registered_parent_cone_instance_child_input_binding_fraction > 0.0`
  - `top_registered_parent_cone_instance_child_input_binding_fraction > 0.0`
- `cargo test hierarchy_sibling_routes_can_use_helper_instances` proves
  direct sibling helper routing numerically:
  - `top_parent_cone_instances > 0`
  - `child_input_bindings_from_instance_outputs > 0`
  - `child_input_bindings_from_registered_instance_outputs = 0`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  - `child_input_bindings_from_parent_cone_instances > 0`
  - `parent_cone_instance_child_input_binding_fraction > 0.0`
  - `top_parent_cone_instance_child_input_binding_fraction > 0.0`
  - `num_instances > planned_child_instances`
  This route is now also banked in the full downstream-clean `r34`
  Phase 4 matrix.
- `cargo test recursive_hierarchy_sibling_routes_can_use_helper_instances_below_top`
  proves direct sibling helper routing below the top parent in an
  exact-depth-2 recursive hierarchy:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_cone_instances > top_parent_cone_instances`
  - `child_input_bindings_from_parent_cone_instances > top_child_input_bindings_from_parent_cone_instances`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  - `child_input_bindings_from_registered_multistage_parent_cone_instances = 0`
  This route is banked in the full downstream-clean `r45` Phase 4
  matrix through the dedicated
  `phase4_recur_d2_direct_sibling_parent_cone_instance` scenario.
- `cargo test recursive_hierarchy_registered_sibling_routes_can_use_helper_instances_below_top`
  proves direct registered sibling helper routing below the top parent
  in an exact-depth-2 recursive hierarchy:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_cone_instances > top_parent_cone_instances`
  - `hierarchy_parent_local_flops > top_local_flops`
  - `child_input_bindings_from_registered_instance_outputs > top_child_input_bindings_from_registered_instance_outputs`
  - `child_input_bindings_from_registered_parent_cone_instances > top_child_input_bindings_from_registered_parent_cone_instances`
  - `child_input_bindings_from_registered_parent_composed_logic = 0`
  This route is banked in the full downstream-clean `r45` Phase 4
  matrix through the dedicated
  `phase4_recur_d2_direct_registered_sibling_parent_cone_instance_state`
  scenario.
- `cargo test recursive_hierarchy_registered_sibling_routes_can_chain_helper_instances_below_top`
  proves multi-stage direct registered sibling helper routing below the
  top parent in an exact-depth-2 recursive hierarchy:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_cone_instances > top_parent_cone_instances`
  - `hierarchy_parent_local_flops > top_local_flops`
  - `child_input_bindings_from_registered_multistage_instance_outputs > top_child_input_bindings_from_registered_multistage_instance_outputs`
  - `child_input_bindings_from_registered_multistage_parent_cone_instances > top_child_input_bindings_from_registered_multistage_parent_cone_instances`
  - `child_input_bindings_from_registered_parent_composed_logic = 0`
  - `child_input_bindings_from_registered_multistage_parent_composed_logic = 0`
  This route is banked in the full downstream-clean `r45` Phase 4
  matrix through the dedicated
  `phase4_recur_d2_registered_sibling_parent_cone_instance_multistage_state`
  scenario.
- `cargo test recursive_hierarchy_registered_parent_composed_routes_can_chain_helper_instances_below_top`
  proves multi-stage registered parent-composed helper routing below the
  top parent in an exact-depth-2 recursive hierarchy:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_cone_instances > top_parent_cone_instances`
  - `hierarchy_parent_local_flops > top_local_flops`
  - `child_input_bindings_from_registered_multistage_parent_composed_logic > top_child_input_bindings_from_registered_multistage_parent_composed_logic`
  - `child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances > top_child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances`
  - `child_input_bindings_from_registered_multistage_parent_cone_instances = 0`
  This route is banked in the full downstream-clean `r45` Phase 4
  matrix through the dedicated
  `phase4_recur_d2_registered_parent_cone_instance_multistage_state`
  scenario.
- `cargo test recursive_hierarchy_registered_child_input_cones_can_use_helper_instances_below_top`
  proves registered parent-composed helper D-cone routing below the top
  parent in an exact-depth-2 recursive hierarchy:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_cone_instances > top_parent_cone_instances`
  - `hierarchy_parent_local_flops > top_local_flops`
  - `child_input_bindings_from_registered_parent_composed_logic > top_child_input_bindings_from_registered_parent_composed_logic`
  - `child_input_bindings_from_registered_parent_cone_instances > top_child_input_bindings_from_registered_parent_cone_instances`
  This route is banked in the full downstream-clean `r45` Phase 4
  matrix through the dedicated
  `phase4_recur_d2_registered_parent_cone_instance_state` scenario.
- `cargo test hierarchy_registered_sibling_routes_can_use_helper_instances`
  proves direct registered sibling helper routing numerically:
  - `top_parent_cone_instances > 0`
  - `child_input_bindings_from_registered_instance_outputs > 0`
  - `child_input_bindings_from_registered_parent_composed_logic = 0`
  - `child_input_bindings_from_registered_parent_cone_instances > 0`
  - `registered_parent_cone_instance_child_input_binding_fraction > 0.0`
  - `num_instances > planned_child_instances`
  This route is now also banked in the full downstream-clean `r30`
  Phase 4 matrix.
- `cargo test hierarchy_registered_sibling_routes_can_chain_through_parent_flops`
  proves multi-stage direct registered sibling routing numerically:
  - `child_input_bindings_from_registered_instance_outputs > 0`
  - `child_input_bindings_from_registered_multistage_instance_outputs > 0`
  - `top_child_input_bindings_from_registered_multistage_instance_outputs > 0`
  - `child_input_bindings_from_registered_parent_composed_logic = 0`
  - `registered_multistage_instance_output_child_input_binding_fraction > 0.0`
  This route is banked in the full downstream-clean `r30` Phase 4
  matrix through the dedicated
  `phase4_hier2_inst4_registered_sibling_multistage_state` scenario.
- `cargo test hierarchy_registered_sibling_routes_can_chain_helper_instances_through_parent_flops`
  proves multi-stage direct registered sibling helper routing
  numerically:
  - `child_input_bindings_from_registered_multistage_parent_cone_instances > 0`
  - `top_child_input_bindings_from_registered_multistage_parent_cone_instances > 0`
  - `registered_multistage_parent_cone_instance_child_input_binding_fraction > 0.0`
  - `child_input_bindings_from_registered_parent_composed_logic = 0`
  - `child_input_bindings_from_registered_multistage_parent_composed_logic = 0`
  This route is banked in the full downstream-clean `r30` Phase 4
  matrix through the dedicated
  `phase4_hier2_inst4_registered_sibling_parent_cone_instance_multistage_state`
  scenario.
- `cargo test hierarchy_registered_parent_composed_routes_can_chain_helper_instances_through_parent_flops`
  proves multi-stage registered parent-composed helper routing
  numerically:
  - `child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances > 0`
  - `top_child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances > 0`
  - `registered_multistage_parent_composed_parent_cone_instance_child_input_binding_fraction > 0.0`
  - `child_input_bindings_from_registered_parent_composed_logic > 0`
  - `child_input_bindings_from_registered_multistage_parent_cone_instances = 0`
  This route is banked in the full downstream-clean `r30` Phase 4
  matrix through the dedicated
  `phase4_hier2_inst4_registered_parent_cone_instance_multistage_state`
  scenario.
- `cargo test hierarchy_parent_composed_helper_routes_can_use_parent_flops`
  proves stateful parent-composed helper child-input routing
  numerically:
  - `child_input_bindings_from_parent_cone_instances_through_parent_flops > 0`
  - `top_child_input_bindings_from_parent_cone_instances_through_parent_flops > 0`
  - `parent_cone_instance_flop_child_input_binding_fraction > 0.0`
  - `top_parent_cone_instance_flop_child_input_binding_fraction > 0.0`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  This route is banked in the full downstream-clean `r30` Phase 4
  matrix through the dedicated
  `phase4_hier2_inst4_parent_cone_instance_state` scenario.
- `cargo test recursive_hierarchy_parent_composed_helper_routes_can_use_parent_flops_below_top`
  proves the same stateful parent-composed helper child-input route
  below the top parent in an exact-depth-2 recursive hierarchy:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_cone_instances > top_parent_cone_instances`
  - `hierarchy_parent_local_flops > top_local_flops`
  - `child_input_bindings_from_parent_cone_instances_through_parent_flops > top_child_input_bindings_from_parent_cone_instances_through_parent_flops`
  This route is banked in the full downstream-clean `r34` Phase 4
  matrix through the dedicated
  `phase4_recur_d2_parent_cone_instance_state` scenario.
- `anvil-hier-registered-mixed-child-input-smoke-r1/manifest.json`
  is clean in the same three lanes and proves registered mixed-support
  child-input binding numerically:
  - `child_input_bindings_from_registered_mixed_support = 3`
  - `top_child_input_bindings_from_registered_mixed_support = 3`
  - `registered_mixed_support_child_input_binding_fraction = 0.75`
  - `top_registered_mixed_support_child_input_binding_fraction = 0.75`
  The current-code coverage-only Phase 4 matrix probe at
  `anvil-tool-matrix-phase4-registered-mixed-r1/tool_matrix_report.json`
  first banked this as a required coverage fact with
  `coverage_gaps = []` and
  `saw_hierarchy_registered_mixed_support_routing = true`. That probe
  skipped Verilator/Yosys; the full downstream-clean `r30` bank now
  carries the same fact with real tool validation.
- `cargo test recursive_hierarchy_registered_mixed_support_routes_below_top`
  proves the same registered mixed-support route below the top parent
  in an exact-depth-2 recursive hierarchy without helper instances:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_local_flops > top_local_flops`
  - `child_input_bindings_from_registered_parent_composed_logic > top_child_input_bindings_from_registered_parent_composed_logic`
  - `child_input_bindings_from_registered_instance_outputs > top_child_input_bindings_from_registered_instance_outputs`
  - `child_input_bindings_from_registered_mixed_support > top_child_input_bindings_from_registered_mixed_support`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  The route is banked in the full downstream-clean `r45` Phase 4 matrix
  through
  `saw_recursive_hierarchy_registered_mixed_support_routing = true`.
- `cargo test recursive_hierarchy_registered_parent_composed_routes_can_chain_without_helpers_below_top`
  proves registered parent-composed child-input routes can chain through
  earlier parent-local Qs below the top parent without helper
  instances:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_local_flops > top_local_flops`
  - `child_input_bindings_from_registered_parent_composed_logic > top_child_input_bindings_from_registered_parent_composed_logic`
  - `child_input_bindings_from_registered_multistage_parent_composed_logic > top_child_input_bindings_from_registered_multistage_parent_composed_logic`
  - `registered_multistage_parent_composed_child_input_binding_fraction > 0.0`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  - `child_input_bindings_from_registered_multistage_parent_cone_instances = 0`
  - `child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances = 0`
  The route is banked in the full downstream-clean `r45` Phase 4 matrix
  through
  `saw_recursive_hierarchy_registered_multistage_routing = true`.
- `cargo test recursive_hierarchy_registered_sibling_routes_can_chain_without_helpers_below_top`
  proves direct registered sibling-routed child-input routes can chain
  through earlier parent-local Qs below the top parent without helper
  instances or parent-composed D logic:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_local_flops > top_local_flops`
  - `child_input_bindings_from_registered_instance_outputs > top_child_input_bindings_from_registered_instance_outputs`
  - `child_input_bindings_from_registered_multistage_instance_outputs > top_child_input_bindings_from_registered_multistage_instance_outputs`
  - `registered_multistage_instance_output_child_input_binding_fraction > 0.0`
  - `child_input_bindings_from_registered_parent_composed_logic = 0`
  - `child_input_bindings_from_registered_multistage_parent_composed_logic = 0`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  - `child_input_bindings_from_registered_multistage_parent_cone_instances = 0`
  The route is banked in the full downstream-clean `r46` Phase 4 matrix
  through
  `saw_recursive_hierarchy_registered_multistage_sibling_routing = true`.
- `cargo test recursive_hierarchy_registered_multistage_mixed_support_routes_below_top`
  proves registered parent-composed child-input routes can combine
  parent ports, child outputs, and earlier parent-local Qs below the
  top parent without helper instances:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_local_flops > top_local_flops`
  - `child_input_bindings_from_registered_parent_composed_logic > top_child_input_bindings_from_registered_parent_composed_logic`
  - `child_input_bindings_from_registered_mixed_support > top_child_input_bindings_from_registered_mixed_support`
  - `child_input_bindings_from_registered_multistage_parent_composed_logic > top_child_input_bindings_from_registered_multistage_parent_composed_logic`
  - `child_input_bindings_from_registered_multistage_mixed_support > top_child_input_bindings_from_registered_multistage_mixed_support`
  - `registered_multistage_mixed_support_child_input_binding_fraction > 0.0`
  - `child_input_bindings_from_registered_parent_cone_instances = 0`
  - `child_input_bindings_from_registered_multistage_parent_cone_instances = 0`
  - `child_input_bindings_from_registered_multistage_parent_composed_parent_cone_instances = 0`
  The route is banked in the full downstream-clean `r47` Phase 4 matrix
  through
  `saw_recursive_hierarchy_registered_multistage_mixed_support_routing = true`.
- `cargo test recursive_hierarchy_registered_helper_routes_mix_parent_ports_below_top`
  proves recursive non-top registered parent-composed helper D-cone
  routing can also mix parent data-port support in the same
  helper-sourced D cone:
  - `realized_min_leaf_depth = realized_max_leaf_depth = 2`
  - `hierarchy_parent_cone_instances > top_parent_cone_instances`
  - `hierarchy_parent_local_flops > top_local_flops`
  - `child_input_bindings_from_registered_parent_composed_logic > top_child_input_bindings_from_registered_parent_composed_logic`
  - `child_input_bindings_from_registered_parent_cone_instances > top_child_input_bindings_from_registered_parent_cone_instances`
  - `child_input_bindings_from_registered_parent_cone_instance_mixed_support > top_child_input_bindings_from_registered_parent_cone_instance_mixed_support`
  - `registered_parent_cone_instance_mixed_support_child_input_binding_fraction > 0.0`
  The route is banked in the full downstream-clean `r48` Phase 4 matrix
  through
  `saw_recursive_hierarchy_registered_parent_cone_instance_mixed_support_routing = true`.
- `anvil-hier-registered-multistage-child-input-smoke-r1/manifest.json`
  is clean in the same three lanes and proves multi-stage registered
  parent-composed child-input binding numerically:
  - `child_input_bindings_from_registered_multistage_parent_composed_logic = 2`
  - `top_child_input_bindings_from_registered_multistage_parent_composed_logic = 2`
  - `registered_multistage_parent_composed_child_input_binding_fraction = 0.5`
  The current-code coverage-only Phase 4 matrix probe at
  `anvil-tool-matrix-phase4-registered-multistage-r1/tool_matrix_report.json`
  first banked this as a required coverage fact with
  `coverage_gaps = []` and
  `saw_hierarchy_registered_multistage_routing = true`. That probe
  skipped Verilator/Yosys; the full downstream-clean `r30` bank now
  carries the same fact with real tool validation.
- `anvil-hier-parent-output-mix-smoke-r1/manifest.json` is clean
  in the same three lanes and proves mixed parent-port / child-output
  parent outputs numerically:
  - `top_parent_port_composed_outputs = 8`
  - `hierarchy_parent_port_composed_outputs = 8`
  - `top_outputs_reaching_instance_outputs = 8`
  - `top_outputs_without_instance_outputs = 0`
  The current-code coverage-only Phase 4 matrix probe at
  `anvil-tool-matrix-phase4-parent-port-coverage-r1/tool_matrix_report.json`
  first banked this as a required coverage fact with
  `coverage_gaps = []` and
  `saw_hierarchy_parent_port_composed_outputs = true`. That probe
  skipped Verilator/Yosys; the full downstream-clean `r30` bank now
  carries the same fact with real tool validation.
- `anvil-hier-parent-state-smoke-r1/manifest.json` is clean in
  the same three lanes and proves local parent state numerically:
  - `hierarchy_parent_local_flops = 8`
  - `top_local_flops = 8`
  - `top_clock_inputs = 1`
  - `top_reset_inputs = 1`
  - `child_input_bindings_from_parent_flops = 1`
- `anvil-hier-registered-sibling-smoke-r1/manifest.json` is clean
  in the same three lanes and proves registered sibling-routed
  child-input binding numerically:
  - `child_input_bindings_from_registered_instance_outputs = 4`
  - `top_child_input_bindings_from_registered_instance_outputs = 4`
  - `registered_instance_output_child_input_binding_fraction = 0.8`
  - `hierarchy_parent_local_flops = 3`
  - `top_clock_inputs = 1`
  - `top_reset_inputs = 1`
- `anvil-hier-registered-child-input-cone-smoke-r2/manifest.json`
  is clean in the same three lanes and proves registered
  parent-composed child-input binding numerically:
  - `child_input_bindings_from_registered_parent_composed_logic = 3`
  - `top_child_input_bindings_from_registered_parent_composed_logic = 3`
  - `registered_parent_composed_child_input_binding_fraction = 0.75`
  - `top_registered_parent_composed_child_input_binding_fraction = 0.75`
  - `hierarchy_parent_local_flops = 3`
- the refreshed `tool_matrix` Phase 4 scenario set now explicitly
  targets wrapper and recursive hierarchy profiles, and the fresh rerun
  at `anvil-tool-matrix-phase4-hierarchy-r87` closes them cleanly
  with `coverage_gaps = []` and `840/0` pass-fail in Verilator plus both
  repo-owned Yosys modes, including:
  - the direct sibling helper
  - direct registered sibling helper
  - direct registered sibling mixed-support
  - recursive non-top direct registered sibling mixed-support
  - multi-stage registered sibling
  - multi-stage direct registered sibling helper
  - multi-stage registered parent-composed helper
  - stateful parent-output helper routes
  - stateful parent-composed helper child-input routes
  - recursive non-top stateful parent-composed helper child-input routes
  - recursive non-top direct sibling helper routes
  - recursive non-top direct registered sibling helper routes
  - recursive non-top multi-stage direct registered sibling helper routes
  - recursive non-top multi-stage registered parent-composed helper routes
  - recursive non-top registered parent-composed helper routes
  - recursive non-top parent-output helper routes
  - recursive non-top parent-output helper mixed-support routes
  - recursive non-top stateful parent-output helper routes
  - recursive non-top stateful multi-helper budget routes
  - recursive non-top registered mixed-support child-input routes
  - recursive non-top registered parent-composed helper mixed-support routes
  - recursive non-top multi-stage registered parent-composed child-input routes without helper instances
  - recursive non-top multi-stage registered sibling-routed child-input routes without helper instances
  - recursive non-top multi-stage registered mixed-support child-input routes without helper instances
  - stateful helper-backed parent-output mixed-support routes
  - unregistered parent-composed helper child-input mixed-support routes
  - stateful helper-through-flop child-input mixed-support routes
  - direct registered sibling mixed-support routes
  - recursive non-top parent-port-composed parent-output routes

  The per-bank register — what each earlier `rN` bank proved and why it was
  superseded — is **not** repeated here; it lives in
  [`ROADMAP.md`](https://github.com/rdje/anvil/blob/main/ROADMAP.md) Phase 4 in fuller
  detail than this chapter ever carried. The one entry worth keeping is a
  lesson rather than a breadcrumb: the aborted `r8` rerun is the evidence that
  the Phase 4 gate should use a hierarchy-focused sequential leaf profile
  instead of silently borrowing the fattest Phase 1 leaf-stress shape.

Current HEAD now also has a focused clean proof for the bounded
recursive lane:

- `anvil-hier-range-smoke-r1/manifest.json`
- clean in Verilator
- clean in Yosys `synth -noabc`
- clean in the repo-owned Yosys with-ABC path
- metrics proving the realized tree directly:
  - `realized_min_leaf_depth = 2`
  - `realized_max_leaf_depth = 2`
  - `instance_slots_by_parent_depth = {0: 2, 1: 5}`
  - `min_child_instances_per_internal_module = 2`
- `max_child_instances_per_internal_module = 3`
- `hierarchy_parent_composed_outputs = 22`

Current HEAD now also has a focused clean proof for mixed-depth
recursive hierarchy:

- `anvil-hier-mixed-depth-smoke-r1/manifest.json`
- clean in Verilator
- clean in Yosys `synth -noabc`
- clean in the repo-owned Yosys with-ABC path
- metrics proving the mixed tree directly:
  - `realized_min_leaf_depth = 2`
  - `realized_max_leaf_depth = 3`
  - `leaf_module_occurrences_by_depth = {"2": 2, "3": 4}`
  - `avg_child_instances_by_parent_depth = {"0": 2.0, "1": 2.0, "2": 2.0}`
  - `hierarchy_parent_composed_outputs = 40`
  - `top_parent_composed_outputs = 14`

Current HEAD also has a focused clean proof for depth-specific
branching in the recursive lane:

- `anvil-hier-depth-profile-smoke-r1/manifest.json`
- clean in Verilator
- clean in Yosys `synth -noabc`
- clean in the repo-owned Yosys with-ABC path
- metrics proving the depth-specific branching profile directly:
  - `realized_min_leaf_depth = 2`
  - `realized_max_leaf_depth = 2`
  - `avg_child_instances_by_parent_depth = {"0": 4.0, "1": 2.0}`
  - `min_child_instances_by_parent_depth = {"0": 4, "1": 2}`
  - `max_child_instances_by_parent_depth = {"0": 4, "1": 2}`
  - `hierarchy_parent_composed_outputs = 36`
  - `top_parent_composed_outputs = 18`

## Phase 4 status: done

Phase 4 is **`done`** as of `2026-05-16`, in the same sense the
leaf-kernel phases are done. The implemented hierarchy surface — both
lanes, library and on-demand child sourcing, the full combinational and
registered sibling / parent-composed child-input binding surface,
parent-cone helper instances and multi-helper budgets, parent-local
flops, parent-port-composed parent outputs, recursive non-top variants,
and hierarchy-aware identity/dedup — is proven downstream-clean by the
repo-owned matrix gate (r87: 210 scenarios, 840 designs,
`coverage_gaps = []`, `840/0` in Verilator and both Yosys modes) against
explicit `ROADMAP.md` Phase 4 exit criteria.

Phase 4 was closed by a **deliberate, evidence-backed scope cut** (see
`docs/tasks/PHASE-4-HIERARCHY.md`): the residual *"broader registered
hierarchy patterns"* is open-ended capability-deepening with no finite
completion point, so it is explicitly **not** a Phase 4 blocker. Nothing
was retired — every implemented route stays. If ever pursued, more
breadth (further helper-instance placements, deeper registered
child-to-child routing, richer parent-side composition) lands as
optional post-Phase-4 `rN` slices without reopening the phase.

**Phase 5 — Parameterization** (which Phase 4 unblocked) is now also
`done` (2026-05-17): generated modules can carry a width `parameter`
and be instantiated at multiple widths via `#(.W(v))`, rules-first and
downstream-clean (see `book/src/knobs.md`
`width_parameterization_prob`, `docs/tasks/PHASE-5-PARAMETERIZATION.md`,
and the `ROADMAP.md` Phase 5 exit criteria). The next numbered phase is
**Phase 5b — Synthesizable aggregates**.

Each instance may bind the child's declared width parameter once. A
Rust-authored design passes `validate_design` only when the name matches
that declaration and the value lies inside its inclusive range. Validation
then checks each parameterized port at the resolved width. For example,
a child with `W = 5` and range `4..=8` can use `#(.W(8))` when the
parameterized ports have eight-bit connections. If the range is
`4..=5`, the same override fails even when the connections match eight bits.

### Positional width overrides

Use `--positional-param-overrides` or set `"positional_param_overrides": true`
in the config to render an existing width override as `#(value)`. Each
parameterized DUT child declares one width parameter. The override uses
that declaration's first slot and keeps the resolved port widths.
Instances without an override retain the plain instance header.

```bash
cargo run --release -- --seed 42 --width-parameterization-prob 1 --min-width 4 --max-width 8 \
  --min-inputs 2 --max-inputs 2 --min-outputs 1 --max-outputs 2 --max-depth 3 \
  --flop-prob 0 --hierarchy-depth 1 --num-leaf-modules 1 --num-child-instances 3 \
  --positional-param-overrides
```

This example instantiates the same child three times. Its headers use
`mod_42_0000 #(5) u_0`, `mod_42_0000 #(7) u_1`, and
`mod_42_0000 #(8) u_2`. With the default named spelling those overrides
are `#(.W(5))`, `#(.W(7))`, and `#(.W(8))`.

The named and positional forms each contribute three override declarations
in this example. An array with a shared width binding contributes one
declaration for its shared value. See
[Emitted port headers and parameter overrides](api-introspection.md#emitted-port-headers-and-parameter-overrides-schema-155).

### Defparam width overrides

Use `--defparam-overrides` or set `"defparam_overrides": true` to write
each validated width binding as `defparam` after its child declaration.
The path names a scalar instance in the same parent and the right-hand
side is the same literal value used in the direct override. When both
override options are enabled, `defparam` takes precedence. [IEEE 1800-2017 §23.10.1](https://rfsoc.mit.edu/6S965/_static/F24/documentation/1800-2017.pdf#page=733)

```bash
cargo run --release -- --seed 42 --width-parameterization-prob 1 --min-width 4 --max-width 8 \
  --min-inputs 2 --max-inputs 2 --min-outputs 1 --max-outputs 2 --max-depth 3 \
  --flop-prob 0 --hierarchy-depth 1 --num-leaf-modules 1 --num-child-instances 3 \
  --defparam-overrides
```

After the corresponding declarations of `u_0`, `u_1` and `u_2`, the
parent emits the three overrides below.

```systemverilog
defparam u_0.W = 5;
defparam u_1.W = 7;
defparam u_2.W = 8;
```

Verilator and Yosys accept scalar targets and reject the tested indexed
array targets. With `--instance-arrays` enabled, children with `defparam`
bindings use scalar declarations. Compatible children without overrides
can still form arrays. An unparameterized or flat DUT emits zero
`defparam` statements. Use `num_emitted_defparam_overrides` in CLI or
MCP introspection to read the achieved count.

#### Focused defparam acceptance

The focused gate checks emitted statements and arrays in the first
design of each scenario.

| Scenario at base seed 0 | `defparam` statements | Instance arrays |
| --- | ---: | ---: |
| Scalar width overrides | 3 | 0 |
| Width overrides with arrays enabled | 5 | 0 |
| Same seed with direct positional overrides | 0 | 1 |
| Width overrides beside an unparameterized array | 2 | 1 |

Run Verilator, both Yosys synthesis plans, and Icarus elaboration. The
census independently counts ten `kw.defparam` and two `inst.array`
occurrences across these artifacts.

<!-- book-test: skip — builds local binaries and runs external HDL tools -->
```bash
mkdir -p .cache/scratch
out=$(mktemp -d .cache/scratch/defparam-XXXXXX)
export TMPDIR="$PWD/$out"
export CARGO_HOME="$PWD/.cache/cargo-home" CARGO_BUILD_JOBS=1
cargo run --release --bin tool_matrix -- --defparam-gate \
  --base-seed 0 --yosys-mode both --iverilog-compile --out "$out/matrix"
python3 scripts/construct_census.py scan-files "$out"/matrix/*/*.sv
```

### Non-ANSI module ports

Use `--non-ansi-ports` or set `"non_ansi_ports": true` in the config.
Names stay in their emitted order in the header. Each port's direction
and type move into a separate declaration before the module logic.
Width parameters, packed aggregate types, and clock and reset ports
use the same definitions as in the default ANSI style.

For example, the ANSI header `module dut (input logic [7:0] a, output logic [7:0] y);`
has this non-ANSI spelling.

```systemverilog
module dut (a, y);
    input logic [7:0] a;
    output logic [7:0] y;
```

The same instance bindings refer to the same ports in both spellings.
For a generated example with a symbolic width, add `--non-ansi-ports`
to the positional width override command above.

`num_emitted_non_ansi_port_headers` counts each definition that emits
this kind of header with at least one visible port. A wrapper with just
clock and reset counts when a sequential descendant requires those ports.

### Instance connections

The default `named` style spells each bound port as `.port(expression)`.
Use `--instance-connection-style implicit` or set
`"instance_connection_style": "implicit"` in the config to use `.port`
when the actual signal and child port have the same identifier.
Associations with other expressions keep their explicit connections.
An open child output remains `.port()`.

```bash
cargo run --release -- --seed 42 --hierarchy-depth 1 --num-leaf-modules 2 --num-child-instances 2 \
  --flop-prob 1 --max-flops-per-module 1 --max-depth 3 --min-inputs 2 --max-inputs 2 \
  --min-outputs 2 --max-outputs 2 --min-width 4 --max-width 4 \
  --instance-connection-style implicit
```

Each child in this design receives `.clk` and `.rst_n` from the parent's
same-named signals. The first instance also has an open `.o_0()` output.

Change the final argument to `--instance-connection-style wildcard`
or set `"instance_connection_style": "wildcard"` to group the same-name
bindings under one `.*`. In the first instance, `.*` supplies `clk`
and `rst_n`.

```systemverilog
mod_42_0000 u_0 (
    .i_0(u_0__i_0),
    .i_1(u_0__i_1),
    .o_0(),
    .o_1(instout_0_5),
    .*
);
```

Every differently named or computed binding remains explicit. An
explicit `.o_0()` keeps that port open even when the parent has an
`o_0` signal. An instance with no same-name bindings keeps its named
list.

Use `--instance-connection-style positional` or set
`"instance_connection_style": "positional"` to emit the actual signals
in the child's header order. In the clocked example above, the first
instance places the open `o_0` slot between `u_0__i_1` and
`instout_0_5`. The comment marks the empty slot.

```systemverilog
mod_42_0000 u_0 (
    clk,
    rst_n,
    u_0__i_0,
    u_0__i_1,
    /* o_0 open */,
    instout_0_5
);
```

The emitter also keeps a final empty slot. This mixed-width example
leaves the fourth port of `u_2` open, with the separating comma before
the last comment.

```bash
cargo run --release -- --seed 2 --hierarchy-depth 1 --num-leaf-modules 2 --num-child-instances 3 \
  --max-depth 3 --min-inputs 2 --max-inputs 2 --min-outputs 2 --max-outputs 2 \
  --min-width 4 --max-width 8 --flop-prob 0 --instance-connection-style positional
```

This connection style works with non-ANSI declarations and positional
parameter overrides. The parameter and port association lists are
selected independently.

CLI and MCP introspection report actual [emitted association counts](api-introspection.md#emitted-port-connections-schema-156).
The seed-42 clocked example emits four `.port` associations with the
implicit style or two `.*` tokens with the wildcard style. The seed-2
positional command emits twelve slots, including one trailing open slot.
An array contributes one set of source associations for its declaration.

### Instance arrays

Use `--instance-arrays` or set `"instance_arrays": true` to group
adjacent children that use the same module definition, the same parameter
overrides, and the same set of wired outputs. A change in any of those
properties starts a new group. A group of one keeps its scalar declaration.

Each array uses the first child's name and a descending range. Given
`u_2 [1:0]`, the first child becomes `u_2[1]` and the second becomes
`u_2[0]`. For a port with distinct actuals, ANVIL concatenates them in
that order. A shared input such as the clock broadcasts to every element.
An output open on every element stays open. Each element retains its
original inputs, outputs, and independent state.
[IEEE 1800-2017 §28.3.5](https://fpga.mit.edu/6205/_static/F25/documentation/1800-2017.pdf#page=802)

```bash
cargo run --release -- --seed 0 --hierarchy-depth 1 --num-leaf-modules 1 --num-child-instances 4 \
  --flop-prob 1 --max-flops-per-module 1 --max-depth 3 --min-inputs 2 --max-inputs 2 \
  --min-outputs 2 --max-outputs 2 --min-width 4 --max-width 4 \
  --instance-arrays --instance-connection-style wildcard
```

In this design, `u_0` and `u_1` remain scalar because their wired
output sets differ. The final two children emit together.

```systemverilog
mod_0_0000 u_2 [1:0] (
    .i_0({instout_0_4, u_3__i_0}),
    .i_1({u_2__i_1, u_3__i_1}),
    .o_0({instout_2_4, instout_3_4}),
    .o_1({instout_2_5, instout_3_5}),
    .*
);
```

Add `--introspect` to see the array and element counts. The parent
module's `instance_array_elements` maps `u_2` to `u_2[1]` and `u_3`
to `u_2[0]`. Use the logical names `u_2` and `u_3` in the analysis
queries. The map supplies the names to use in SystemVerilog.

#### Focused array acceptance and state replay

The `tool_matrix` gate checks the first design in each scenario for
the expected array and element counts. With base seed 0 it covers
two clocked elements, two elements in a recursive design with non-ANSI
headers and positional connections, three elements with a shared width
override, and a scalar control with different overrides. The focused run
uses Verilator, both Yosys synthesis plans, and Icarus elaboration.

The authored testbench checks the generated clocked pair against a
four-bit reference for the two inputs and each element's state over
1,024 cycles in Icarus and Verilator. It also checks that the two
states vary independently.

<!-- book-test: skip — builds local binaries and runs external HDL tools -->
```bash
mkdir -p .cache/scratch
out=$(mktemp -d .cache/scratch/instance-arrays-XXXXXX)
export TMPDIR="$PWD/$out"
export CARGO_HOME="$PWD/.cache/cargo-home" CARGO_BUILD_JOBS=1
cargo run --release --bin tool_matrix -- --instance-arrays-gate \
  --base-seed 0 --yosys-mode both --iverilog-compile --out "$out/matrix"
iverilog -g2012 -s instance_array_states_tb -o "$out/array-state.vvp" \
  tests/fixtures/instance_array_states.sv "$out"/matrix/instance_array_clocked/*.sv
vvp "$out/array-state.vvp"
verilator --binary --timing -j 1 --top-module instance_array_states_tb \
  --Mdir "$PWD/$out/obj" tests/fixtures/instance_array_states.sv \
  "$out"/matrix/instance_array_clocked/*.sv
"$out/obj/Vinstance_array_states_tb"
```

### Grouped design files

Use `--group-design-modules` or set `"group_design_modules": true` to
write each hierarchical DUT as a single `designs/<top>.sv` under
`--out`. All definitions appear in the same order as the combined
stdout and MCP SystemVerilog. The files are streamed one module at a
time.

```bash
cargo run --release -- --seed 42 --hierarchy-depth 1 --num-leaf-modules 2 --num-child-instances 2 \
  --count 2 --group-design-modules --out .cache/scratch/grouped-designs
```

The manifest has two design records. Each record's `grouped_sv_path`
is relative to the output directory, and every module entry in that
design points to the same file. Each top has its own file. If the
directory also contains per-module output from an earlier run, the
current manifest identifies the files for the current run.

For the same option through MCP, supply
`"group_design_modules": true` in the config. `generate` and the
introspection artifact report the relative save path as
`grouped_sv_path`. Read the existing SystemVerilog resource to obtain
the file contents. Flat DUTs already write one file per module.

A `tool_matrix` scenario with `group_design_modules` records one file in
its design report and in its scenario manifest. Every definition's
`file` points to `grouped_sv_path`. The downstream tools receive that
combined source, and `--resume` checks the combined file against the
stored hash or regenerated bytes.

### Focused hierarchy syntax gate

The gate uses emitted counts for the first artifact in each scenario.
The split and grouped scenarios use the same seed and generation settings.
The gate compares their tops, definition metrics and complete source bytes
in module order. Every grouped definition must point to `designs/<top>.sv`.

| Scenario at base seed 0 | Required source forms |
| --- | --- |
| Output conditional | One bare generate `if` |
| Inline iterator | One inline genvar inside an explicit region |
| Split and grouped cases | Three output `case` constructs, two inline genvars, five bare constructs and three non-ANSI headers apiece |
| Named widths | Three named parameter overrides |
| Positional widths | Three positional parameter overrides and two non-ANSI headers |
| Implicit ports | Four implicit named connections |
| Wildcard ports | Two wildcard tokens |
| Positional ports | Twelve slots including one open |

Run Verilator, both Yosys synthesis plans, and Icarus elaboration across
the nine scenarios. The census independently reads both file layouts.

<!-- book-test: skip — builds local binaries and runs external HDL tools -->
```bash
mkdir -p .cache/scratch
out=$(mktemp -d .cache/scratch/hierarchy-syntax-XXXXXX)
export TMPDIR="$PWD/$out"
export CARGO_HOME="$PWD/.cache/cargo-home" CARGO_BUILD_JOBS=1
cargo run --release --bin tool_matrix -- --hierarchy-syntax-gate \
  --base-seed 0 --yosys-mode both --iverilog-compile --out "$out/matrix"
python3 scripts/construct_census.py scan-files \
  "$out"/matrix/*/*.sv "$out"/matrix/*/designs/*.sv
```

### Portless children

Use `--no-port-module` or set `"no_port_module": true` to add one
empty module under each generated hierarchy top. The module definition
omits the port list and its `u_no_ports` instance has empty parentheses.
Flat DUTs ignore this setting. The default is off.

```bash
cargo run --release -- --seed 42 --hierarchy-depth 1 --num-leaf-modules 2 --num-child-instances 2 \
  --no-port-module --group-design-modules --out .cache/scratch/portless-dut
```

In `designs/mod_42_0002.sv`, the added definition reads
`module mod_42_0002_no_ports;` and the top contains
`mod_42_0002_no_ports u_no_ports ();`. The child has no ports, bindings,
parameters or state. ANVIL adds it after building the ordinary DUT, so
the top name, I/O, logic, seeded sequence and planned children stay the
same. Total module and instance counts include the extra child. It uses
the same compact spelling with non-ANSI headers, any instance connection
style or instance arrays enabled. Synthesis may remove the empty cell.

The example's design metrics count one `num_emitted_no_port_module_headers`
and one `num_emitted_no_port_instances`. Per-module metrics place the
header count on the new definition and the instance count on the top.
MCP accepts the setting in `config` and `analyze` reports
`u_no_ports` with role `no_port_child` and empty input bindings and output
support.

#### Focused portless-child acceptance

The focused gate requires one portless header and instance in each of a
clocked DUT and a recursive non-ANSI DUT. A same-seed clocked control
disables the setting. The flat control enables it and still emits zero
of either form. The counts come from the first artifact of each scenario.
This command runs lint, both Yosys synthesis plans, and Icarus elaboration
on all four cases. The census independently counts two `hdr.no_port_list`
and two `inst.no_ports` occurrences across the outputs.

<!-- book-test: skip — builds local binaries and runs external HDL tools -->
```bash
mkdir -p .cache/scratch
out=$(mktemp -d .cache/scratch/no-port-modules-XXXXXX)
export TMPDIR="$PWD/$out"
export CARGO_HOME="$PWD/.cache/cargo-home" CARGO_BUILD_JOBS=1
cargo run --release --bin tool_matrix -- --no-port-modules-gate \
  --base-seed 0 --yosys-mode both --iverilog-compile --out "$out/matrix"
python3 scripts/construct_census.py scan-files "$out"/matrix/*/*.sv
```

## Provenance

<!--provenance-->
- Run records and older evidence: decision `0030`.
- Structural deduplication and the duplicate-prone scenario: `HIERARCHY-AWARE-IDENTITY`, `HIERARCHY-AWARE-IDENTITY.2`, `HIERARCHY-AWARE-IDENTITY.4` and `HIERARCHY-AWARE-IDENTITY.5`.
- Combinational and sequential proofs: `HIERARCHY-SEMANTIC-IDENTITY.1`, `HIERARCHY-SEMANTIC-IDENTITY.2` and `IDENTITY-DEEPENING.3b`.
<!--/provenance-->
