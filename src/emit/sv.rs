//! SystemVerilog pretty-printer. Assumes IR invariants hold; does not
//! validate.
//!
//! Flops use the rising clock edge of their domain and the reset behavior
//! specified in the IR. Generated flops use active-low asynchronous reset.
//! A memory's block has the clock and no reset.

use crate::config::{
    IfChainQualifier, InstanceConnectionStyle, IntegerOutputType, OutputGenerateForm, SvVersion,
    WidthParameterType,
};
use crate::ir::{
    AggregateGroup, AggregateKind, AggregateLayout, BitQueryOp, Design, Direction, Flop,
    ForFoldKind, GateOp, GuardedOp, Instance, InstanceId, InstanceRole, LogicOp, MemKind, Module,
    Node, NodeId, Port, PortId, PowerExponent, ResetKind, SignedOp,
};
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fmt::{Arguments, Write};
use tracing::{debug, info, instrument};

#[instrument(level = "info", skip(m), fields(module = %m.name))]
pub fn to_sv(m: &Module) -> String {
    to_sv_versioned(m, SvVersion::default())
}

/// `SV-VERSION-TARGETING.2b.1` — emit a single module targeting a chosen
/// IEEE 1800 standard. `sv_version` is the down-gating capability bound,
/// threaded to the construct sites (`to_sv_with_modules`); the whole
/// current emitted subset is 1800-2012-valid, so every target produces
/// byte-identical output today (the down-gating guarantee over the current
/// subset — `.3` is the first version-distinctive up-opt). `to_sv`
/// delegates here with `SvVersion::default()`, so existing callers are
/// byte-identical.
#[instrument(level = "info", skip(m), fields(module = %m.name, sv_version = ?sv_version))]
pub fn to_sv_versioned(m: &Module, sv_version: SvVersion) -> String {
    assert!(
        m.instances.is_empty(),
        "hierarchical modules require emit::to_sv_in_design or emit::to_sv_design"
    );
    to_sv_with_modules(m, None, sv_version)
}

#[instrument(level = "info", skip(m, design), fields(module = %m.name))]
pub fn to_sv_in_design(m: &Module, design: &Design) -> String {
    to_sv_in_design_versioned(m, design, SvVersion::default())
}

/// `SV-VERSION-TARGETING.2b.1` — version-aware counterpart of
/// `to_sv_in_design`. See `to_sv_versioned`.
#[instrument(level = "info", skip(m, design), fields(module = %m.name, sv_version = ?sv_version))]
pub fn to_sv_in_design_versioned(m: &Module, design: &Design, sv_version: SvVersion) -> String {
    let modules = build_module_lookup(design);
    to_sv_with_modules(m, Some(&modules), sv_version)
}

#[instrument(level = "info", skip(design), fields(top = %design.top))]
pub fn to_sv_design(design: &Design) -> String {
    to_sv_design_versioned(design, SvVersion::default())
}

/// `SV-VERSION-TARGETING.2b.1` — version-aware counterpart of
/// `to_sv_design`. See `to_sv_versioned`.
#[instrument(level = "info", skip(design), fields(top = %design.top, sv_version = ?sv_version))]
pub fn to_sv_design_versioned(design: &Design, sv_version: SvVersion) -> String {
    let mut out = String::new();
    for (separator, module) in design_sv_chunks(design, sv_version) {
        out.push_str(separator);
        out.push_str(&module);
    }
    out
}

/// Write the combined design in module order, buffering one module at a time.
pub fn write_sv_design_versioned(
    design: &Design,
    sv_version: SvVersion,
    mut out: impl std::io::Write,
) -> std::io::Result<()> {
    for (separator, module) in design_sv_chunks(design, sv_version) {
        out.write_all(separator.as_bytes())?;
        out.write_all(module.as_bytes())?;
    }
    out.flush()
}

fn design_sv_chunks(
    design: &Design,
    sv_version: SvVersion,
) -> impl Iterator<Item = (&'static str, String)> + '_ {
    let modules = build_module_lookup(design);
    design
        .modules
        .iter()
        .enumerate()
        .map(move |(index, module)| {
            let separator = if index == 0 { "" } else { "\n\n" };
            (
                separator,
                to_sv_with_modules(module, Some(&modules), sv_version),
            )
        })
}

pub(crate) fn build_module_lookup(design: &Design) -> BTreeMap<&str, &Module> {
    design
        .modules
        .iter()
        .map(|module| (module.name.as_str(), module))
        .collect()
}

fn emits_non_ansi_header(m: &Module, modules: Option<&BTreeMap<&str, &Module>>) -> bool {
    m.non_ansi_ports
        && !m.emits_no_port_list()
        && (!m.outputs.is_empty() || m.emitted_input_ports_in(modules).next().is_some())
}

enum InlineParameterOverride<'a> {
    Named(&'a [(String, u32)]),
    Positional(u32),
}

fn inline_parameter_override<'a>(
    parent: &Module,
    child: &Module,
    instance: &'a Instance,
) -> Option<InlineParameterOverride<'a>> {
    if !parent.defparam_bindings(instance).is_empty() {
        return None;
    }
    match instance.param_bindings.as_slice() {
        [] => None,
        // The declared width parameter occupies the only positional slot.
        [(name, value)]
            if parent.positional_param_overrides
                && child
                    .param_env
                    .as_ref()
                    .is_some_and(|env| &env.name == name) =>
        {
            Some(InlineParameterOverride::Positional(*value))
        }
        bindings => Some(InlineParameterOverride::Named(bindings)),
    }
}

#[derive(Default)]
pub(crate) struct InterfaceSyntaxCounts {
    pub(crate) non_ansi_headers: usize,
    pub(crate) two_state_output_ports: usize,
    pub(crate) native_integer_output_ports_by_type: BTreeMap<String, usize>,
    pub(crate) direct_packed_array_ports: usize,
    pub(crate) named_overrides: usize,
    pub(crate) positional_overrides: usize,
}

pub(crate) fn interface_syntax_counts<'a>(
    modules: impl IntoIterator<Item = &'a Module>,
    lookup: Option<&BTreeMap<&str, &Module>>,
) -> InterfaceSyntaxCounts {
    let mut counts = InterfaceSyntaxCounts::default();
    for m in modules {
        counts.non_ansi_headers += usize::from(emits_non_ansi_header(m, lookup));
        if let Some(layout) = &m.aggregate_layout {
            counts.direct_packed_array_ports += aggregate_port_groups(m, layout)
                .filter(|(group, ports, _)| {
                    direct_packed_array_bounds(m, &layout.kind, group, ports).is_some()
                })
                .count();
        }
        if m.two_state_outputs || m.integer_output_type != IntegerOutputType::Packed {
            for port in ordinary_output_ports(m) {
                if let Some(native) = native_output_keyword(m, port) {
                    *counts
                        .native_integer_output_ports_by_type
                        .entry(native.to_string())
                        .or_default() += 1;
                } else if m.two_state_outputs {
                    counts.two_state_output_ports += 1;
                }
            }
        }
        let Some(lookup) = lookup else { continue };
        if m.defparam_overrides
            || m.instances
                .iter()
                .all(|instance| instance.param_bindings.is_empty())
        {
            continue;
        }
        for group in m.emitted_instance_groups() {
            let instance = &group[0];
            let child = lookup
                .get(instance.module.as_str())
                .expect("child module exists in design");
            match inline_parameter_override(m, child, instance) {
                Some(InlineParameterOverride::Named(_)) => counts.named_overrides += 1,
                Some(InlineParameterOverride::Positional(_)) => counts.positional_overrides += 1,
                None => {}
            }
        }
    }
    counts
}

fn emit_module_header(out: &mut String, m: &Module, modules: Option<&BTreeMap<&str, &Module>>) {
    // Phase 5: optional single width `parameter`. Defaults to the
    // concrete design width the body was built at, so a default
    // instantiation elaborates byte-identically to the
    // un-parameterized module (valid by construction). `param_env`
    // is `None` for every pre-Phase-5 / default-off module, in which
    // case emission is byte-identical to before.
    if let Some(env) = &m.param_env {
        writeln!(out, "module {} #(", m.name).unwrap();
        let declaration_type = match m.width_parameter_type {
            WidthParameterType::Int => "int ",
            WidthParameterType::Untyped => "",
            WidthParameterType::Logic => "logic signed [31:0] ",
        };
        writeln!(
            out,
            "    parameter {declaration_type}{} = {}",
            env.name, env.design_value
        )
        .unwrap();
        write!(out, ")").unwrap();
    } else {
        write!(out, "module {}", m.name).unwrap();
    }
    if m.emits_no_port_list() {
        writeln!(out, ";\n").unwrap();
        return;
    }
    writeln!(out, " (").unwrap();

    let mut first = true;
    let mut port_declarations = String::new();
    let non_ansi = emits_non_ansi_header(m, modules);
    let mut emit_port = |name: &str, declaration: Arguments<'_>| {
        if !first {
            writeln!(out, ",").unwrap();
        }
        first = false;
        if non_ansi {
            write!(out, "    {name}").unwrap();
            writeln!(port_declarations, "    {declaration} {name};").unwrap();
        } else {
            write!(out, "    {declaration} {name}").unwrap();
        }
    };

    // Phase 5b: ports that were folded into a packed aggregate are
    // skipped in the flat port list and replaced by one aggregate
    // port per side. Empty sets (default-off) ⇒ no port is skipped.
    let agg_in_ids =
        aggregate_member_ids(m.aggregate_layout.as_ref().and_then(|l| l.inputs.as_ref()));

    // Port list. Control ports are visible iff the module carries
    // sequential state locally or through instantiated descendants.
    for p in m.emitted_input_ports_in(modules) {
        if agg_in_ids.contains(&p.id) {
            continue;
        }
        emit_port(
            &p.name,
            format_args!("input  logic {}", param_width_decl(m, p)),
        );
    }
    let output_type = if m.two_state_outputs { "bit" } else { "logic" };
    for p in ordinary_output_ports(m) {
        if let Some(native) = native_output_keyword(m, p) {
            emit_port(&p.name, format_args!("output {native} unsigned"));
        } else {
            emit_port(
                &p.name,
                format_args!("output {output_type} {}", param_width_decl(m, p)),
            );
        }
    }
    // Phase 5b: the aggregate ports replace their folded members.
    if let Some(layout) = &m.aggregate_layout {
        for (group, ports, direction) in aggregate_port_groups(m, layout) {
            if let Some((outer, inner)) = direct_packed_array_bounds(m, &layout.kind, group, ports)
            {
                emit_port(
                    &group.port_name,
                    format_args!("{direction} logic [{outer}:0][{inner}:0]"),
                );
            } else {
                emit_port(
                    &group.port_name,
                    format_args!("{direction} {}", group.type_name),
                );
            }
        }
    }
    writeln!(out).unwrap();
    writeln!(out, ");").unwrap();
    out.push_str(&port_declarations);
    writeln!(out).unwrap();
}

fn to_sv_with_modules(
    m: &Module,
    modules: Option<&BTreeMap<&str, &Module>>,
    sv_version: SvVersion,
) -> String {
    // `sv_version` is the threaded down-gating capability bound
    // (`SV-VERSION-TARGETING.2b.1`): construct-emission sites consult
    // `sv_version.permits(introduced_standard)` before emitting a
    // version-distinctive construct. `union soft` (1800-2023) is the one construct
    // above 2012 today; every other construct below is permitted at every target.
    //
    // Emitter is a dumb serialiser. It assumes all IR invariants —
    // including Rule 18 (no orphan gates) — were enforced upstream
    // during construction. The emitter walks `m.nodes` in order and
    // writes a wire declaration + assign for each Gate, plus a flop
    // declaration + always_ff branch for each Flop, plus explicit
    // child-module instantiations and output drives. No filtering, no
    // reachability checks.
    let (names, counters) = build_names(m);
    debug!(per_kind = ?counters, "build_names: per-kind counters assigned");
    let instance_outputs = build_instance_output_index(m);
    info!(
        gates = m
            .nodes
            .iter()
            .filter(|n| matches!(n, Node::Gate { .. }))
            .count(),
        flops = m.flops.len(),
        instances = m.instances.len(),
        inputs = m.inputs.len(),
        outputs = m.outputs.len(),
        sv_version = ?sv_version,
        "✍️ emit SV"
    );
    let mut out = String::new();
    writeln!(out, "// Generated by anvil. Module: {}", m.name).unwrap();
    if m.module_compilation_directives {
        out.push_str(concat!(
            "`resetall\n",
            "`default_nettype none\n",
            "`timescale 1ns/1ps\n",
        ));
    }
    let power_tables = power_table_exponents(m);
    // The package shares the time scale, and the module retains its own
    // cell boundary and logical starting line.
    let power_width_package = emits_power_width_package(m, &power_tables)
        .then(|| emit_power_width_package(&mut out, m, modules, &power_tables));
    if m.module_compilation_directives {
        out.push_str("`celldefine\n");
        writeln!(out, "`line 1 \"{}.sv\" 0", m.name).unwrap();
    }
    let output_assignment_macros = uses_output_assignment_macros(m) && !m.drives.is_empty();
    let macro_selector = match m.drives.len() % 3 {
        0 => Some("ANVIL_DUT_ASSIGN_DIRECT"),
        2 => Some("ANVIL_DUT_ASSIGN_NESTED"),
        _ => None,
    };
    if output_assignment_macros {
        if let Some(selector) = macro_selector {
            writeln!(out, "`define {selector}").unwrap();
        }
        if m.output_assignment_include {
            writeln!(out, "`include \"{}\"", super::OUTPUT_ASSIGNMENT_HEADER).unwrap();
        } else {
            out.push_str(super::OUTPUT_ASSIGNMENT_HEADER_SOURCE);
        }
    }
    // Phase 5b: packed-aggregate emitter projection
    // (`PHASE-5B-AGGREGATES.2.1`). When present, a contiguous
    // same-direction data-port group is rendered as one packed
    // `struct` typedef + a single aggregate port + boundary alias
    // wires/assigns; the flat IR body below is byte-identical.
    // `aggregate_layout == None` (default-off) ⇒ byte-identical.
    if let Some(layout) = &m.aggregate_layout {
        for (group, ports, _) in aggregate_port_groups(m, layout) {
            if direct_packed_array_bounds(m, &layout.kind, group, ports).is_none() {
                render_aggregate_typedef(&mut out, group, ports, &layout.kind);
            }
        }
    }
    emit_module_header(&mut out, m, modules);

    // Phase 5b: boundary alias declarations. Input fields alias to
    // same-named `wire`s so every existing body reference resolves
    // unchanged; grouped outputs become internal `logic` (the body's
    // `assign <name> = …;` is byte-identical) and are driven onto the
    // aggregate at the end. Emitted only when a layout is present.
    if let Some(layout) = &m.aggregate_layout {
        if let Some(g) = &layout.inputs {
            for (idx, (field, pid)) in g.fields.iter().enumerate() {
                let port = m.inputs.iter().find(|p| p.id == *pid).unwrap();
                writeln!(
                    out,
                    "    wire {} {} = {}{};",
                    width_decl(port.width),
                    port.name,
                    g.port_name,
                    aggregate_field_accessor(&layout.kind, idx, field)
                )
                .unwrap();
            }
        }
        if let Some(g) = &layout.outputs {
            for (_field, pid) in &g.fields {
                let port = m.outputs.iter().find(|p| p.id == *pid).unwrap();
                writeln!(out, "    logic {} {};", width_decl(port.width), port.name).unwrap();
            }
        }
        writeln!(out).unwrap();
    }

    emit_power_tables(&mut out, m, power_tables, power_width_package.as_deref());

    // Flop register declarations.
    for flop in &m.flops {
        writeln!(
            out,
            "    logic {} {};",
            param_width_decl_w(m, flop.width),
            flop_name(flop.id)
        )
        .unwrap();
    }
    if m.has_local_flops() {
        writeln!(out).unwrap();
    }

    // Phase 6 (PHASE-6-ADVANCED-MOTIFS.2.1a): inferrable-memory
    // declarations — a packed-data unpacked-depth array + its
    // registered read-data signal. Empty `m.memories` (default)
    // emits nothing → byte-identical.
    for mem in &m.memories {
        let depth = 1u128 << mem.addr_width;
        writeln!(
            out,
            "    logic {} mem_{} [0:{}];",
            width_decl(mem.data_width),
            mem.id,
            depth - 1
        )
        .unwrap();
        for read_port in 0..mem.read_addresses.len() {
            writeln!(
                out,
                "    logic {} {};",
                width_decl(mem.data_width),
                memrd_name(mem.id, read_port as u32)
            )
            .unwrap();
        }
    }
    if !m.memories.is_empty() {
        writeln!(out).unwrap();
    }

    // Phase 6 (PHASE-6-ADVANCED-MOTIFS.3.2a): generated-encoding FSM
    // declarations — the encoded-state register, its next-state
    // combinational signal, and the registered Moore output. Empty
    // `m.fsms` (default) emits nothing → byte-identical.
    for fsm in &m.fsms {
        let sw = fsm.encoding.state_width(fsm.num_states);
        let state = fsm_state_name(fsm.id);
        let next = fsm_next_name(fsm.id);
        if m.fsm_state_enum {
            let ty = format!("fsm_{}_state_t", fsm.id);
            writeln!(out, "    typedef enum logic {} {{", width_decl(sw)).unwrap();
            for index in 0..fsm.num_states {
                let comma = if index + 1 == fsm.num_states { "" } else { "," };
                let name = fsm_state_constant_name(fsm.id, index);
                let value = fsm_state_lit(fsm.encoding, fsm.num_states, index);
                writeln!(out, "        {name} = {value}{comma}").unwrap();
            }
            writeln!(out, "    }} {ty};").unwrap();
            writeln!(out, "    {ty} {state}, {next};").unwrap();
        } else {
            writeln!(out, "    logic {} {state};", width_decl(sw)).unwrap();
            writeln!(out, "    logic {} {next};", width_decl(sw)).unwrap();
        }
        writeln!(
            out,
            "    logic {} {};",
            width_decl(fsm.out_width),
            fsm_out_name(fsm.id)
        )
        .unwrap();
    }
    if !m.fsms.is_empty() {
        writeln!(out).unwrap();
    }

    // `STRUCTURED-EMISSION-EXPANSION.10b` — the set of gates absorbed as
    // multi-gate-cone `function automatic` interiors (decision `0016`). Each is
    // used exactly once, so its module-level `wire` declaration and inline
    // `assign` are both suppressed below — it lives only as a function-local.
    // Default-off: `cone_function_gates` empty ⇒ set empty ⇒ byte-identical.
    let cone_interior: std::collections::BTreeSet<NodeId> =
        m.cone_function_gates.values().flatten().copied().collect();

    // `STRUCTURED-EMISSION-EXPANSION.12b` — the set of gates co-emitted as
    // multi-output `task automatic` members (decision `0025`). Each keeps its
    // module wire (unlike a cone interior — members are co-equal roots, not
    // absorbed), but its inline `assign` below becomes a passthrough from its
    // `<name>__mtv` task-output var. Default-off: `multi_output_task_groups`
    // empty ⇒ set empty ⇒ byte-identical.
    let mo_task_member: std::collections::BTreeSet<NodeId> = m
        .multi_output_task_groups
        .iter()
        .flat_map(|(leader, partners)| std::iter::once(*leader).chain(partners.iter().copied()))
        .collect();

    // Internal signal declarations for every Gate node and every
    // instance-output node. Most gates are driven by continuous assigns
    // (`wire`); structured case/casez/for-fold gates are declared as
    // `logic` because their dynamic form is procedural. A structured
    // gate whose controlling inputs are already constant is still
    // declared `logic` but emitted as a continuous assignment below.
    // Instance outputs are plain wires driven by child-module port
    // connections.
    let kept_gate = kept_gate_signal(m);
    for (idx, node) in m.nodes.iter().enumerate() {
        match node {
            Node::Gate {
                op,
                operands,
                width,
                ..
            } => {
                // `STRUCTURED-EMISSION-EXPANSION.10b` — a gate absorbed as a
                // cone-function interior has no module-level wire (it is a
                // function-local). Default-off ⇒ never taken.
                if cone_interior.contains(&(idx as NodeId)) {
                    continue;
                }
                if emits_enum_case_result(m, node) {
                    let name = names[idx].as_ref().expect("gate name assigned");
                    let mut values = BTreeSet::from([0]);
                    values.extend(
                        operands[1..]
                            .iter()
                            .map(|&id| constant_value(m, id).expect("enum case arm is a constant")),
                    );
                    writeln!(out, "    enum logic {} {{", width_decl(*width)).unwrap();
                    for (index, &value) in values.iter().enumerate() {
                        let comma = if index + 1 == values.len() { "" } else { "," };
                        writeln!(
                            out,
                            "        {} = {width}'h{value:x}{comma}",
                            enum_case_member(name, value)
                        )
                        .unwrap();
                    }
                    writeln!(out, "    }} {name};").unwrap();
                    continue;
                }
                let decl_kind = if matches!(
                    op,
                    GateOp::CaseMux | GateOp::CasezMux | GateOp::ForFold { .. }
                ) {
                    "logic"
                } else {
                    "wire"
                };
                let attribute = if kept_gate == Some(idx as NodeId) {
                    "(* keep *) "
                } else {
                    ""
                };
                writeln!(
                    out,
                    "    {attribute}{} {} {};",
                    decl_kind,
                    param_width_decl_w(m, *width),
                    names[idx].as_ref().expect("gate name assigned")
                )
                .unwrap();
                // `SV-VERSION-TARGETING.3b.2` — internal IEEE-1800-2023
                // `union soft` overlay variable for a marked low-bits slice
                // (the narrow member `n` aliases the low bits of the wide
                // member `w`, so it equals `src[width-1:0]`).
                if let Some((_, src_width)) = soft_union_slice_overlay(m, idx, sv_version) {
                    writeln!(
                        out,
                        "    union soft {{ logic {} w; logic {} n; }} {}__u;",
                        param_width_decl_w(m, src_width),
                        param_width_decl_w(m, *width),
                        names[idx].as_ref().expect("gate name assigned"),
                    )
                    .unwrap();
                }
            }
            Node::InstanceOutput { width, .. } => {
                writeln!(
                    out,
                    "    wire {} {};",
                    param_width_decl_w(m, *width),
                    names[idx]
                        .as_ref()
                        .expect("instance-output name assigned by build_names")
                )
                .unwrap();
            }
            _ => {}
        }
    }
    writeln!(out).unwrap();

    // `STRUCTURED-EMISSION-EXPANSION.2b.1` — combinational `function
    // automatic` declarations for gates marked by the
    // `crate::ir::function_emit` pass (the function-emit projection,
    // decision `0012`). A marked gate's value is computed by a `<wire>__f`
    // function over its direct operands; the gate's continuous assign
    // below becomes a call. Default-off: `function_emit_gates` empty ⇒
    // nothing emitted ⇒ byte-identical. Behaviour-preserving by
    // construction (the function returns exactly the gate's value).
    let mut emitted_function = false;
    for (idx, _node) in m.nodes.iter().enumerate() {
        if let Some((op, operands, width)) = function_emit_gate(m, idx) {
            let name = names[idx].as_ref().expect("gate name assigned");
            out.push_str(&render_gate_function_decl(m, name, op, operands, width));
            emitted_function = true;
        }
    }
    if emitted_function {
        writeln!(out).unwrap();
    }

    // `STRUCTURED-EMISSION-EXPANSION.4b` — single-level `generate for` loops
    // for `{N{x}}` replication gates marked by the `crate::ir::generate_loop`
    // pass (the generate-loop projection, decision `0013`). A marked gate's
    // value is produced by a `genvar` + `generate for` over the replication
    // count; the gate's continuous assign below is suppressed. Default-off:
    // `generate_loop_gates` empty ⇒ nothing emitted ⇒ byte-identical. The
    // unrolled loop is byte-equivalent to the inline `{N{x}}`, so this is
    // behaviour-preserving by construction.
    let mut emitted_generate_loop = false;
    for (idx, _node) in m.nodes.iter().enumerate() {
        if let Some((lane, n)) = generate_loop_gate(m, idx) {
            let name = names[idx].as_ref().expect("gate name assigned");
            out.push_str(&render_generate_loop_block(name, lane, n, m, &names));
            emitted_generate_loop = true;
        }
    }
    if emitted_generate_loop {
        writeln!(out).unwrap();
    }

    // `STRUCTURED-EMISSION-EXPANSION-2.1b.1` — TWO-LEVEL `generate for` loops
    // for the `{K{x}}` replication gates with a factorable `K` marked by the
    // `crate::ir::nested_generate_loop` pass (the tenth structured surface). A
    // marked gate's value is produced by a `for` inside a `for` over a
    // factorisation `K = A*B` of the replication count, driving one `LW`-wide
    // group per inner iteration from the lane; the gate's continuous assign
    // below is suppressed.
    // Default-off: `nested_generate_loop_gates` empty ⇒ nothing emitted ⇒
    // byte-identical. The doubly-unrolled loop tiles `[0, K*LW)` with `K`
    // copies of the lane, which is what `{K{x}}` means, so this is
    // behaviour-preserving by construction.
    let mut emitted_nested_generate_loop = false;
    for (idx, _node) in m.nodes.iter().enumerate() {
        if let Some((lane, a, b)) = nested_generate_loop_gate(m, idx) {
            let name = names[idx].as_ref().expect("gate name assigned");
            out.push_str(&render_nested_generate_loop_block(
                name, lane, a, b, m, &names,
            ));
            emitted_nested_generate_loop = true;
        }
    }
    if emitted_nested_generate_loop {
        writeln!(out).unwrap();
    }

    // `STRUCTURED-EMISSION-EXPANSION.6b.1` — combinational `task automatic`
    // declarations + `always_comb` calls for gates marked by the
    // `crate::ir::task_emit` pass (the task-emit projection, decision
    // `0014`). A marked gate's value is computed by a `<wire>__t` procedural
    // task over its direct operands, called from an `always_comb` into a
    // `<wire>__tv` output var; the gate's continuous assign below becomes a
    // passthrough `assign <wire> = <wire>__tv;`. Default-off:
    // `task_emit_gates` empty ⇒ nothing emitted ⇒ byte-identical.
    // Behaviour-preserving by construction (the task writes exactly the
    // gate's value into the output var).
    let mut emitted_task = false;
    for (idx, _node) in m.nodes.iter().enumerate() {
        if let Some((op, operands, width)) = task_emit_gate(m, idx) {
            let name = names[idx].as_ref().expect("gate name assigned");
            out.push_str(&render_gate_task_decl(m, name, op, operands, width));
            out.push_str(&render_gate_task_call(m, name, operands, width, &names));
            emitted_task = true;
        }
    }
    if emitted_task {
        writeln!(out).unwrap();
    }

    // `STRUCTURED-EMISSION-EXPANSION.12b` — multi-output combinational
    // `task automatic` declarations + `always_comb` calls for the co-supported
    // gate groups marked by the `crate::ir::multi_output_task_emit` pass (decision
    // `0025`). Each group renders ONE `<leader>__mt` task with one `output` per
    // member and a deduplicated `input` list over the members' shared non-constant
    // operands, called once from `always_comb` into per-member `<member>__mtv`
    // vars; each member's continuous assign below becomes a passthrough
    // `assign <member> = <member>__mtv;`. Default-off: `multi_output_task_groups`
    // empty ⇒ nothing emitted ⇒ byte-identical. Behaviour-preserving by
    // construction (each output is the member gate's exact operation over the
    // shared formals). Emitted in leader-NodeId order (`BTreeMap`) for determinism.
    let mut emitted_multi_output_task = false;
    for (&leader, partners) in &m.multi_output_task_groups {
        let mut members: Vec<NodeId> = std::iter::once(leader)
            .chain(partners.iter().copied())
            .collect();
        members.sort_unstable();
        let params = multi_output_task_params(m, &members);
        out.push_str(&render_multi_output_task_decl(
            m, leader, &members, &params, &names,
        ));
        out.push_str(&render_multi_output_task_call(
            m, leader, &members, &params, &names,
        ));
        emitted_multi_output_task = true;
    }
    if emitted_multi_output_task {
        writeln!(out).unwrap();
    }

    // `STRUCTURED-EMISSION-EXPANSION.10b` — multi-gate-cone `function automatic`
    // declarations for cones marked by the `crate::ir::cone_function_emit` pass
    // (the cone-function projection, decision `0016`). Each cone root's value is
    // computed by a `<root>__cf` function whose body folds the root + its
    // single-use interior gates into a topo-ordered straight-line body over the
    // cone's boundary leaves; the root's continuous assign below becomes a call,
    // and the interior gates' module wires + assigns are suppressed. Default-off:
    // `cone_function_gates` empty ⇒ nothing emitted ⇒ byte-identical. The
    // function returns exactly the cone's value, so this is behaviour-preserving
    // by construction. Emitted in root-NodeId order (`BTreeMap`) for
    // determinism.
    let mut emitted_cone_function = false;
    for (&root, interior) in &m.cone_function_gates {
        out.push_str(&render_cone_function_decl(m, root, interior, &names));
        emitted_cone_function = true;
    }
    if emitted_cone_function {
        writeln!(out).unwrap();
    }

    // `STRUCTURED-EMISSION-EXPANSION.15b` — procedural `always_comb` `if`/`else`
    // blocks for the 2:1 `Mux` gates marked by the `crate::ir::mux_if_emit` pass
    // (the procedural-conditional projection, decision `0027`). Each marked mux's
    // value is computed by `if (<sel>) <wire>__cv = <a>; else <wire>__cv = <b>;`
    // in an `always_comb` writing a `<wire>__cv` output var; the gate's continuous
    // assign below becomes a passthrough `assign <wire> = <wire>__cv;`. Default-off:
    // `mux_if_gates` empty ⇒ nothing emitted ⇒ byte-identical. Behaviour-preserving
    // by construction — the `if`/`else` writes exactly the ternary's value
    // (`sel == 1 ⇒ a` operand 1, `sel == 0 ⇒ b` operand 2). The `<wire>__cv` decl
    // is emitted here (before the assign loop) like the task `<wire>__tv` var.
    // Emitted in NodeId order (`BTreeSet`) for determinism.
    let mut emitted_mux_if = false;
    for &id in &m.mux_if_gates {
        let idx = id as usize;
        let Node::Gate {
            operands, width, ..
        } = &m.nodes[idx]
        else {
            continue;
        };
        let name = names[idx].as_ref().expect("gate name assigned");
        let cv = format!("{name}__cv");
        let sel = node_ref(operands[0], m, &names);
        let a = node_ref(operands[1], m, &names);
        let b = node_ref(operands[2], m, &names);
        writeln!(out, "    logic {} {};", param_width_decl_w(m, *width), cv).unwrap();
        writeln!(out, "    always_comb begin").unwrap();
        writeln!(out, "        if ({sel}) {cv} = {a};").unwrap();
        writeln!(out, "        else {cv} = {b};").unwrap();
        writeln!(out, "    end").unwrap();
        emitted_mux_if = true;
    }
    if emitted_mux_if {
        writeln!(out).unwrap();
    }

    // Combinational drivers for every gate. Fully static structured
    // gates are lowered here too; keeping them out of `always_comb`
    // avoids empty-sensitivity warnings in strict downstream tools.
    let primitives: BTreeMap<_, _> = m
        .emitted_gate_primitives()
        .map(|(id, keyword, _)| (id, keyword))
        .collect();
    for (idx, node) in m.nodes.iter().enumerate() {
        if let Node::Gate {
            op,
            operands,
            width,
            ..
        } = node
        {
            // `STRUCTURED-EMISSION-EXPANSION.4b` — a `{N{x}}` replication
            // marked for the `generate for` loop projection is driven by the
            // generate block emitted above instead of the inline
            // `assign <wire> = {N{x}};`. Checked first (the generate-loop and
            // function-emit / soft_union projections are disjoint by the
            // annotation rule). Default-off ⇒ never taken.
            // `STRUCTURED-EMISSION-EXPANSION.10b` — a gate absorbed as a
            // cone-function interior has no inline assign (it is a
            // function-local inside the cone's `<root>__cf`; its module wire is
            // suppressed above). Checked first. Default-off => never taken.
            if cone_interior.contains(&(idx as NodeId)) {
                continue;
            }
            if generate_loop_gate(m, idx).is_some() {
                continue;
            }
            // `STRUCTURED-EMISSION-EXPANSION-2.1b.1` — likewise for a `{K{x}}`
            // gate marked for the TWO-LEVEL projection: the nested generate
            // block emitted above is its driver. Disjoint from every sibling
            // projection by the annotation rule (the tenth pass runs last and
            // excludes all nine, `generate_loop` non-vacuously — the two share
            // one candidate pool). Default-off ⇒ never taken.
            if nested_generate_loop_gate(m, idx).is_some() {
                continue;
            }
            if matches!(
                op,
                GateOp::CaseMux | GateOp::CasezMux | GateOp::ForFold { .. }
            ) {
                if let Some(rhs) = render_static_structured_gate(*op, operands, *width, m, &names) {
                    writeln!(
                        out,
                        "    assign {} = {};",
                        names[idx].as_ref().unwrap(),
                        rhs
                    )
                    .unwrap();
                }
                continue;
            }
            // `SV-VERSION-TARGETING.3b.2` — a marked low-bits slice on a
            // 2023 target is driven through the internal `union soft` overlay
            // (`u.w = src; gate = u.n`) instead of `src[hi:0]`. Below 2023 the
            // overlay is `None`, so this down-gates to the plain slice.
            if let Some((src, _)) = soft_union_slice_overlay(m, idx, sv_version) {
                let name = names[idx].as_ref().unwrap();
                let src_ref = node_ref(src, m, &names);
                writeln!(out, "    assign {name}__u.w = {src_ref};").unwrap();
                writeln!(out, "    assign {name} = {name}__u.n;").unwrap();
                continue;
            }
            // `STRUCTURED-EMISSION-EXPANSION.2b.1` — a gate marked for
            // function emission is driven by a call to its `<wire>__f`
            // `function automatic` (declared above) instead of the inline
            // operation. Mutually exclusive with the soft_union overlay (a
            // `union soft` slice is never a function-emit candidate).
            // Default-off ⇒ never taken.
            if function_emit_gate(m, idx).is_some() {
                let name = names[idx].as_ref().unwrap();
                let call = render_gate_function_call(name, operands, m, &names);
                writeln!(out, "    assign {name} = {call};").unwrap();
                continue;
            }
            // `STRUCTURED-EMISSION-EXPANSION.6b.1` — a gate marked for task
            // emission is driven from its `<wire>__tv` output var (written by
            // the `always_comb` task call above) instead of the inline
            // operation. Mutually exclusive with the other projections (the
            // task pass runs after the three before it and excludes their
            // marks; the passes after it exclude these). Default-off ⇒
            // never taken.
            if task_emit_gate(m, idx).is_some() {
                let name = names[idx].as_ref().unwrap();
                writeln!(out, "    assign {name} = {name}__tv;").unwrap();
                continue;
            }
            // `STRUCTURED-EMISSION-EXPANSION.15b` — a 2:1 `Mux` marked for the
            // procedural `if`/`else` projection is driven from its `<wire>__cv`
            // output var (written by the `always_comb if/else` above) instead of
            // the inline ternary. Mutually exclusive with the other projections
            // (the mux-if pass runs after the six before it and excludes their
            // marks; the three after it exclude these). Default-off ⇒
            // never taken.
            if m.mux_if_gates.contains(&(idx as NodeId)) {
                let name = names[idx].as_ref().unwrap();
                writeln!(out, "    assign {name} = {name}__cv;").unwrap();
                continue;
            }
            // `STRUCTURED-EMISSION-EXPANSION.12b` — a gate that is a multi-output
            // task member is driven from its `<wire>__mtv` output var (written by
            // the group's `always_comb` task call above) instead of the inline
            // operation. Mutually exclusive with the other projections (members are
            // never sibling-marked, and a member keeps its module wire — only its
            // drive changes). Default-off ⇒ never taken.
            if mo_task_member.contains(&(idx as NodeId)) {
                let name = names[idx].as_ref().unwrap();
                writeln!(out, "    assign {name} = {name}__mtv;").unwrap();
                continue;
            }
            // `STRUCTURED-EMISSION-EXPANSION.10b` — a cone *root* is driven by a
            // call to its `<root>__cf` multi-gate-cone `function automatic`
            // (declared above) instead of the inline operation. Mutually
            // exclusive with the other projections (the cone pass runs after the
            // five before it and excludes their marks, and the four after it
            // exclude these; a root is never sibling-marked).
            // Default-off => never taken.
            if let Some(interior) = m.cone_function_gates.get(&(idx as NodeId)) {
                let name = names[idx].as_ref().unwrap();
                let call = render_cone_function_call(m, idx as NodeId, interior, &names);
                writeln!(out, "    assign {name} = {call};").unwrap();
                continue;
            }
            let name = names[idx].as_ref().unwrap();
            if let Some(&keyword) = primitives.get(&(idx as NodeId)) {
                emit_gate_primitive(&mut out, keyword, name, *width, operands, m, &names);
                continue;
            }
            let rhs = if *op == GateOp::Signed(SignedOp::Negate) {
                let signed_operand = format!("{name}__signed_input");
                let source = operands[0];
                let value = signed_operand_ref(source, m, || node_ref(source, m, &names));
                writeln!(
                    out,
                    "    wire signed {} {signed_operand} = {value};",
                    param_width_decl_w(m, *width)
                )
                .unwrap();
                format!("$unsigned(-{signed_operand})")
            } else {
                render_gate(*op, operands, *width, m, &names)
            };
            writeln!(out, "    assign {name} = {rhs};").unwrap();
        }
    }
    if !m.nodes.is_empty() {
        writeln!(out).unwrap();
    }

    // Procedural combinational blocks for structured case/casez/for-fold muxes.
    for (idx, node) in m.nodes.iter().enumerate() {
        let Node::Gate {
            op,
            operands,
            width,
            ..
        } = node
        else {
            continue;
        };
        if !matches!(
            op,
            GateOp::CaseMux | GateOp::CasezMux | GateOp::ForFold { .. }
        ) {
            continue;
        }
        let name = names[idx].as_ref().expect("gate name assigned");
        if render_static_structured_gate(*op, operands, *width, m, &names).is_some() {
            continue;
        }
        let enum_result = emits_enum_case_result(m, node);
        let case_default = || {
            if enum_result {
                enum_case_member(name, 0)
            } else {
                format!("{width}'h0")
            }
        };
        // `CAPABILITY-BREADTH-EXPANSION.4b.1` (decision `0044`) — the IEEE
        // 1800-2017 §12.5.3 qualifier prefix for this gate's `case`/`casez`
        // statement, or `""`. An empty `case_qualifiers` (the default) yields
        // `""` at every site, so the emitted bytes are unchanged **by
        // construction** rather than by test. The annotation pass never marks a
        // gate the eighth/ninth surfaces claimed, so the prefix is only ever
        // read on a branch that really writes a `case`/`casez` keyword.
        let case_qualifier = m
            .case_qualifiers
            .get(&(idx as NodeId))
            .map_or("", |q| q.prefix());
        writeln!(out, "    always_comb begin").unwrap();
        match op {
            GateOp::CaseMux => {
                let sel = node_ref(operands[0], m, &names);
                let sel_width = m.nodes[operands[0] as usize].width();
                let result = |id| {
                    if enum_result {
                        enum_case_member(
                            name,
                            constant_value(m, id).expect("enum case arm is a constant"),
                        )
                    } else {
                        node_ref(id, m, &names)
                    }
                };
                if m.case_mux_if_gates.contains(&(idx as NodeId)) {
                    // `STRUCTURED-EMISSION-EXPANSION.17b` (decision `0028`) — the
                    // eighth surface: re-express the parallel `case` as a
                    // procedural `if`/`else if` **priority chain**. The labels
                    // `SW'd{i}` are distinct constants, so the chain produces the
                    // same result as the parallel match; the trailing `else`
                    // carries the former `default` value. Behaviour-preserving.
                    let initial = qualified_if_chain(m, idx as NodeId, *op, operands).if_keyword();
                    for (arm_idx, data_id) in operands[1..].iter().enumerate() {
                        let data = result(*data_id);
                        let kw = if arm_idx == 0 { initial } else { "else if" };
                        writeln!(
                            out,
                            "        {} ({} == {}'d{}) {} = {};",
                            kw, sel, sel_width, arm_idx, name, data
                        )
                        .unwrap();
                    }
                    writeln!(out, "        else {name} = {};", case_default()).unwrap();
                } else {
                    writeln!(out, "        {case_qualifier}case ({sel})").unwrap();
                    for (arm_idx, data_id) in operands[1..].iter().enumerate() {
                        let data = result(*data_id);
                        writeln!(
                            out,
                            "            {}'d{}: {} = {};",
                            sel_width, arm_idx, name, data
                        )
                        .unwrap();
                    }
                }
            }
            GateOp::CasezMux => {
                let sel = node_ref(operands[0], m, &names);
                let sel_width = m.nodes[operands[0] as usize].width();
                if m.casez_mux_if_gates.contains(&(idx as NodeId)) {
                    // `STRUCTURED-EMISSION-EXPANSION.19b` (decision `0029`) — the
                    // ninth surface: re-express the parallel `casez` as a
                    // procedural `if`/`else if` **masked** priority chain. Each
                    // wildcard arm becomes `(sel & care_mask) == value_masked`
                    // where `care_mask = ~wildcard_mask & sel_mask` and
                    // `value_masked = pattern_value & care_mask` — exactly the
                    // `casez_pattern_matches` predicate on binary selectors.
                    // The chain is first-match and the trailing `else` carries
                    // the default. A cared-about Z can skip a masked condition.
                    let sel_mask = bitmask(sel_width);
                    let initial = qualified_if_chain(m, idx as NodeId, *op, operands).if_keyword();
                    for (arm_idx, arm) in operands[1..].as_chunks::<3>().0.iter().enumerate() {
                        let (care_mask, value_masked) = masked_if_arm(m, arm, sel_mask)
                            .expect("casez pattern and wildcard mask are constants");
                        let data = node_ref(arm[2], m, &names);
                        let kw = if arm_idx == 0 { initial } else { "else if" };
                        writeln!(
                            out,
                            "        {kw} (({sel} & {sel_width}'h{care_mask:x}) == {sel_width}'h{value_masked:x}) {name} = {data};"
                        )
                        .unwrap();
                    }
                    writeln!(out, "        else {} = {}'h0;", name, width).unwrap();
                } else {
                    writeln!(out, "        {case_qualifier}casez ({sel})").unwrap();
                    for arm in operands[1..].as_chunks::<3>().0 {
                        let pattern = render_casez_pattern(arm[0], arm[1], m);
                        let data = node_ref(arm[2], m, &names);
                        writeln!(out, "            {pattern}: {name} = {data};").unwrap();
                    }
                }
            }
            GateOp::ForFold {
                kind,
                trip_count,
                chunk_width,
            } => {
                let src = node_ref(operands[0], m, &names);
                let init = for_fold_init_literal(kind, *chunk_width);
                let symbol = for_fold_symbol(kind);
                writeln!(out, "        {name} = {init};").unwrap();
                writeln!(out, "        for (int i = 0; i < {trip_count}; i++) begin").unwrap();
                writeln!(
                    out,
                    "            {name} = {name} {symbol} {src}[(i * {chunk_width}) +: {chunk_width}];"
                )
                .unwrap();
                writeln!(out, "        end").unwrap();
            }
            _ => unreachable!("non-procedural gate filtered above"),
        }
        // A `CaseMux` projected to the priority chain (`.17b`) or a `CasezMux`
        // projected to the masked priority chain (`.19b`) emits its own trailing
        // `else` above and has no `case`/`casez`/`endcase` to close.
        if matches!(op, GateOp::CaseMux | GateOp::CasezMux)
            && !m.case_mux_if_gates.contains(&(idx as NodeId))
            && !m.casez_mux_if_gates.contains(&(idx as NodeId))
        {
            writeln!(out, "            default: {name} = {};", case_default()).unwrap();
            writeln!(out, "        endcase").unwrap();
        }
        writeln!(out, "    end").unwrap();
        writeln!(out).unwrap();
    }

    // Child-module instances.
    if !m.instances.is_empty() {
        let modules = modules.expect("hierarchical emission requires design context");
        for group in m.emitted_instance_groups() {
            let instance = &group[0];
            let child = modules
                .get(instance.module.as_str())
                .expect("child module exists in design");
            let mut declaration = instance.name.clone();
            if group.len() > 1 {
                write!(declaration, " [{}:0]", group.len() - 1).unwrap();
            }
            // Width bindings use an inline override list or a defparam
            // statement after the instance declaration.
            write!(out, "    {}", child.name).unwrap();
            let defparam_bindings = m.defparam_bindings(instance);
            if let Some(inline) = inline_parameter_override(m, child, instance) {
                let overrides = match inline {
                    InlineParameterOverride::Positional(value) => value.to_string(),
                    InlineParameterOverride::Named(bindings) => bindings
                        .iter()
                        .map(|(name, value)| format!(".{name}({value})"))
                        .collect::<Vec<_>>()
                        .join(", "),
                };
                write!(out, " #({overrides})").unwrap();
            }
            if instance.role == InstanceRole::NoPortChild {
                writeln!(out, " {declaration} ();").unwrap();
                emit_defparam_bindings(&mut out, &declaration, defparam_bindings);
                writeln!(out).unwrap();
                continue;
            }
            writeln!(out, " {declaration} (").unwrap();
            let mut connections = Vec::new();
            let mut use_wildcard = false;
            for connection in
                instance_connections(m, child, modules, group, &names, &instance_outputs)
            {
                let PortConnection {
                    port,
                    expression,
                    style,
                } = connection;
                let association = match style {
                    InstanceConnectionStyle::Named => {
                        format!(
                            "        .{port}({})",
                            expression.as_deref().unwrap_or_default()
                        )
                    }
                    InstanceConnectionStyle::Implicit => format!("        .{port}"),
                    InstanceConnectionStyle::Wildcard => {
                        use_wildcard = true;
                        continue;
                    }
                    InstanceConnectionStyle::Positional => match expression {
                        Some(expression) => format!("        {expression}"),
                        None => format!("        /* {port} open */"),
                    },
                };
                connections.push(association);
            }
            if use_wildcard {
                connections.push("        .*".to_string());
            }
            writeln!(out, "{}", connections.join(",\n")).unwrap();
            writeln!(out, "    );").unwrap();
            emit_defparam_bindings(&mut out, &declaration, defparam_bindings);
            writeln!(out).unwrap();
        }
    }

    emit_flop_groups(&mut out, m, &names);

    // Inferrable memories write on the declared clock edge.
    if !m.memories.is_empty() {
        let clock = m.clock.expect("memory requires a clock");
        let clk = port_name(m, clock);
        let edge = clock_edge(m, clock);
        for mem in &m.memories {
            writeln!(out, "    always_ff @({edge} {clk}) begin").unwrap();
            for (slot, port) in mem.write_ports.iter().enumerate() {
                let enable = node_ref(port.enable, m, &names);
                let waddr = node_ref(port.address, m, &names);
                let write_condition = if mem.kind == MemKind::TrueDualPort && slot == 0 {
                    let port_b = &mem.write_ports[1];
                    let we_b = node_ref(port_b.enable, m, &names);
                    let addr_b = node_ref(port_b.address, m, &names);
                    format!("{enable} && !({we_b} && {waddr} == {addr_b})")
                } else {
                    enable
                };
                if let Some(mask) = port.byte_enable {
                    for lane in 0..mem.data_width / 8 {
                        let lo = 8 * lane;
                        let hi = lo + 7;
                        let lane_enable = render_node_slice(m, &names, mask, lane, lane);
                        let byte = render_node_slice(m, &names, port.data, hi, lo);
                        writeln!(
                            out,
                            "        if ({write_condition} && {lane_enable}) mem_{}[{waddr}][{hi}:{lo}] <= {byte};",
                            mem.id
                        )
                        .unwrap();
                    }
                } else {
                    let wdata = node_ref(port.data, m, &names);
                    writeln!(
                        out,
                        "        if ({write_condition}) mem_{}[{waddr}] <= {wdata};",
                        mem.id
                    )
                    .unwrap();
                }
            }
            let reads = mem
                .read_addresses
                .iter()
                .enumerate()
                .map(|(read_port, &address)| {
                    let raddr = node_ref(address, m, &names);
                    let result = memrd_name(mem.id, read_port as u32);
                    (result, raddr)
                });
            if mem.kind == MemKind::AsyncRead {
                writeln!(out, "    end").unwrap();
                for (result, raddr) in reads {
                    writeln!(out, "    assign {result} = mem_{}[{raddr}];", mem.id).unwrap();
                }
            } else {
                for (result, raddr) in reads {
                    writeln!(out, "        {result} <= mem_{}[{raddr}];", mem.id).unwrap();
                }
                writeln!(out, "    end").unwrap();
            }
            writeln!(out).unwrap();
        }
    }

    // Phase 6 (PHASE-6-ADVANCED-MOTIFS.3.2a): generated-encoding Moore
    // FSM blocks — the `.3.1`-probed-clean template (encoding-derived
    // `localparam` state constants + an asynchronous-reset state register
    // + an `always_comb` next-state `case` selected by `sel` + an
    // `always_comb` Moore output `case`). Empty `m.fsms` → nothing.
    if !m.fsms.is_empty() {
        let clock = m.clock.expect("fsm requires a clock");
        let clk = port_name(m, clock);
        let edge = clock_edge(m, clock);
        let reset = m.reset.expect("fsm requires a reset");
        let rst = port_name(m, reset);
        let (reset_edge, negate_reset) = reset_edge_and_negation(m, reset);
        for fsm in &m.fsms {
            let sw = fsm.encoding.state_width(fsm.num_states);
            let st = fsm_state_name(fsm.id);
            let nx = fsm_next_name(fsm.id);
            let outw = fsm_out_name(fsm.id);
            let sel = node_ref(fsm.sel, m, &names);
            let sname = |s: u32| fsm_state_constant_name(fsm.id, s);

            if !m.fsm_state_enum {
                for s in 0..fsm.num_states {
                    writeln!(
                        out,
                        "    localparam logic {} {} = {};",
                        width_decl(sw),
                        sname(s),
                        fsm_state_lit(fsm.encoding, fsm.num_states, s)
                    )
                    .unwrap();
                }
            }

            // Next-state decode.
            writeln!(out, "    always_comb begin").unwrap();
            writeln!(out, "        {} = {};", nx, st).unwrap();
            writeln!(out, "        case ({})", st).unwrap();
            for s in 0..fsm.num_states {
                writeln!(out, "            {}: case ({})", sname(s), sel).unwrap();
                for (sv, &ns) in fsm.transitions[s as usize].iter().enumerate() {
                    writeln!(
                        out,
                        "                {}'h{:x}: {} = {};",
                        fsm.sel_width,
                        sv,
                        nx,
                        sname(ns)
                    )
                    .unwrap();
                }
                writeln!(out, "                default: {} = {};", nx, sname(0)).unwrap();
                writeln!(out, "            endcase").unwrap();
            }
            writeln!(out, "            default: {} = {};", nx, sname(0)).unwrap();
            writeln!(out, "        endcase").unwrap();
            writeln!(out, "    end").unwrap();

            // State register (asynchronous reset to state 0).
            writeln!(
                out,
                "    always_ff @({edge} {clk} or {reset_edge} {rst}) begin"
            )
            .unwrap();
            writeln!(
                out,
                "        if ({negate_reset}{rst}) {st} <= {};",
                sname(0)
            )
            .unwrap();
            writeln!(out, "        else {} <= {};", st, nx).unwrap();
            writeln!(out, "    end").unwrap();

            // Output decode. Moore (default): a flat `case (state_q)` over
            // the per-state table. Mealy (CAPABILITY-BREADTH-EXPANSION.2b,
            // decision 0024): a nested `case (state_q)` → `case (sel)` over
            // the per-(state, sel_value) table — structurally the same proven
            // shape as the next-state decode above — so the output depends on
            // the current state AND the current input `sel`.
            writeln!(out, "    always_comb begin").unwrap();
            if let Some(mealy) = fsm.mealy_outputs.as_ref() {
                writeln!(out, "        case ({})", st).unwrap();
                for s in 0..fsm.num_states {
                    writeln!(out, "            {}: case ({})", sname(s), sel).unwrap();
                    for (sv, &val) in mealy[s as usize].iter().enumerate() {
                        writeln!(
                            out,
                            "                {}'h{:x}: {} = {}'h{:x};",
                            fsm.sel_width, sv, outw, fsm.out_width, val
                        )
                        .unwrap();
                    }
                    writeln!(
                        out,
                        "                default: {} = {}'h0;",
                        outw, fsm.out_width
                    )
                    .unwrap();
                    writeln!(out, "            endcase").unwrap();
                }
                writeln!(out, "            default: {} = {}'h0;", outw, fsm.out_width).unwrap();
                writeln!(out, "        endcase").unwrap();
            } else {
                writeln!(out, "        case ({})", st).unwrap();
                for s in 0..fsm.num_states {
                    writeln!(
                        out,
                        "            {}: {} = {}'h{:x};",
                        sname(s),
                        outw,
                        fsm.out_width,
                        fsm.outputs[s as usize]
                    )
                    .unwrap();
                }
                writeln!(out, "            default: {} = {}'h0;", outw, fsm.out_width).unwrap();
                writeln!(out, "        endcase").unwrap();
            }
            writeln!(out, "    end").unwrap();
            writeln!(out).unwrap();
        }
    }

    emit_output_drives(&mut out, m, &names);

    // Phase 5b: drive each grouped output's internal `logic` onto the
    // aggregate port field at the boundary. No-op when default-off.
    if let Some(layout) = m.aggregate_layout.as_ref() {
        if let Some(g) = layout.outputs.as_ref() {
            for (idx, (field, pid)) in g.fields.iter().enumerate() {
                let port = m.outputs.iter().find(|p| p.id == *pid).unwrap();
                writeln!(
                    out,
                    "    assign {}{} = {};",
                    g.port_name,
                    aggregate_field_accessor(&layout.kind, idx, field),
                    port.name
                )
                .unwrap();
            }
        }
    }

    writeln!(out, "endmodule").unwrap();
    if output_assignment_macros {
        out.push_str(concat!(
            "`undef ANVIL_DUT_ASSIGN\n",
            "`undef ANVIL_DUT_ASSIGN_EXPAND\n",
            "`undef ANVIL_DUT_ASSIGN_BASE\n",
        ));
        if let Some(selector) = macro_selector {
            writeln!(out, "`undef {selector}").unwrap();
        }
    }
    if m.module_compilation_directives {
        out.push_str("`endcelldefine\n`resetall\n`default_nettype wire\n");
    }
    out
}

fn emit_gate_primitive(
    out: &mut String,
    keyword: &str,
    name: &str,
    width: u32,
    operands: &[NodeId],
    m: &Module,
    names: &[Option<String>],
) {
    if width == 1 {
        let inputs = operands
            .iter()
            .map(|&id| node_ref(id, m, names))
            .collect::<Vec<_>>()
            .join(", ");
        writeln!(out, "    {keyword} {name}__p ({name}, {inputs});").unwrap();
        return;
    }

    // Some tools accept scalar primitives but do not support primitive arrays.
    let lane = format!("{name}__pi");
    let inputs = operands
        .iter()
        .map(|&id| {
            let actual = node_ref(id, m, names);
            if matches!(m.nodes[id as usize], Node::Constant { .. }) {
                format!("1'({actual} >> {lane})")
            } else {
                format!("{actual}[{lane}]")
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    emit_generate_region(out, m.bare_generate, |out, indent| {
        let declaration = if m.inline_genvar {
            "genvar "
        } else {
            writeln!(out, "{indent}    genvar {lane};").unwrap();
            ""
        };
        writeln!(
            out,
            "{indent}    for ({declaration}{lane} = 0; {lane} < {width}; {lane} = {lane} + 1) begin : {name}__pb"
        )
        .unwrap();
        writeln!(
            out,
            "{indent}        {keyword} {name}__p ({name}[{lane}], {inputs});"
        )
        .unwrap();
        writeln!(out, "{indent}    end").unwrap();
    });
}

fn emit_generate_region(out: &mut String, bare: bool, emit_body: impl FnOnce(&mut String, &str)) {
    if bare {
        emit_body(out, "");
        return;
    }
    out.push_str("    generate\n");
    emit_body(out, "    ");
    out.push_str("    endgenerate\n");
}

#[derive(Default)]
pub(crate) struct GenerateSyntaxCounts {
    pub(crate) output_ifs: usize,
    pub(crate) output_cases: usize,
    pub(crate) unbased_output_select_literals: BTreeMap<String, usize>,
    pub(crate) packed_output_unions: usize,
    pub(crate) bits_width_queries: usize,
    pub(crate) clog2_width_queries: usize,
    pub(crate) power_width_packages: usize,
    pub(crate) package_power_width_references: usize,
    pub(crate) output_assignment_macros: usize,
    pub(crate) output_assignment_includes: usize,
    pub(crate) module_directive_blocks: usize,
    pub(crate) keep_attributes: usize,
    pub(crate) width_parameter_declarations_by_type: BTreeMap<String, usize>,
    pub(crate) if_chain_qualifiers_by_kind: BTreeMap<String, usize>,
    pub(crate) inline_genvars: usize,
    pub(crate) bare_constructs: usize,
}

fn kept_gate_signal(m: &Module) -> Option<NodeId> {
    if !m.keep_gate_signal {
        return None;
    }
    m.nodes.iter().enumerate().find_map(|(idx, node)| {
        let id = idx as NodeId;
        (matches!(node, Node::Gate { .. })
            && !emits_enum_case_result(m, node)
            && !m
                .cone_function_gates
                .values()
                .any(|interior| interior.contains(&id)))
        .then_some(id)
    })
}

fn uses_output_assignment_macros(m: &Module) -> bool {
    m.output_assignment_macros || m.output_assignment_include
}

/// Count emitted output, elaboration, preprocessor, attribute and generate forms.
pub(crate) fn generate_syntax_counts<'a>(
    modules: impl IntoIterator<Item = &'a Module>,
) -> GenerateSyntaxCounts {
    let mut counts = GenerateSyntaxCounts::default();
    for m in modules {
        if m.param_env.is_some() {
            *counts
                .width_parameter_declarations_by_type
                .entry(m.width_parameter_type.label().to_string())
                .or_default() += 1;
        }
        if m.if_chain_qualifier != IfChainQualifier::None {
            for &id in m.case_mux_if_gates.union(&m.casez_mux_if_gates) {
                let Some(Node::Gate {
                    op,
                    operands,
                    width,
                    ..
                }) = m.nodes.get(id as usize)
                else {
                    continue;
                };
                if resolve_static_structured_gate(*op, operands, *width, m).is_some() {
                    continue;
                }
                let keyword = qualified_if_chain(m, id, *op, operands).if_keyword();
                if let Some(qualifier) = keyword.strip_suffix(" if") {
                    *counts
                        .if_chain_qualifiers_by_kind
                        .entry(qualifier.to_string())
                        .or_default() += 1;
                }
            }
        }
        counts.module_directive_blocks += usize::from(m.module_compilation_directives);
        counts.keep_attributes += usize::from(kept_gate_signal(m).is_some());
        let output_form = selected_output_generate_form(m);
        counts.output_ifs += usize::from(output_form == OutputGenerateForm::If);
        counts.output_cases += usize::from(output_form == OutputGenerateForm::Case);
        if m.unbased_output_select && output_form != OutputGenerateForm::Direct {
            let (_, literal) = output_selector(m);
            *counts
                .unbased_output_select_literals
                .entry(literal.to_string())
                .or_default() += 1;
        }
        if m.packed_union_output_drives {
            counts.packed_output_unions += m.drives.len();
        }
        if m.output_bits_width {
            counts.bits_width_queries += m.drives.len();
        }
        let power_tables = power_table_exponents(m);
        counts.clog2_width_queries += power_tables.len();
        if emits_power_width_package(m, &power_tables) {
            counts.power_width_packages += 1;
            counts.package_power_width_references += power_tables.len();
        }
        if uses_output_assignment_macros(m) {
            let arms = if output_form == OutputGenerateForm::Direct {
                1
            } else {
                2
            };
            counts.output_assignment_macros += arms * m.drives.len();
        }
        counts.output_assignment_includes +=
            usize::from(m.output_assignment_include && !m.drives.is_empty());
        if !m.inline_genvar && !m.bare_generate {
            continue;
        }

        let loops = m
            .generate_loop_gates
            .iter()
            .map(|&id| id as usize)
            .filter(|&idx| idx < m.nodes.len() && generate_loop_gate(m, idx).is_some())
            .count();
        let nested = m
            .nested_generate_loop_gates
            .iter()
            .map(|&id| id as usize)
            .filter(|&idx| idx < m.nodes.len() && nested_generate_loop_gate(m, idx).is_some())
            .count();
        let primitive_loops = m
            .emitted_gate_primitives()
            .filter(|&(_, _, width)| width > 1)
            .count();
        let loop_headers = loops + 2 * nested + primitive_loops;
        if m.inline_genvar {
            counts.inline_genvars += loop_headers;
        }
        if m.bare_generate {
            counts.bare_constructs +=
                loop_headers + usize::from(output_form != OutputGenerateForm::Direct);
        }
    }
    counts
}

fn selected_output_generate_form(m: &Module) -> OutputGenerateForm {
    if m.drives.is_empty() {
        OutputGenerateForm::Direct
    } else {
        m.output_generate_form
    }
}

fn output_selector(m: &Module) -> (bool, &'static str) {
    let selected = m.drives.len().is_multiple_of(2);
    let literal = match (m.unbased_output_select, selected) {
        (false, false) => "1'b0",
        (false, true) => "1'b1",
        (true, false) => "'0",
        (true, true) => "'1",
    };
    (selected, literal)
}

fn emit_output_drives(out: &mut String, m: &Module, names: &[Option<String>]) {
    let form = selected_output_generate_form(m);
    let drive_prefix = if m.drives.is_empty() {
        None
    } else if m.packed_union_output_drives {
        Some(internal_signal_prefix(m, "__anvil_output_union_"))
    } else if m.output_bits_width {
        Some(internal_signal_prefix(m, "__anvil_output_width_"))
    } else {
        None
    };
    let drive_prefix = drive_prefix.as_deref();
    if form == OutputGenerateForm::Direct {
        emit_output_assignments(out, m, names, "    ", true, drive_prefix);
        return;
    }
    // Both selector values occur across ordinary modules. The selected arm
    // uses the original IR bindings, regardless of which region is chosen.
    let (selected, literal) = output_selector(m);
    writeln!(out, "    localparam logic ANVIL_OUTPUT_SELECT = {literal};").unwrap();
    emit_generate_region(out, m.bare_generate, |out, indent| match form {
        OutputGenerateForm::If => {
            writeln!(
                out,
                "{indent}    if (ANVIL_OUTPUT_SELECT) begin : g_outputs_true"
            )
            .unwrap();
            let arm_indent = format!("{indent}        ");
            emit_output_assignments(out, m, names, &arm_indent, selected, drive_prefix);
            writeln!(out, "{indent}    end else begin : g_outputs_false").unwrap();
            emit_output_assignments(out, m, names, &arm_indent, !selected, drive_prefix);
            writeln!(out, "{indent}    end").unwrap();
        }
        OutputGenerateForm::Case => {
            writeln!(out, "{indent}    case (ANVIL_OUTPUT_SELECT)").unwrap();
            writeln!(out, "{indent}        1'b1: begin : g_outputs_true").unwrap();
            let arm_indent = format!("{indent}            ");
            emit_output_assignments(out, m, names, &arm_indent, selected, drive_prefix);
            writeln!(out, "{indent}        end").unwrap();
            writeln!(out, "{indent}        default: begin : g_outputs_false").unwrap();
            emit_output_assignments(out, m, names, &arm_indent, !selected, drive_prefix);
            writeln!(out, "{indent}        end").unwrap();
            writeln!(out, "{indent}    endcase").unwrap();
        }
        OutputGenerateForm::Direct => unreachable!(),
    });
}

fn emit_output_assignments(
    out: &mut String,
    m: &Module,
    names: &[Option<String>],
    indent: &str,
    use_original_drives: bool,
    drive_prefix: Option<&str>,
) {
    let assign = if uses_output_assignment_macros(m) {
        "`ANVIL_DUT_ASSIGN"
    } else {
        "assign"
    };
    for (port_id, node_id) in &m.drives {
        let out_port = m.output_port(*port_id).expect("output port exists");
        let rhs = if use_original_drives {
            let source = node_ref(*node_id, m, names);
            if let Some(prefix) = drive_prefix {
                let drive = format!("{prefix}{port_id}");
                emit_output_forwarder(out, m, out_port, indent, drive, &source)
            } else {
                source
            }
        } else {
            "'0".into()
        };
        writeln!(out, "{indent}{assign} {} = {rhs};", out_port.name).unwrap();
    }
}

fn emit_output_forwarder(
    out: &mut String,
    m: &Module,
    port: &Port,
    indent: &str,
    drive: String,
    source: &str,
) -> String {
    let range = if m.output_bits_width {
        writeln!(
            out,
            "{indent}localparam int {drive}_width = $bits({});",
            port.name
        )
        .unwrap();
        format!("[{drive}_width-1:0]")
    } else {
        param_width_decl(m, port)
    };

    if m.packed_union_output_drives {
        writeln!(
            out,
            "{indent}union packed {{ logic {range} bits; logic signed {range} view; }} {drive};"
        )
        .unwrap();
        writeln!(out, "{indent}assign {drive}.bits = {source};").unwrap();
        format!("{drive}.view")
    } else {
        writeln!(out, "{indent}wire {range} {drive} = {source};").unwrap();
        drive
    }
}

fn clock_edge(m: &Module, clock: crate::ir::PortId) -> &'static str {
    if m.clock_uses_falling_edge(clock) {
        "negedge"
    } else {
        "posedge"
    }
}

fn reset_edge_and_negation(m: &Module, reset: crate::ir::PortId) -> (&'static str, &'static str) {
    if m.reset_is_active_high(reset) {
        ("posedge", "")
    } else {
        ("negedge", "!")
    }
}

fn emit_flop_groups(out: &mut String, m: &Module, names: &[Option<String>]) {
    if !m.has_local_flops() {
        return;
    }

    for (domain_idx, (clock, reset)) in m.flop_clock_domain_ports().enumerate() {
        let Some(clock) = clock else {
            continue;
        };
        let clk = port_name(m, clock);
        let edge = clock_edge(m, clock);
        let rst = reset.map(|port| {
            let (edge, negate) = reset_edge_and_negation(m, port);
            (port_name(m, port), edge, negate)
        });
        let mut async_flops = Vec::<&Flop>::new();
        let mut sync_flops = Vec::new();
        let mut resetless_flops = Vec::new();
        for flop in &m.flops {
            if m.flop_domain(flop.id) as usize != domain_idx {
                continue;
            }
            match flop.reset_kind {
                ResetKind::Async => async_flops.push(flop),
                ResetKind::Sync => sync_flops.push(flop),
                ResetKind::None => resetless_flops.push(flop),
            }
        }
        for (kind, flops) in [
            (ResetKind::Async, async_flops),
            (ResetKind::Sync, sync_flops),
            (ResetKind::None, resetless_flops),
        ] {
            if flops.is_empty() {
                continue;
            }
            let reset_signal = match kind {
                ResetKind::None => None,
                ResetKind::Async | ResetKind::Sync => {
                    let Some(reset_signal) = &rst else {
                        continue;
                    };
                    Some(reset_signal)
                }
            };
            write!(out, "    always_ff @({edge} {clk}").unwrap();
            if let (ResetKind::Async, Some((rst, reset_edge, _))) = (kind, reset_signal) {
                write!(out, " or {reset_edge} {rst}").unwrap();
            }
            writeln!(out, ") begin").unwrap();

            let indent = if let Some((rst, _, negate)) = reset_signal {
                writeln!(out, "        if ({negate}{rst}) begin").unwrap();
                for flop in &flops {
                    writeln!(
                        out,
                        "            {} <= {}'h{:x};",
                        flop_name(flop.id),
                        flop.width,
                        flop.reset_val
                    )
                    .unwrap();
                }
                writeln!(out, "        end else begin").unwrap();
                "            "
            } else {
                "        "
            };
            for flop in flops {
                let d_id = flop.d.expect("flop D must be set before emission");
                let d_ref = node_ref(d_id, m, names);
                write!(out, "{indent}").unwrap();
                if let Some(enable) = flop.enable {
                    write!(out, "if ({}) ", node_ref(enable, m, names)).unwrap();
                }
                writeln!(out, "{} <= {d_ref};", flop_name(flop.id)).unwrap();
            }
            if reset_signal.is_some() {
                writeln!(out, "        end").unwrap();
            }
            writeln!(out, "    end").unwrap();
            writeln!(out).unwrap();
        }
    }
}

/// Deterministic identifier for a `GateOp` — the per-kind prefix used
/// in emitted wire names (`<kind>_<counter>`). Kinds are lowercase
/// snake_case. Suffixed with a trailing `_` in callers.
fn gate_kind_name(op: GateOp) -> &'static str {
    use GateOp::*;
    match op {
        And => "and",
        Or => "or",
        Xor => "xor",
        Not => "not",
        Add => "add",
        Sub => "sub",
        Mul => "mul",
        Eq => "eq",
        Neq => "neq",
        Lt => "lt",
        Gt => "gt",
        Le => "le",
        Ge => "ge",
        Mux => "mux",
        CaseMux => "case_mux",
        CasezMux => "casez_mux",
        ForFold { kind, .. } => match kind {
            ForFoldKind::Xor => "for_fold_xor",
            ForFoldKind::Or => "for_fold_or",
            ForFoldKind::And => "for_fold_and",
            ForFoldKind::Add => "for_fold_add",
        },
        Slice { .. } => "slice",
        Concat => "concat",
        RedAnd => "red_and",
        RedOr => "red_or",
        RedXor => "red_xor",
        Shl => "shl",
        Shr => "shr",
        Signed(op) => op.name(),
        Guarded(op) => op.name(),
        Power(exponent) => exponent.name(),
        Logic(op) => op.name(),
        BitQuery(op) => op.name(),
    }
}

fn flop_name(id: u32) -> String {
    format!("flop_{}", id)
}

/// Signal name for a memory read port. The first port keeps the legacy name.
fn memrd_name(id: crate::ir::MemId, read_port: crate::ir::MemReadPortId) -> String {
    if read_port == 0 {
        format!("memrd_{id}")
    } else {
        format!("memrd_{id}_{read_port}")
    }
}

/// Phase 6 (`PHASE-6-ADVANCED-MOTIFS.3`): the registered Moore-output
/// signal of `Fsm` `id` (the `Node::FsmOut` leaf). Stable per FSM.
fn fsm_out_name(id: crate::ir::FsmId) -> String {
    format!("fsm_{}", id)
}

/// Phase 6: the encoded-state register of `Fsm` `id`.
fn fsm_state_name(id: crate::ir::FsmId) -> String {
    format!("fsm_state_{}", id)
}

fn fsm_state_constant_name(id: crate::ir::FsmId, index: u32) -> String {
    format!("FSM{id}_S{index}")
}

/// Phase 6: the next-state combinational signal of `Fsm` `id`.
fn fsm_next_name(id: crate::ir::FsmId) -> String {
    format!("fsm_next_{}", id)
}

/// Phase 6: SV literal for state index `s` under `enc`/`num_states`,
/// width-sized to the state register.
fn fsm_state_lit(enc: crate::ir::FsmEncoding, num_states: u32, s: u32) -> String {
    let w = enc.state_width(num_states);
    format!("{}'h{:x}", w, enc.state_const(s))
}

fn instance_output_name(instance: InstanceId, port: crate::ir::PortId) -> String {
    format!("instout_{}_{}", instance, port)
}

fn emit_defparam_bindings(out: &mut String, instance: &str, bindings: &[(String, u32)]) {
    for (name, value) in bindings {
        writeln!(out, "    defparam {instance}.{name} = {value};").unwrap();
    }
}

struct PortConnection<'a> {
    port: &'a str,
    expression: Option<String>,
    style: InstanceConnectionStyle,
}

fn instance_connections<'a>(
    parent: &Module,
    child: &'a Module,
    modules: &'a BTreeMap<&'a str, &'a Module>,
    group: &[Instance],
    names: &[Option<String>],
    instance_outputs: &BTreeMap<(InstanceId, PortId), NodeId>,
) -> Vec<PortConnection<'a>> {
    let input_bindings: Vec<BTreeMap<_, _>> = group
        .iter()
        .map(|member| member.inputs.iter().copied().collect())
        .collect();
    let connection = |port: &'a str, expression: Option<String>| {
        let style = match parent.instance_connection_style {
            // Nonmatching expressions and open outputs use explicit names.
            InstanceConnectionStyle::Implicit | InstanceConnectionStyle::Wildcard
                if expression.as_deref() != Some(port) =>
            {
                InstanceConnectionStyle::Named
            }
            style => style,
        };
        PortConnection {
            port,
            expression,
            style,
        }
    };
    let mut connections = Vec::new();
    for input in child.emitted_input_ports_in(Some(modules)) {
        let actuals = input_bindings
            .iter()
            .map(|bindings| Some(*bindings.get(&input.id).expect("validated child input")));
        connections.push(connection(
            &input.name,
            instance_actual(actuals, parent, names),
        ));
    }
    for output in &child.outputs {
        let actuals = group
            .iter()
            .map(|member| instance_outputs.get(&(member.id, output.id)).copied());
        connections.push(connection(
            &output.name,
            instance_actual(actuals, parent, names),
        ));
    }
    connections
}

#[derive(Default)]
pub(crate) struct ConnectionSyntaxCounts {
    pub(crate) implicit_named: usize,
    pub(crate) wildcard: usize,
    pub(crate) positional: usize,
    pub(crate) open_positional: usize,
}

pub(crate) fn connection_syntax_counts<'a>(
    modules: impl IntoIterator<Item = &'a Module>,
    lookup: Option<&BTreeMap<&str, &Module>>,
) -> ConnectionSyntaxCounts {
    let mut counts = ConnectionSyntaxCounts::default();
    let Some(lookup) = lookup else { return counts };
    for m in modules {
        if m.instances.is_empty() || m.instance_connection_style == InstanceConnectionStyle::Named {
            continue;
        }
        let (names, _) = build_names(m);
        let instance_outputs = build_instance_output_index(m);
        for group in m.emitted_instance_groups() {
            let instance = &group[0];
            if instance.role == InstanceRole::NoPortChild {
                continue;
            }
            let child = lookup
                .get(instance.module.as_str())
                .expect("child module exists in design");
            let mut use_wildcard = false;
            for connection in
                instance_connections(m, child, lookup, group, &names, &instance_outputs)
            {
                match connection.style {
                    InstanceConnectionStyle::Named => {}
                    InstanceConnectionStyle::Implicit => counts.implicit_named += 1,
                    InstanceConnectionStyle::Wildcard => use_wildcard = true,
                    InstanceConnectionStyle::Positional => {
                        counts.positional += 1;
                        counts.open_positional += usize::from(connection.expression.is_none());
                    }
                }
            }
            counts.wildcard += usize::from(use_wildcard);
        }
    }
    counts
}

fn instance_actual(
    mut actuals: impl Iterator<Item = Option<NodeId>> + Clone,
    m: &Module,
    names: &[Option<String>],
) -> Option<String> {
    let first = actuals.next().expect("nonempty instance group")?;
    if actuals.clone().all(|node| node == Some(first)) {
        // A single port-width expression broadcasts to every array element.
        return Some(node_ref(first, m, names));
    }
    // The leftmost actual drives the highest index of the descending array.
    let members = std::iter::once(first)
        .chain(actuals.map(|node| node.expect("array group has matching open ports")))
        .map(|node| node_ref(node, m, names))
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!("{{{members}}}"))
}

fn build_instance_output_index(m: &Module) -> BTreeMap<(InstanceId, crate::ir::PortId), NodeId> {
    let mut out = BTreeMap::new();
    for (idx, node) in m.nodes.iter().enumerate() {
        if let Node::InstanceOutput { instance, port, .. } = node {
            out.insert((*instance, *port), idx as NodeId);
        }
    }
    out
}

/// Walk the module once, assigning per-kind counters to every gate.
/// Non-gate nodes (`PrimaryInput`, `Constant`, `FlopQ`) get `None`
/// because their reference form is derived from elsewhere (port name,
/// literal, flop id).
fn build_names(m: &Module) -> (Vec<Option<String>>, BTreeMap<&'static str, u32>) {
    // BTreeMap for deterministic iteration order when we log the
    // per-kind counts below. HashMap would work for correctness but
    // would surface non-determinism in trace output.
    let mut counters: BTreeMap<&'static str, u32> = BTreeMap::new();
    let mut names: Vec<Option<String>> = Vec::with_capacity(m.nodes.len());
    for node in &m.nodes {
        let name = match node {
            Node::Gate { op, .. } => {
                let kind = gate_kind_name(*op);
                let counter = counters.entry(kind).or_insert(0);
                let n = *counter;
                *counter += 1;
                Some(format!("{}_{}", kind, n))
            }
            Node::InstanceOutput { instance, port, .. } => {
                Some(instance_output_name(*instance, *port))
            }
            _ => None,
        };
        names.push(name);
    }
    (names, counters)
}

fn width_decl(w: u32) -> String {
    if w == 1 {
        String::new()
    } else {
        format!("[{}:0]", w - 1)
    }
}

/// Phase 5b: emit the typedef for one aggregate group. Field widths are
/// looked up from `ports` (the module's `inputs` or `outputs`); field
/// order is the group's emitted port order (the bit layout is internal
/// to the projection).
///
/// `StructPacked` renders `typedef struct packed { … } <type>;` over
/// the per-field widths. `ArrayPacked` (AGGREGATE-ARRAY-PACKING) renders
/// `typedef logic [N-1:0]<elem-width> <type>;` — a packed array over a
/// uniform-width group (guaranteed by the annotate pass), bit-equivalent
/// to the field concatenation; element access is positional.
fn render_aggregate_typedef(
    out: &mut String,
    g: &AggregateGroup,
    ports: &[Port],
    kind: &AggregateKind,
) {
    let width_of = |pid: PortId| -> u32 {
        ports
            .iter()
            .find(|p| p.id == pid)
            .map(|p| p.width)
            .unwrap_or(1)
    };
    match kind {
        AggregateKind::StructPacked => {
            writeln!(out, "typedef struct packed {{").unwrap();
            for (field, pid) in &g.fields {
                writeln!(out, "    logic {} {};", width_decl(width_of(*pid)), field).unwrap();
            }
            writeln!(out, "}} {};", g.type_name).unwrap();
        }
        AggregateKind::ArrayPacked => {
            let n = g.fields.len();
            let w = packed_array_element_width(g, ports);
            // `[N-1:0]` outer dim; `width_decl(w)` is `[W-1:0]` (w>1) or
            // empty (w==1, a 1-bit element).
            writeln!(
                out,
                "typedef logic [{}:0]{} {};",
                n - 1,
                width_decl(w),
                g.type_name
            )
            .unwrap();
        }
    }
    writeln!(out).unwrap();
}

fn aggregate_port_groups<'a>(
    m: &'a Module,
    layout: &'a AggregateLayout,
) -> impl Iterator<Item = (&'a AggregateGroup, &'a [Port], &'static str)> {
    [
        (layout.inputs.as_ref(), m.inputs.as_slice(), "input "),
        (layout.outputs.as_ref(), m.outputs.as_slice(), "output"),
    ]
    .into_iter()
    .filter_map(|(group, ports, direction)| group.map(|group| (group, ports, direction)))
}

fn packed_array_element_width(group: &AggregateGroup, ports: &[Port]) -> u32 {
    let width_of = |id| {
        ports
            .iter()
            .find(|port| port.id == id)
            .map_or(1, |port| port.width)
    };
    let width = group.fields.first().map_or(1, |(_, id)| width_of(*id));
    debug_assert!(
        group.fields.iter().all(|(_, id)| width_of(*id) == width),
        "ArrayPacked requires a uniform-width group"
    );
    width
}

fn direct_packed_array_bounds(
    m: &Module,
    kind: &AggregateKind,
    group: &AggregateGroup,
    ports: &[Port],
) -> Option<(usize, u32)> {
    if !m.direct_packed_array_ports || *kind != AggregateKind::ArrayPacked {
        return None;
    }
    let width = packed_array_element_width(group, ports);
    (width > 1).then(|| (group.fields.len() - 1, width - 1))
}

/// Boundary accessor for the `idx`-th field (named `field`) of an
/// aggregate port of the given `kind`: `.field` for a packed struct,
/// `[idx]` for a packed array.
fn aggregate_field_accessor(kind: &AggregateKind, idx: usize, field: &str) -> String {
    match kind {
        AggregateKind::StructPacked => format!(".{field}"),
        AggregateKind::ArrayPacked => format!("[{idx}]"),
    }
}

/// Port ids folded into one packed aggregate declaration.
fn aggregate_member_ids(group: Option<&AggregateGroup>) -> BTreeSet<PortId> {
    group
        .map(|group| group.fields.iter().map(|(_, id)| *id).collect())
        .unwrap_or_default()
}

fn ordinary_output_ports(m: &Module) -> impl Iterator<Item = &Port> {
    let aggregate = m.aggregate_layout.as_ref().and_then(|l| l.outputs.as_ref());
    let folded = aggregate_member_ids(aggregate);
    m.outputs
        .iter()
        .filter(move |port| !folded.contains(&port.id))
}

fn native_output_keyword(m: &Module, port: &Port) -> Option<&'static str> {
    let (keyword, width) = m.integer_output_type.native_shape()?;
    (port.width == width && !m.parameterized_output_ports.contains(&port.id)).then_some(keyword)
}

/// Width declaration for an interface `port`, honoring Phase 5
/// parameterization: if the module carries a `ParamEnv` and this
/// port id is in the parameterized set, the width renders
/// symbolically as `[<param>-1:0]`; otherwise it falls back to the
/// concrete `width_decl`. Modules with `param_env == None` (every
/// default-off / pre-Phase-5 module) always take the concrete path,
/// so emission is byte-identical to before.
fn param_width_decl(m: &Module, port: &Port) -> String {
    if let Some(env) = &m.param_env {
        let parameterized = match port.dir {
            Direction::In => m.parameterized_input_ports.contains(&port.id),
            Direction::Out => m.parameterized_output_ports.contains(&port.id),
        };
        if parameterized {
            return format!("[{}-1:0]", env.name);
        }
    }
    width_decl(port.width)
}

/// Width declaration for an internal width-bearing site (gate wire,
/// instance-output wire, flop register) honoring Phase 5
/// parameterization. A parameterized module is **width-homogeneous**
/// by the `crate::ir::param` soundness gate, so every such width
/// equals the parameter's design value and renders symbolically as
/// `[<param>-1:0]`, making the whole emitted body width-generic. Any
/// width that is not the design value (and every site in a
/// non-parameterized / `param_env == None` module) falls back to the
/// concrete `width_decl`, so default-off emission is byte-identical.
fn param_width_decl_w(m: &Module, w: u32) -> String {
    if let Some(env) = &m.param_env {
        if w == env.design_value {
            return format!("[{}-1:0]", env.name);
        }
    }
    width_decl(w)
}

fn port_name(m: &Module, id: crate::ir::PortId) -> String {
    m.inputs
        .iter()
        .chain(m.outputs.iter())
        .find(|p| p.id == id)
        .map(|p| p.name.clone())
        .unwrap_or_else(|| format!("port_{}", id))
}

fn node_ref(id: NodeId, m: &Module, names: &[Option<String>]) -> String {
    match &m.nodes[id as usize] {
        Node::PrimaryInput { port, .. } => m
            .inputs
            .iter()
            .find(|p| p.id == *port)
            .unwrap()
            .name
            .clone(),
        Node::Constant { width, value } => const_literal(*width, *value),
        Node::FlopQ { flop, .. } => flop_name(*flop),
        Node::MemRead { mem, read_port, .. } => memrd_name(*mem, *read_port),
        Node::FsmOut { fsm, .. } => fsm_out_name(*fsm),
        Node::InstanceOutput { .. } => names[id as usize]
            .clone()
            .expect("instance-output name assigned by build_names"),
        Node::Gate { .. } => names[id as usize]
            .clone()
            .expect("gate name assigned by build_names"),
    }
}

fn render_node_slice(m: &Module, names: &[Option<String>], id: NodeId, hi: u32, lo: u32) -> String {
    let node = &m.nodes[id as usize];
    if let Node::Constant { value, .. } = node {
        let sliced = value.checked_shr(lo).unwrap_or(0);
        return const_literal(hi - lo + 1, sliced);
    }
    let src = node_ref(id, m, names);
    if node.width() == 1 && hi == 0 && lo == 0 {
        src
    } else if hi == lo {
        format!("{src}[{hi}]")
    } else {
        format!("{src}[{hi}:{lo}]")
    }
}

/// `SV-VERSION-TARGETING.3b.2` — when `sv_version` permits IEEE 1800-2023 and
/// the gate at `idx` was marked by the `crate::ir::soft_union` pass as a proper
/// low-bits slice, return `(source NodeId, source bit-width)` so the caller
/// renders the gate via an internal heterogeneous-width `union soft` overlay
/// (`u.w = src; gate = u.n`) instead of a plain `src[hi:0]` bit-select.
/// `None` ⇒ render the plain slice — the down-gated path below 2023, or an
/// unmarked / non-qualifying gate. The qualifying contract is re-checked
/// defensively so a stale marker can never produce an invalid overlay.
fn soft_union_slice_overlay(
    m: &Module,
    idx: usize,
    sv_version: SvVersion,
) -> Option<(NodeId, u32)> {
    if !sv_version.permits(SvVersion::Sv2023) {
        return None;
    }
    if !m.soft_union_slice_gates.contains(&(idx as NodeId)) {
        return None;
    }
    let Node::Gate {
        op: GateOp::Slice { hi, lo },
        operands,
        width,
        ..
    } = &m.nodes[idx]
    else {
        return None;
    };
    if *lo != 0 {
        return None;
    }
    let src = *operands.first()?;
    let src_node = m.nodes.get(src as usize)?;
    if matches!(src_node, Node::Constant { .. }) {
        return None;
    }
    let src_width = src_node.width();
    // Real narrowing into a strictly-narrower member (the 2023 *soft*
    // requirement: members `w` and `n` have different widths).
    if *width >= 1 && *hi + 1 == *width && *width < src_width {
        Some((src, src_width))
    } else {
        None
    }
}

fn signed_operand_ref(id: NodeId, m: &Module, reference: impl FnOnce() -> String) -> String {
    match m.nodes[id as usize] {
        Node::Constant { width, value } => format!("{width}'sh{:x}", value & bitmask(width)),
        _ => format!("$signed({})", reference()),
    }
}

fn cast_width(m: &Module, width: u32) -> String {
    m.param_env
        .as_ref()
        .filter(|env| env.design_value == width)
        .map_or_else(|| width.to_string(), |env| env.name.clone())
}

fn internal_signal_prefix(m: &Module, stem: &str) -> String {
    let mut prefix = stem.to_owned();
    while m
        .inputs
        .iter()
        .chain(&m.outputs)
        .any(|p| p.name.starts_with(&prefix))
        || m.instances
            .iter()
            .any(|instance| instance.name.starts_with(&prefix))
        || m.param_env
            .as_ref()
            .is_some_and(|env| env.name.starts_with(&prefix))
        || m.aggregate_layout.as_ref().is_some_and(|layout| {
            [layout.inputs.as_ref(), layout.outputs.as_ref()]
                .into_iter()
                .flatten()
                .any(|group| group.port_name.starts_with(&prefix))
        })
    {
        prefix.push('_');
    }
    prefix
}

fn power_table_exponents(m: &Module) -> BTreeMap<u32, BTreeSet<PowerExponent>> {
    let mut powers_by_width = BTreeMap::<u32, BTreeSet<PowerExponent>>::new();
    for node in &m.nodes {
        if let Node::Gate {
            op: GateOp::Power(exponent),
            width,
            ..
        } = node
        {
            powers_by_width.entry(*width).or_default().insert(*exponent);
        }
    }
    powers_by_width
}

fn emits_power_width_package(m: &Module, tables: &BTreeMap<u32, BTreeSet<PowerExponent>>) -> bool {
    m.package_power_widths && m.param_env.is_none() && !tables.is_empty()
}

fn emit_power_width_package(
    out: &mut String,
    m: &Module,
    modules: Option<&BTreeMap<&str, &Module>>,
    tables: &BTreeMap<u32, BTreeSet<PowerExponent>>,
) -> String {
    let mut name = format!("{}__anvil_power_widths", m.name);
    while modules.is_some_and(|definitions| definitions.contains_key(name.as_str())) {
        name.push('_');
    }
    writeln!(out, "package {name};").unwrap();
    for width in tables.keys() {
        writeln!(out, "    localparam int WIDTH_{width} = {width};").unwrap();
    }
    out.push_str("endpackage\n\n");
    name
}

fn emit_power_tables(
    out: &mut String,
    m: &Module,
    powers_by_width: BTreeMap<u32, BTreeSet<PowerExponent>>,
    width_package: Option<&str>,
) {
    if powers_by_width.is_empty() {
        return;
    }

    let prefix = internal_signal_prefix(m, "__anvil_power_");
    for (width, exponents) in powers_by_width {
        let word_width = cast_width(m, width);
        let group = format!("{prefix}{width}");
        let entries = format!("{group}_entries");
        let table_width = format!("{group}_table_width");
        let index_width = format!("{group}_index_width");
        let values = format!("{group}_values");
        let package_width = width_package.map(|package| format!("{package}::WIDTH_{width}"));
        let entry_shift = package_width.as_deref().unwrap_or(&word_width);
        writeln!(out, "    localparam int {entries} = 1 << {entry_shift};").unwrap();
        writeln!(
            out,
            "    localparam int {table_width} = {word_width} * {entries};"
        )
        .unwrap();
        writeln!(
            out,
            "    localparam int {index_width} = $clog2({table_width});"
        )
        .unwrap();
        writeln!(out, "    function automatic logic [{table_width}-1:0] {values}(input logic [1:0] exponent);").unwrap();
        writeln!(out, "        for (int i = 0; i < {entries}; i++)").unwrap();
        writeln!(out, "            {values}[i * {word_width} +: {word_width}] = $unsigned({word_width}'(i)) ** exponent;").unwrap();
        writeln!(out, "    endfunction").unwrap();
        for exponent in exponents {
            let exponent = exponent.value();
            writeln!(out, "    localparam logic [{table_width}-1:0] {group}_table_{exponent} = {values}(2'd{exponent});").unwrap();
        }
        writeln!(out).unwrap();
    }
}

fn render_power_expr(m: &Module, width: u32, exponent: PowerExponent, base: &str) -> String {
    let group = format!("{}{width}", internal_signal_prefix(m, "__anvil_power_"));
    let table = format!("{group}_table_{}", exponent.value());
    let index_width = format!("{group}_index_width");
    let word_width = cast_width(m, width);
    // Both factors need enough bits to address every entry in the packed table.
    format!("{table}[{index_width}'({base}) * {index_width}'({word_width}) +: {word_width}]")
}

fn render_guarded_op(
    op: GuardedOp,
    width: u32,
    m: &Module,
    operand: impl Fn(usize) -> String,
) -> String {
    let operator = match op {
        GuardedOp::Divide => "/",
        GuardedOp::Remainder => "%",
    };
    let width = cast_width(m, width);
    let dividend = operand(0);
    let candidate = operand(1);
    format!("{dividend} {operator} ({candidate} | {width}'({candidate} == '0))")
}

fn render_logic_op(op: LogicOp, operand: impl Fn(usize) -> String) -> String {
    match op {
        // Reduction OR is SV's vector truth test. Make it explicit so each
        // logical operand is one bit, including after width specialization.
        LogicOp::LogicalAnd => format!("(|({})) && (|({}))", operand(0), operand(1)),
        LogicOp::LogicalOr => format!("(|({})) || (|({}))", operand(0), operand(1)),
        LogicOp::ReduceNand => format!("~&({})", operand(0)),
        LogicOp::ReduceNor => format!("~|({})", operand(0)),
        LogicOp::ReduceXnor => format!("^~({})", operand(0)),
        LogicOp::Xnor => format!("{} ~^ {}", operand(0), operand(1)),
        LogicOp::CaseEq => format!("{} === {}", operand(0), operand(1)),
        LogicOp::CaseNeq => format!("{} !== {}", operand(0), operand(1)),
    }
}

fn render_bit_query(op: BitQueryOp, width: u32, m: &Module, operand: String) -> String {
    let application = format!("${}({operand})", op.name());
    if op == BitQueryOp::CountOnes {
        format!("{}'({application})", cast_width(m, width))
    } else {
        application
    }
}

fn render_signed_op(
    op: SignedOp,
    width: u32,
    m: &Module,
    operand: impl Fn(usize) -> String,
    signed_operand: impl Fn(usize) -> String,
) -> String {
    match op {
        SignedOp::Resize => {
            let cast_width = cast_width(m, width);
            format!("$unsigned({cast_width}'({}))", signed_operand(0))
        }
        SignedOp::LessThan => format!("{} < {}", signed_operand(0), signed_operand(1)),
        SignedOp::ShiftRight => format!("$unsigned({} >>> {})", signed_operand(0), operand(1)),
        SignedOp::ShiftLeft => format!("$unsigned({} <<< {})", signed_operand(0), operand(1)),
        SignedOp::Add => format!("$unsigned({} + {})", signed_operand(0), signed_operand(1)),
        SignedOp::Subtract => format!("$unsigned({} - {})", signed_operand(0), signed_operand(1)),
        SignedOp::Multiply => format!("$unsigned({} * {})", signed_operand(0), signed_operand(1)),
        SignedOp::Negate => format!("$unsigned(-{})", signed_operand(0)),
    }
}

fn render_gate(
    op: GateOp,
    operands: &[NodeId],
    width: u32,
    m: &Module,
    names: &[Option<String>],
) -> String {
    use GateOp::*;
    let a = |i: usize| node_ref(operands[i], m, names);
    let joined = |sep: &str| -> String {
        operands
            .iter()
            .map(|id| node_ref(*id, m, names))
            .collect::<Vec<_>>()
            .join(sep)
    };
    match op {
        // N-arity associative ops: join operand refs with the infix symbol.
        // For N = 2 this recovers the classic binary form.
        And => joined(" & "),
        Or => joined(" | "),
        Xor => joined(" ^ "),
        Add => joined(" + "),
        Mul => joined(" * "),
        // Sub is strictly 2-arity (not associative).
        Sub => format!("{} - {}", a(0), a(1)),
        Not => format!("~{}", a(0)),
        Eq => format!("{} == {}", a(0), a(1)),
        Neq => format!("{} != {}", a(0), a(1)),
        Lt => format!("{} < {}", a(0), a(1)),
        Gt => format!("{} > {}", a(0), a(1)),
        Le => format!("{} <= {}", a(0), a(1)),
        Ge => format!("{} >= {}", a(0), a(1)),
        Mux => format!("({}) ? ({}) : ({})", a(0), a(1), a(2)),
        CaseMux | CasezMux | ForFold { .. } => {
            unreachable!("procedural structured blocks are emitted via always_comb")
        }
        Slice { hi, lo } => render_node_slice(m, names, operands[0], hi, lo),
        Concat => {
            // If every operand points at the same NodeId, emit the
            // canonical SystemVerilog replication form `{N{expr}}`
            // instead of a flat list `{expr, expr, ..., expr}`. This
            // is the idiom for broadcasting a 1-bit select across a
            // W-bit mask (`{W{sel_i}} & data_i` in one-hot muxes).
            // Synthesis-equivalent; purely a readability fix.
            if operands.len() >= 2 && operands.iter().all(|id| *id == operands[0]) {
                return format!("{{{}{{{}}}}}", operands.len(), a(0));
            }
            let parts: Vec<_> = operands.iter().map(|id| node_ref(*id, m, names)).collect();
            format!("{{{}}}", parts.join(", "))
        }
        RedAnd => format!("&({})", a(0)),
        RedOr => format!("|({})", a(0)),
        RedXor => format!("^({})", a(0)),
        Logic(op) => render_logic_op(op, a),
        BitQuery(op) => render_bit_query(op, width, m, a(0)),
        Shl => format!("{} << {}", a(0), a(1)),
        Shr => format!("{} >> {}", a(0), a(1)),
        Guarded(op) => render_guarded_op(op, width, m, a),
        Power(exponent) => render_power_expr(m, width, exponent, &a(0)),
        Signed(op) => render_signed_op(op, width, m, a, |i| {
            signed_operand_ref(operands[i], m, || a(i))
        }),
    }
}

/// `STRUCTURED-EMISSION-EXPANSION.2b.1` — if the gate at `idx` is marked
/// for combinational `function automatic` emission and still qualifies (a
/// non-structured gate with at least one operand), return
/// `(op, operands, width)` so the caller renders a `function automatic`
/// projection (`<wire>__f`) + a call instead of the inline `assign`.
/// `None` ⇒ render the gate inline — an unmarked / non-qualifying gate, or
/// the default-off path where `function_emit_gates` is empty. The
/// qualifying contract is re-checked defensively so a stale marker can
/// never produce an invalid function (mirrors `soft_union_slice_overlay`).
fn function_emit_gate(m: &Module, idx: usize) -> Option<(GateOp, &[NodeId], u32)> {
    if !m.function_emit_gates.contains(&(idx as NodeId)) {
        return None;
    }
    let Node::Gate {
        op,
        operands,
        width,
        ..
    } = &m.nodes[idx]
    else {
        return None;
    };
    // Structured (procedural) blocks and `Slice` bit-selects are excluded
    // from function-emit candidacy (see `crate::ir::function_emit`): the
    // former are emitted via `always_comb`, the latter uses only a
    // sub-range of its operand (a full-width param would trip
    // `UNUSEDSIGNAL`). Re-checked here defensively.
    if matches!(
        op,
        GateOp::CaseMux | GateOp::CasezMux | GateOp::ForFold { .. } | GateOp::Slice { .. }
    ) {
        return None;
    }
    if operands.is_empty() {
        return None;
    }
    Some((*op, operands.as_slice(), *width))
}

/// The body expression of a combinational `function automatic` projection
/// of gate `op` over positional parameters `a0..a{n-1}`. The
/// behaviour-preserving counterpart of [`render_gate`]: each operand
/// reference is the positional parameter name `a{i}` rather than the
/// operand's module-level [`node_ref`], so the function returns exactly
/// the gate's value. `operand_widths[i]` is operand `i`'s bit-width
/// (needed only for the `Slice` 1-bit special case, mirroring
/// `render_gate`). Structured gates and `Slice` never reach here — both
/// are excluded from function-emit candidacy in the first cut; the
/// (correct) `Slice` arm is retained for a future slice-aware projection
/// that would pass only the used sub-range.
fn render_gate_function_body(op: GateOp, operand_widths: &[u32], width: u32, m: &Module) -> String {
    use GateOp::*;
    let p = |i: usize| format!("a{i}");
    let joined = |sep: &str| -> String {
        (0..operand_widths.len())
            .map(p)
            .collect::<Vec<_>>()
            .join(sep)
    };
    match op {
        And => joined(" & "),
        Or => joined(" | "),
        Xor => joined(" ^ "),
        Add => joined(" + "),
        Mul => joined(" * "),
        Sub => format!("{} - {}", p(0), p(1)),
        Not => format!("~{}", p(0)),
        Eq => format!("{} == {}", p(0), p(1)),
        Neq => format!("{} != {}", p(0), p(1)),
        Lt => format!("{} < {}", p(0), p(1)),
        Gt => format!("{} > {}", p(0), p(1)),
        Le => format!("{} <= {}", p(0), p(1)),
        Ge => format!("{} >= {}", p(0), p(1)),
        Mux => format!("({}) ? ({}) : ({})", p(0), p(1), p(2)),
        Slice { hi, lo } => {
            let src_width = operand_widths[0];
            if src_width == 1 && hi == 0 && lo == 0 {
                p(0)
            } else if hi == lo {
                format!("{}[{hi}]", p(0))
            } else {
                format!("{}[{hi}:{lo}]", p(0))
            }
        }
        Concat => {
            let parts: Vec<String> = (0..operand_widths.len()).map(p).collect();
            format!("{{{}}}", parts.join(", "))
        }
        RedAnd => format!("&({})", p(0)),
        RedOr => format!("|({})", p(0)),
        RedXor => format!("^({})", p(0)),
        Logic(op) => render_logic_op(op, p),
        BitQuery(op) => render_bit_query(op, width, m, p(0)),
        Shl => format!("{} << {}", p(0), p(1)),
        Shr => format!("{} >> {}", p(0), p(1)),
        Guarded(op) => render_guarded_op(op, width, m, p),
        Power(exponent) => render_power_expr(m, width, exponent, &p(0)),
        Signed(op) => render_signed_op(op, width, m, p, |i| format!("$signed({})", p(i))),
        CaseMux | CasezMux | ForFold { .. } => {
            unreachable!("structured gates are excluded from function-emit candidacy")
        }
    }
}

/// `STRUCTURED-EMISSION-EXPANSION.2b.1` — render the `function automatic`
/// declaration for a function-emitted gate `name` (`<name>__f`): the
/// return type is the gate width, the positional params `a0..a{n-1}`
/// carry the operand widths, and the body is the behaviour-preserving
/// re-expression of the operation over those params
/// ([`render_gate_function_body`]).
fn render_gate_function_decl(
    m: &Module,
    name: &str,
    op: GateOp,
    operands: &[NodeId],
    width: u32,
) -> String {
    let fname = format!("{name}__f");
    let operand_widths: Vec<u32> = operands
        .iter()
        .map(|id| m.nodes[*id as usize].width())
        .collect();
    let params: Vec<String> = operand_widths
        .iter()
        .enumerate()
        .map(|(i, w)| format!("input logic {} a{}", param_width_decl_w(m, *w), i))
        .collect();
    let mut s = String::new();
    writeln!(
        s,
        "    function automatic logic {} {}({});",
        param_width_decl_w(m, width),
        fname,
        params.join(", ")
    )
    .unwrap();
    writeln!(
        s,
        "        {} = {};",
        fname,
        render_gate_function_body(op, &operand_widths, width, m)
    )
    .unwrap();
    writeln!(s, "    endfunction").unwrap();
    s
}

/// `STRUCTURED-EMISSION-EXPANSION.2b.1` — the call-site expression
/// `<name>__f(<operand refs>)` that replaces a function-emitted gate's
/// inline `assign` RHS. The arguments are the gate's operands rendered
/// with the normal module-level [`node_ref`] (constants fold to literals,
/// inputs to port names, gates to wire names), in positional order — so
/// duplicate operands pass the same reference into distinct positional
/// parameters.
fn render_gate_function_call(
    name: &str,
    operands: &[NodeId],
    m: &Module,
    names: &[Option<String>],
) -> String {
    let args: Vec<String> = operands.iter().map(|id| node_ref(*id, m, names)).collect();
    format!("{name}__f({})", args.join(", "))
}

/// `STRUCTURED-EMISSION-EXPANSION.10b` — the boundary-leaf **parameters** of a
/// cone (`root` + topo-ordered `interior` gates), sorted ascending `NodeId`
/// (deduped): every operand of the root or an interior gate that is itself
/// neither an interior gate (those become function-locals) nor a `Constant`
/// (those fold inline as literals). Used to render both the function
/// declaration's parameter list and the call's argument list in the same order.
fn cone_function_params(m: &Module, root: NodeId, interior: &[NodeId]) -> Vec<NodeId> {
    let interior_set: BTreeSet<NodeId> = interior.iter().copied().collect();
    let mut params: BTreeSet<NodeId> = BTreeSet::new();
    for &gate in std::iter::once(&root).chain(interior.iter()) {
        if let Node::Gate { operands, .. } = &m.nodes[gate as usize] {
            for &op in operands {
                if interior_set.contains(&op) {
                    continue;
                }
                if matches!(m.nodes[op as usize], Node::Constant { .. }) {
                    continue;
                }
                params.insert(op);
            }
        }
    }
    params.into_iter().collect()
}

/// `STRUCTURED-EMISSION-EXPANSION.10b` — the in-function reference for operand
/// `o` of a cone gate: an interior gate → its module wire name (reused as the
/// function-local); a `Constant` → its literal (folded inline); otherwise a
/// boundary leaf → its positional parameter `a{i}` (`i` = its index in
/// `params`).
fn cone_operand_ref(
    o: NodeId,
    m: &Module,
    interior_set: &BTreeSet<NodeId>,
    params: &[NodeId],
    names: &[Option<String>],
) -> String {
    if interior_set.contains(&o) {
        return names[o as usize]
            .clone()
            .expect("interior gate name assigned");
    }
    if let Node::Constant { width, value } = m.nodes[o as usize] {
        return const_literal(width, value);
    }
    let i = params
        .iter()
        .position(|&p| p == o)
        .expect("boundary operand is a parameter");
    format!("a{i}")
}

/// `STRUCTURED-EMISSION-EXPANSION.10b` — the body expression of a cone gate over
/// its in-function operand refs ([`cone_operand_ref`]). Mirrors [`render_gate`]'s
/// operator formatting; `Slice` / procedural-structured gates never occur in a
/// cone (excluded from candidacy) and are `unreachable!`.
fn render_cone_gate_expr(
    op: GateOp,
    operands: &[NodeId],
    width: u32,
    m: &Module,
    interior_set: &BTreeSet<NodeId>,
    params: &[NodeId],
    names: &[Option<String>],
) -> String {
    use GateOp::*;
    let r = |i: usize| cone_operand_ref(operands[i], m, interior_set, params, names);
    let joined = |sep: &str| -> String {
        operands
            .iter()
            .map(|&id| cone_operand_ref(id, m, interior_set, params, names))
            .collect::<Vec<_>>()
            .join(sep)
    };
    match op {
        And => joined(" & "),
        Or => joined(" | "),
        Xor => joined(" ^ "),
        Add => joined(" + "),
        Mul => joined(" * "),
        Sub => format!("{} - {}", r(0), r(1)),
        Not => format!("~{}", r(0)),
        Eq => format!("{} == {}", r(0), r(1)),
        Neq => format!("{} != {}", r(0), r(1)),
        Lt => format!("{} < {}", r(0), r(1)),
        Gt => format!("{} > {}", r(0), r(1)),
        Le => format!("{} <= {}", r(0), r(1)),
        Ge => format!("{} >= {}", r(0), r(1)),
        Mux => format!("({}) ? ({}) : ({})", r(0), r(1), r(2)),
        Concat => {
            if operands.len() >= 2 && operands.iter().all(|id| *id == operands[0]) {
                return format!("{{{}{{{}}}}}", operands.len(), r(0));
            }
            let parts: Vec<String> = operands
                .iter()
                .map(|&id| cone_operand_ref(id, m, interior_set, params, names))
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
        RedAnd => format!("&({})", r(0)),
        RedOr => format!("|({})", r(0)),
        RedXor => format!("^({})", r(0)),
        Logic(op) => render_logic_op(op, r),
        BitQuery(op) => render_bit_query(op, width, m, r(0)),
        Shl => format!("{} << {}", r(0), r(1)),
        Shr => format!("{} >> {}", r(0), r(1)),
        Guarded(op) => render_guarded_op(op, width, m, r),
        Power(exponent) => render_power_expr(m, width, exponent, &r(0)),
        Signed(op) => render_signed_op(op, width, m, r, |i| {
            signed_operand_ref(operands[i], m, || r(i))
        }),
        CaseMux | CasezMux | ForFold { .. } | Slice { .. } => {
            unreachable!("Slice / structured gates are excluded from cone-function candidacy")
        }
    }
}

/// `STRUCTURED-EMISSION-EXPANSION.10b` — render the multi-gate-cone `function
/// automatic` declaration for cone `root` over its topo-ordered `interior`: the
/// return type is the root width, the positional params `a0..` carry the
/// boundary-leaf widths, the body declares one `logic` local per interior gate
/// (reusing its module wire name) and assigns them in dependency order, then
/// returns the root expression.
fn render_cone_function_decl(
    m: &Module,
    root: NodeId,
    interior: &[NodeId],
    names: &[Option<String>],
) -> String {
    let interior_set: BTreeSet<NodeId> = interior.iter().copied().collect();
    let params = cone_function_params(m, root, interior);
    let root_name = names[root as usize]
        .as_ref()
        .expect("cone root name assigned");
    let fname = format!("{root_name}__cf");
    let root_width = m.nodes[root as usize].width();
    let param_decls: Vec<String> = params
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            format!(
                "input logic {} a{}",
                param_width_decl_w(m, m.nodes[p as usize].width()),
                i
            )
        })
        .collect();
    let mut s = String::new();
    writeln!(
        s,
        "    function automatic logic {} {}({});",
        param_width_decl_w(m, root_width),
        fname,
        param_decls.join(", ")
    )
    .unwrap();
    // Function-local declarations, one per absorbed interior gate.
    for &g in interior {
        let gname = names[g as usize]
            .as_ref()
            .expect("interior gate name assigned");
        writeln!(
            s,
            "        logic {} {};",
            param_width_decl_w(m, m.nodes[g as usize].width()),
            gname
        )
        .unwrap();
    }
    // Topo-ordered interior assignments (children before parents).
    for &g in interior {
        let gname = names[g as usize]
            .as_ref()
            .expect("interior gate name assigned");
        if let Node::Gate {
            op,
            operands,
            width,
            ..
        } = &m.nodes[g as usize]
        {
            let expr =
                render_cone_gate_expr(*op, operands, *width, m, &interior_set, &params, names);
            writeln!(s, "        {gname} = {expr};").unwrap();
        }
    }
    // Return the root.
    if let Node::Gate { op, operands, .. } = &m.nodes[root as usize] {
        let expr =
            render_cone_gate_expr(*op, operands, root_width, m, &interior_set, &params, names);
        writeln!(s, "        {fname} = {expr};").unwrap();
    }
    writeln!(s, "    endfunction").unwrap();
    s
}

/// `STRUCTURED-EMISSION-EXPANSION.10b` — the call-site expression
/// `<root>__cf(<boundary-leaf refs>)` that replaces a cone root's inline
/// `assign` RHS. The arguments are the cone's boundary leaves rendered with the
/// normal module-level [`node_ref`], in the same ascending-`NodeId` order as the
/// declaration's parameters.
fn render_cone_function_call(
    m: &Module,
    root: NodeId,
    interior: &[NodeId],
    names: &[Option<String>],
) -> String {
    let root_name = names[root as usize]
        .as_ref()
        .expect("cone root name assigned");
    let params = cone_function_params(m, root, interior);
    let args: Vec<String> = params.iter().map(|&p| node_ref(p, m, names)).collect();
    format!("{root_name}__cf({})", args.join(", "))
}

/// `STRUCTURED-EMISSION-EXPANSION.6b.1` — if the gate at `idx` is marked for
/// the combinational `task automatic` projection and still qualifies (a
/// non-structured, non-`Slice` gate with at least one operand), return
/// `(op, operands, width)` so the caller renders a `task automatic`
/// projection (`<wire>__t`) + an `always_comb` call into a `<wire>__tv` var +
/// a passthrough `assign` instead of the inline `assign`. `None` ⇒ render the
/// gate inline — an unmarked / non-qualifying gate, or the default-off path
/// where `task_emit_gates` is empty. The qualifying contract is re-checked
/// defensively so a stale marker can never produce an invalid task (mirrors
/// `function_emit_gate`).
fn task_emit_gate(m: &Module, idx: usize) -> Option<(GateOp, &[NodeId], u32)> {
    if !m.task_emit_gates.contains(&(idx as NodeId)) {
        return None;
    }
    let Node::Gate {
        op,
        operands,
        width,
        ..
    } = &m.nodes[idx]
    else {
        return None;
    };
    // Structured (procedural) blocks and `Slice` bit-selects are excluded
    // from task-emit candidacy (see `crate::ir::task_emit`), the same as
    // function-emit. Re-checked here defensively.
    if matches!(
        op,
        GateOp::CaseMux | GateOp::CasezMux | GateOp::ForFold { .. } | GateOp::Slice { .. }
    ) {
        return None;
    }
    if operands.is_empty() {
        return None;
    }
    Some((*op, operands.as_slice(), *width))
}

/// `STRUCTURED-EMISSION-EXPANSION.6b.1` — render the `task automatic`
/// declaration for a task-emitted gate `name` (`<name>__t`): an `output`
/// argument `o` carrying the gate width, then positional `input` params
/// `a0..a{n-1}` carrying the operand widths, and a single procedural
/// statement assigning the behaviour-preserving re-expression of the
/// operation over those params to `o`. The body is the same positional
/// expression the `function automatic` projection uses
/// ([`render_gate_function_body`]) — the only difference is the procedural
/// `output` arg vs the function return value.
fn render_gate_task_decl(
    m: &Module,
    name: &str,
    op: GateOp,
    operands: &[NodeId],
    width: u32,
) -> String {
    let tname = format!("{name}__t");
    let operand_widths: Vec<u32> = operands
        .iter()
        .map(|id| m.nodes[*id as usize].width())
        .collect();
    let mut params: Vec<String> = Vec::with_capacity(operand_widths.len() + 1);
    params.push(format!("output logic {} o", param_width_decl_w(m, width)));
    for (i, w) in operand_widths.iter().enumerate() {
        params.push(format!("input logic {} a{}", param_width_decl_w(m, *w), i));
    }
    let mut s = String::new();
    writeln!(s, "    task automatic {}({});", tname, params.join(", ")).unwrap();
    writeln!(
        s,
        "        o = {};",
        render_gate_function_body(op, &operand_widths, width, m)
    )
    .unwrap();
    writeln!(s, "    endtask").unwrap();
    s
}

/// `STRUCTURED-EMISSION-EXPANSION.6b.1` — render the task-output var
/// declaration + the `always_comb` call that drives it for a task-emitted
/// gate `name`: `logic [W-1:0] <name>__tv;` then
/// `always_comb <name>__t(<name>__tv, <operand refs>);`. The arguments are
/// the gate's operands rendered with the normal module-level [`node_ref`]
/// (constants fold to literals, inputs to port names, gates to wire names),
/// in positional order after the output var — so duplicate operands pass the
/// same reference into distinct positional parameters. The gate's net is
/// then driven `assign <name> = <name>__tv;` at the call site.
fn render_gate_task_call(
    m: &Module,
    name: &str,
    operands: &[NodeId],
    width: u32,
    names: &[Option<String>],
) -> String {
    let tname = format!("{name}__t");
    let tv = format!("{name}__tv");
    let args: Vec<String> = operands.iter().map(|id| node_ref(*id, m, names)).collect();
    let mut s = String::new();
    writeln!(s, "    logic {} {};", param_width_decl_w(m, width), tv).unwrap();
    writeln!(s, "    always_comb {}({}, {});", tname, tv, args.join(", ")).unwrap();
    s
}

/// `STRUCTURED-EMISSION-EXPANSION.12b` — the deduplicated **input parameters** of
/// a multi-output task group: the union of the members' direct operands, ascending
/// `NodeId`, excluding `Constant`s (which fold inline as literals). A shared
/// non-constant operand appears once ⇒ one input formal feeding multiple outputs
/// (the co-supported sink). `cone_function_params` adapted: a union over the group
/// members instead of a cone root + interior, with no interior concept.
fn multi_output_task_params(m: &Module, members: &[NodeId]) -> Vec<NodeId> {
    let mut params: BTreeSet<NodeId> = BTreeSet::new();
    for &g in members {
        if let Node::Gate { operands, .. } = &m.nodes[g as usize] {
            for &op in operands {
                if matches!(m.nodes[op as usize], Node::Constant { .. }) {
                    continue;
                }
                params.insert(op);
            }
        }
    }
    params.into_iter().collect()
}

/// `STRUCTURED-EMISSION-EXPANSION.12b` — render the multi-output `task automatic`
/// declaration for a group (`<leader>__mt`): one `output logic` arg `o{j}` per
/// member (member order = ascending `NodeId`) carrying the member width, then the
/// deduplicated `input logic` params `a{i}` carrying the param widths, and one
/// procedural statement per member assigning the behaviour-preserving re-expression
/// of its operation over the shared params to `o{j}`. The body reuses
/// [`render_cone_gate_expr`] with an **empty `interior_set`**, so each member
/// operand resolves to a folded `Constant` literal or its boundary parameter
/// `a{i}` — exactly the shared-formal semantics.
fn render_multi_output_task_decl(
    m: &Module,
    leader: NodeId,
    members: &[NodeId],
    params: &[NodeId],
    names: &[Option<String>],
) -> String {
    let leader_name = names[leader as usize]
        .as_ref()
        .expect("leader name assigned");
    let tname = format!("{leader_name}__mt");
    let empty: BTreeSet<NodeId> = BTreeSet::new();
    let mut formals: Vec<String> = Vec::with_capacity(members.len() + params.len());
    for (j, &g) in members.iter().enumerate() {
        let w = m.nodes[g as usize].width();
        formals.push(format!("output logic {} o{}", param_width_decl_w(m, w), j));
    }
    for (i, &p) in params.iter().enumerate() {
        let w = m.nodes[p as usize].width();
        formals.push(format!("input logic {} a{}", param_width_decl_w(m, w), i));
    }
    let mut s = String::new();
    writeln!(s, "    task automatic {}({});", tname, formals.join(", ")).unwrap();
    for (j, &g) in members.iter().enumerate() {
        if let Node::Gate {
            op,
            operands,
            width,
            ..
        } = &m.nodes[g as usize]
        {
            writeln!(
                s,
                "        o{} = {};",
                j,
                render_cone_gate_expr(*op, operands, *width, m, &empty, params, names)
            )
            .unwrap();
        }
    }
    writeln!(s, "    endtask").unwrap();
    s
}

/// `STRUCTURED-EMISSION-EXPANSION.12b` — render the per-member task-output var
/// declarations + the single `always_comb` call that drives them for a multi-output
/// task group: `logic [Wj-1:0] <member>__mtv;` per member, then
/// `always_comb <leader>__mt(<m0>__mtv, ..., <param refs>);`. The member vars come
/// first (matching the `output` formals, ascending-member order), then the
/// deduplicated param refs rendered with the normal module-level [`node_ref`]
/// (constants fold to literals, inputs to port names, gates to wire names). Each
/// member's net is then driven `assign <member> = <member>__mtv;` at the per-gate
/// assign loop.
fn render_multi_output_task_call(
    m: &Module,
    leader: NodeId,
    members: &[NodeId],
    params: &[NodeId],
    names: &[Option<String>],
) -> String {
    let leader_name = names[leader as usize]
        .as_ref()
        .expect("leader name assigned");
    let tname = format!("{leader_name}__mt");
    let mut s = String::new();
    for &g in members {
        let w = m.nodes[g as usize].width();
        let gname = names[g as usize].as_ref().expect("member name assigned");
        writeln!(s, "    logic {} {gname}__mtv;", param_width_decl_w(m, w)).unwrap();
    }
    let mut args: Vec<String> = members
        .iter()
        .map(|&g| format!("{}__mtv", names[g as usize].as_ref().unwrap()))
        .collect();
    for &p in params {
        args.push(node_ref(p, m, names));
    }
    writeln!(s, "    always_comb {}({});", tname, args.join(", ")).unwrap();
    s
}

/// `STRUCTURED-EMISSION-EXPANSION.4b` — if the gate at `idx` is marked for
/// the `generate for` loop projection and still qualifies (a `{N{x}}`
/// replication `Concat`: `>= 2` operands all the same `NodeId`, a lane of
/// width `LW >= 1`, and result width `== N*LW`), return `(lane_operand, N)` so
/// the caller renders a `genvar` + `generate for` block instead of the inline
/// `assign <wire> = {N{x}};` (the renderer recomputes `LW` from the lane). `None` ⇒ render the gate inline — an unmarked /
/// non-qualifying gate, or the default-off path where `generate_loop_gates`
/// is empty. The qualifying contract is re-checked defensively so a stale
/// marker can never produce an invalid loop (mirrors `function_emit_gate`).
fn generate_loop_gate(m: &Module, idx: usize) -> Option<(NodeId, usize)> {
    if !m.generate_loop_gates.contains(&(idx as NodeId)) {
        return None;
    }
    let Node::Gate {
        op: GateOp::Concat,
        operands,
        width,
        ..
    } = &m.nodes[idx]
    else {
        return None;
    };
    if operands.len() < 2 {
        return None;
    }
    let first = *operands.first()?;
    if !operands.iter().all(|o| *o == first) {
        return None;
    }
    // Lane of width LW ⇒ result width == N*LW; the renderer tiles the result in
    // LW-wide groups (`[gi]` for LW==1, `[gi*LW +: LW]` for LW>1), byte-faithful
    // to `{N{x}}` since every group is the same lane (decision `0015`).
    let lw = m.nodes[first as usize].width() as usize;
    if lw == 0 || *width as usize != operands.len() * lw {
        return None;
    }
    Some((first, operands.len()))
}

/// `STRUCTURED-EMISSION-EXPANSION.4b`/`.8b` — render the single-level
/// `generate for` loop for a replication-emitted gate `name` (`{N{x}}`): a
/// `<name>__gi` genvar, a `generate for (gi = 0; gi < N; gi = gi + 1)` over
/// the replication count, and a body that drives one `LW`-wide bit-group per
/// iteration with the replicated lane `<x>` (rendered with the normal
/// module-level [`node_ref`]). For a **1-bit lane** (`LW == 1`) the body is the
/// original `assign <name>[gi] = <x>;`; for a **wider lane** (`LW > 1`,
/// decision `0015`) it is the indexed part-select
/// `assign <name>[gi*LW +: LW] = <x>;`. `LW` is recomputed from the lane node.
/// Every iteration drives the same lane, so the unrolled loop tiles `[0, N*LW)`
/// and is byte-equivalent to the inline `{N{x}}`. `gi = gi + 1` is the
/// maximally-portable increment form (the `.3` probe also verified `gi++`).
fn render_generate_loop_block(
    name: &str,
    lane: NodeId,
    n: usize,
    m: &Module,
    names: &[Option<String>],
) -> String {
    let gi = format!("{name}__gi");
    let label = format!("{name}__gen");
    let x = node_ref(lane, m, names);
    let lw = m.nodes[lane as usize].width();
    let mut s = String::new();
    let declaration = if m.inline_genvar {
        "genvar "
    } else {
        writeln!(s, "    genvar {gi};").unwrap();
        ""
    };
    emit_generate_region(&mut s, m.bare_generate, |out, indent| {
        writeln!(
            out,
            "{indent}    for ({declaration}{gi} = 0; {gi} < {n}; {gi} = {gi} + 1) begin : {label}"
        )
        .unwrap();
        if lw == 1 {
            writeln!(out, "{indent}        assign {name}[{gi}] = {x};").unwrap();
        } else {
            writeln!(
                out,
                "{indent}        assign {name}[{gi}*{lw} +: {lw}] = {x};"
            )
            .unwrap();
        }
        writeln!(out, "{indent}    end").unwrap();
    });
    s
}

/// `STRUCTURED-EMISSION-EXPANSION-2.1b.1` — if the gate at `idx` is marked for
/// the TWO-LEVEL `generate for` projection and still qualifies, return
/// `(lane, A, B)` — the replicated lane and the balanced factorisation
/// `A*B == K` of its replication count — so the caller renders a `for` inside a
/// `for` instead of the inline `assign <wire> = {K{x}};`. `None` ⇒ render the
/// gate inline — an unmarked / non-qualifying gate (including a prime `K`), or
/// the default-off path where `nested_generate_loop_gates` is empty.
///
/// The qualifying contract is re-checked defensively so a stale marker can
/// never produce an invalid loop (mirrors `generate_loop_gate`), and it is
/// re-checked through the **annotation pass's own predicate** rather than a
/// second copy of the shape-plus-factorisation rule
/// (`feedback_full_factorization`), so the emitted bounds are the same `A`/`B`
/// the pass admitted the gate on.
fn nested_generate_loop_gate(m: &Module, idx: usize) -> Option<(NodeId, usize, usize)> {
    if !m.nested_generate_loop_gates.contains(&(idx as NodeId)) {
        return None;
    }
    crate::ir::nested_generate_loop::nested_factors(m, idx as NodeId, &m.nodes[idx])
}

/// `STRUCTURED-EMISSION-EXPANSION-2.1b.1` — render the two-level `generate for`
/// loop for a replication gate `name` (`{K{x}}`, `K == a*b`): two genvars
/// `<name>__ngi` / `<name>__ngj`, an outer `for` over `a`, an inner `for` over
/// `b`, and a body that drives one `LW`-wide group per inner iteration with the
/// lane `<x>` (rendered with the normal module-level [`node_ref`]). `LW` is
/// recomputed from the lane node, so the outer stride is `b*LW` and the inner
/// stride is `LW`; group `ngi*b + ngj` enumerates `[0, K)` exactly once.
///
/// The body follows the single-level surface's own convention exactly (decision
/// `0015`), one rule and not two: a **1-bit lane** drives a bare index
/// `<name>[ngi*b + ngj]`, a **wider lane** the indexed part-select
/// `<name>[ngi*(b*LW) + ngj*LW +: LW]`. Both were measured warning-clean at
/// `.1b.1` on Verilator 5.046 `-Wall` at 1800-2012/2017/2023, Yosys 0.64 in
/// both repo modes and Icarus `-g2012`, and both exhaustively sim-equivalent to
/// the inline replication. Every iteration drives the same lane, so the
/// unrolled pair tiles `[0, K*LW)` and is byte-equivalent to `{K{x}}`.
fn render_nested_generate_loop_block(
    name: &str,
    lane: NodeId,
    a: usize,
    b: usize,
    m: &Module,
    names: &[Option<String>],
) -> String {
    let gi = format!("{name}__ngi");
    let gj = format!("{name}__ngj");
    let outer_label = format!("{name}__ngen");
    let inner_label = format!("{name}__ngen_inner");
    let x = node_ref(lane, m, names);
    let lw = m.nodes[lane as usize].width() as usize;
    let outer_stride = b * lw;
    let mut s = String::new();
    let declaration = if m.inline_genvar {
        "genvar "
    } else {
        writeln!(s, "    genvar {gi};").unwrap();
        writeln!(s, "    genvar {gj};").unwrap();
        ""
    };
    emit_generate_region(&mut s, m.bare_generate, |out, indent| {
        writeln!(
            out,
            "{indent}    for ({declaration}{gi} = 0; {gi} < {a}; {gi} = {gi} + 1) begin : {outer_label}"
        )
        .unwrap();
        writeln!(
            out,
            "{indent}        for ({declaration}{gj} = 0; {gj} < {b}; {gj} = {gj} + 1) begin : {inner_label}"
        )
        .unwrap();
        if lw == 1 {
            writeln!(
                out,
                "{indent}            assign {name}[{gi}*{outer_stride} + {gj}] = {x};"
            )
            .unwrap();
        } else {
            writeln!(
                out,
                "{indent}            assign {name}[{gi}*{outer_stride} + {gj}*{lw} +: {lw}] = {x};"
            )
            .unwrap();
        }
        writeln!(out, "{indent}        end").unwrap();
        writeln!(out, "{indent}    end").unwrap();
    });
    s
}

/// What the emitter resolves a statically foldable structured gate **to**.
///
/// `UNUSED-BITS-OF-SIGNAL.4a2` — this type exists so the fold *condition* has
/// exactly **one** implementation with **two** readers: the renderer below, and
/// `crate::metrics`'s static-fold counter. Before the split the condition lived
/// inside the renderer's `?` operators, so a counter had to restate it — and a
/// restated predicate drifts silently, which is what the counter exists to stop.
/// `scripts/dead_signal_attribution.py` approximates it as *"operand 0 is a
/// constant"*, which is exact for `CaseMux`/`ForFold` and **weaker** than the
/// emitter for `CasezMux`, whose arm patterns and masks must be constants too.
pub(crate) enum StaticStructuredFold {
    /// The surviving arm: the emitter prints that operand's reference.
    Arm(NodeId),
    /// No arm survives, or the op folds to a computed value: a literal.
    Literal { width: u32, value: u128 },
}

/// Resolve a structured gate at emit time, or `None` if it must stay a
/// procedural block.
///
/// **This is the emitter's fold condition** — `render_static_structured_gate`
/// renders from it and computes nothing of its own.
pub(crate) fn resolve_static_structured_gate(
    op: GateOp,
    operands: &[NodeId],
    width: u32,
    m: &Module,
) -> Option<StaticStructuredFold> {
    match op {
        GateOp::CaseMux => {
            let sel = constant_value(m, operands[0])?;
            Some(
                crate::ir::case_mux_arm(sel, &operands[1..])
                    .copied()
                    .map(StaticStructuredFold::Arm)
                    .unwrap_or(StaticStructuredFold::Literal { width, value: 0 }),
            )
        }
        GateOp::CasezMux => {
            let sel_width = m.nodes[operands[0] as usize].width();
            let sel = constant_value(m, operands[0])?;
            for arm in operands[1..].as_chunks::<3>().0 {
                let pattern_value = constant_value(m, arm[0])?;
                let wildcard_mask = constant_value(m, arm[1])?;
                if casez_pattern_matches(sel, pattern_value, wildcard_mask, sel_width) {
                    return Some(StaticStructuredFold::Arm(arm[2]));
                }
            }
            Some(StaticStructuredFold::Literal { width, value: 0 })
        }
        GateOp::ForFold {
            kind,
            trip_count,
            chunk_width,
        } => {
            let src = constant_value(m, operands[0])?;
            let value = eval_static_for_fold(kind, trip_count, chunk_width, src);
            Some(StaticStructuredFold::Literal {
                width: chunk_width,
                value,
            })
        }
        _ => None,
    }
}

fn render_static_structured_gate(
    op: GateOp,
    operands: &[NodeId],
    width: u32,
    m: &Module,
    names: &[Option<String>],
) -> Option<String> {
    Some(
        match resolve_static_structured_gate(op, operands, width, m)? {
            StaticStructuredFold::Arm(arm) => node_ref(arm, m, names),
            StaticStructuredFold::Literal { width, value } => const_literal(width, value),
        },
    )
}

pub(crate) fn emits_enum_case_result(m: &Module, node: &Node) -> bool {
    if !m.enum_case_outputs {
        return false;
    }
    let Node::Gate {
        op: GateOp::CaseMux,
        operands,
        width,
        ..
    } = node
    else {
        return false;
    };
    let [selector, arms @ ..] = operands.as_slice() else {
        return false;
    };
    // Enum members use literals sized to the base type. A symbolic
    // result width can differ at elaboration.
    !m.param_env
        .as_ref()
        .is_some_and(|env| env.design_value == *width)
        && constant_value(m, *selector).is_none()
        && arms.iter().all(|&id| constant_value(m, id).is_some())
}

fn enum_case_member(name: &str, value: u128) -> String {
    format!("{name}__v_{value:x}")
}

/// Both projected chains always end with an else arm. Qualify only when
/// their explicit conditions are pairwise disjoint as well.
fn qualified_if_chain(m: &Module, id: NodeId, op: GateOp, operands: &[NodeId]) -> IfChainQualifier {
    if m.if_chain_qualifier == IfChainQualifier::None {
        return IfChainQualifier::None;
    }
    let selector_mask = bitmask(m.nodes[operands[0] as usize].width());
    let disjoint = match op {
        GateOp::CaseMux if m.case_mux_if_gates.contains(&id) => operands
            .len()
            .checked_sub(2)
            .is_some_and(|last_label| last_label as u128 <= selector_mask),
        GateOp::CasezMux if m.casez_mux_if_gates.contains(&id) => {
            let arms: Option<Vec<_>> = operands[1..]
                .as_chunks::<3>()
                .0
                .iter()
                .map(|arm| masked_if_arm(m, arm, selector_mask))
                .collect();
            arms.is_some_and(|arms| {
                arms.iter().enumerate().all(|(index, &(care, value))| {
                    arms[index + 1..].iter().all(|&(other_care, other_value)| {
                        (value ^ other_value) & care & other_care != 0
                    })
                })
            })
        }
        _ => false,
    };
    if disjoint {
        m.if_chain_qualifier
    } else {
        IfChainQualifier::None
    }
}

fn masked_if_arm(m: &Module, arm: &[NodeId; 3], selector_mask: u128) -> Option<(u128, u128)> {
    let care = !constant_value(m, arm[1])? & selector_mask;
    let value = constant_value(m, arm[0])? & care;
    Some((care, value))
}

fn constant_value(m: &Module, id: NodeId) -> Option<u128> {
    match m.nodes.get(id as usize) {
        Some(Node::Constant { value, width }) => Some(value & bitmask(*width)),
        _ => None,
    }
}

fn casez_pattern_matches(sel: u128, pattern_value: u128, wildcard_mask: u128, width: u32) -> bool {
    let care_mask = bitmask(width) & !wildcard_mask;
    (sel & care_mask) == (pattern_value & care_mask)
}

fn eval_static_for_fold(kind: ForFoldKind, trip_count: u32, chunk_width: u32, src: u128) -> u128 {
    let mask = bitmask(chunk_width);
    let mut acc = match kind {
        ForFoldKind::And => mask,
        ForFoldKind::Xor | ForFoldKind::Or | ForFoldKind::Add => 0,
    };
    for i in 0..trip_count {
        let shift = i.saturating_mul(chunk_width);
        let chunk = if shift >= 128 {
            0
        } else {
            (src >> shift) & mask
        };
        acc = match kind {
            ForFoldKind::Xor => acc ^ chunk,
            ForFoldKind::Or => acc | chunk,
            ForFoldKind::And => acc & chunk,
            ForFoldKind::Add => acc.wrapping_add(chunk) & mask,
        };
    }
    acc & mask
}

fn render_casez_pattern(value_id: NodeId, wild_mask_id: NodeId, m: &Module) -> String {
    let Node::Constant {
        width,
        value: pattern_value,
    } = m.nodes[value_id as usize]
    else {
        unreachable!("casez patterns must be constant nodes");
    };
    let Node::Constant {
        width: mask_width,
        value: wildcard_mask,
    } = m.nodes[wild_mask_id as usize]
    else {
        unreachable!("casez wildcard masks must be constant nodes");
    };
    debug_assert_eq!(width, mask_width);
    let mut bits = String::with_capacity(width as usize);
    for bit in (0..width).rev() {
        let mask_bit = (wildcard_mask >> bit) & 1;
        let value_bit = (pattern_value >> bit) & 1;
        bits.push(if mask_bit != 0 {
            '?'
        } else if value_bit != 0 {
            '1'
        } else {
            '0'
        });
    }
    format!("{width}'b{bits}")
}

fn for_fold_symbol(kind: &ForFoldKind) -> &'static str {
    match kind {
        ForFoldKind::Xor => "^",
        ForFoldKind::Or => "|",
        ForFoldKind::And => "&",
        ForFoldKind::Add => "+",
    }
}

fn for_fold_init_literal(kind: &ForFoldKind, width: u32) -> String {
    let value = match kind {
        ForFoldKind::And => bitmask(width),
        ForFoldKind::Xor | ForFoldKind::Or | ForFoldKind::Add => 0,
    };
    const_literal(width, value)
}

fn bitmask(width: u32) -> u128 {
    if width >= 128 {
        u128::MAX
    } else {
        (1u128 << width) - 1
    }
}

fn const_literal(width: u32, value: u128) -> String {
    format!("{width}'h{:x}", value & bitmask(width))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{
        DepSet, Direction, Flop, FlopKind, FlopMux, GateOp, Instance, Module, Node, Port, ResetKind,
    };

    fn port(id: u32, name: &str, width: u32, dir: Direction) -> Port {
        Port {
            id,
            name: name.into(),
            width,
            dir,
        }
    }

    fn comb_child(name: &str) -> Module {
        let mut child = Module {
            name: name.into(),
            ..Module::default()
        };
        child.inputs.push(port(0, "a", 8, Direction::In));
        child.outputs.push(port(1, "o", 8, Direction::Out));
        child.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        child.drives.push((1, 0));
        child
    }

    #[test]
    fn output_generate_forms_select_the_original_driver_in_both_arms() {
        for (form, region) in [
            (OutputGenerateForm::If, "if (ANVIL_OUTPUT_SELECT)"),
            (OutputGenerateForm::Case, "case (ANVIL_OUTPUT_SELECT)"),
        ] {
            let mut module = comb_child("dut");
            module.output_generate_form = form;
            for selected in [false, true] {
                if selected {
                    module.outputs.push(port(2, "second", 8, Direction::Out));
                    module.drives.push((2, 0));
                }
                let sv = to_sv(&module);
                assert!(sv.contains(region));
                assert!(sv.contains(&format!("ANVIL_OUTPUT_SELECT = 1'b{};", u8::from(selected))));
                let (_, branches) = sv.split_once("g_outputs_true").unwrap();
                let (yes, no) = branches.split_once("g_outputs_false").unwrap();
                let (chosen, other) = if selected { (yes, no) } else { (no, yes) };
                assert!(chosen.contains("assign o = a;"));
                assert!(other.contains("assign o = '0;"));

                let bit = u8::from(selected);
                let literal = format!("'{bit}");
                module.unbased_output_select = true;
                assert_eq!(
                    to_sv(&module),
                    sv.replace(
                        &format!("ANVIL_OUTPUT_SELECT = 1'b{bit};"),
                        &format!("ANVIL_OUTPUT_SELECT = {literal};"),
                    )
                );
                assert_eq!(
                    crate::metrics::compute(&module).unbased_output_select_literals,
                    BTreeMap::from([(literal, 1)])
                );
                module.unbased_output_select = false;
            }
        }
    }

    #[test]
    fn output_assignment_macros_count_each_emitted_arm() {
        let mut module = comb_child("dut");
        module.output_assignment_macros = true;
        module.output_generate_form = OutputGenerateForm::Case;
        let source = to_sv(&module);
        assert!(source.contains("`ANVIL_DUT_ASSIGN o = a;"));
        assert!(source.contains("`ANVIL_DUT_ASSIGN o = '0;"));
        assert!(source.contains("endmodule\n`undef ANVIL_DUT_ASSIGN\n"));
        let count = crate::metrics::compute(&module).num_emitted_output_assignment_macros;
        assert_eq!(count, 2);

        module.output_assignment_macros = false;
        module.output_assignment_include = true;
        let included = to_sv(&module);
        let directive = format!("`include \"{}\"\n", crate::emit::OUTPUT_ASSIGNMENT_HEADER);
        assert_eq!(
            included.replace(&directive, crate::emit::OUTPUT_ASSIGNMENT_HEADER_SOURCE),
            source
        );
        let metrics = crate::metrics::compute(&module);
        assert_eq!(metrics.num_emitted_output_assignment_includes, 1);
        assert_eq!(metrics.num_emitted_output_assignment_macros, 2);

        module.drives.clear();
        module.outputs.clear();
        assert!(!to_sv(&module).contains("ANVIL_DUT_ASSIGN"));
        let metrics = crate::metrics::compute(&module);
        assert_eq!(metrics.num_emitted_output_assignment_includes, 0);
        assert_eq!(metrics.num_emitted_output_assignment_macros, 0);
    }

    #[test]
    fn packed_output_union_has_one_writer_in_the_selected_branch() {
        let mut module = comb_child("dut");
        module.inputs[0].name = "__anvil_output_union_1".into();
        module.packed_union_output_drives = true;
        module.output_generate_form = OutputGenerateForm::Case;
        let sv = to_sv(&module);
        let (inactive, selected) = sv.split_once("g_outputs_false").unwrap();
        assert!(inactive.contains("assign o = '0;"));
        assert!(selected.contains(
            "union packed { logic [7:0] bits; logic signed [7:0] view; } __anvil_output_union__1;"
        ));
        assert!(selected.contains("assign __anvil_output_union__1.bits = __anvil_output_union_1;"));
        assert!(selected.contains("assign o = __anvil_output_union__1.view;"));
        assert_eq!(sv.matches("union packed").count(), 1);
        assert_eq!(
            crate::metrics::compute(&module).num_emitted_packed_output_unions,
            1
        );
    }

    #[test]
    fn bits_query_sizes_the_forwarder_and_both_union_members() {
        let mut module = comb_child("dut");
        module.output_bits_width = true;
        let sv = to_sv(&module);
        assert!(sv.contains("localparam int __anvil_output_width_1_width = $bits(o);"));
        assert!(sv.contains("wire [__anvil_output_width_1_width-1:0] __anvil_output_width_1 = a;"));
        assert!(sv.contains("assign o = __anvil_output_width_1;"));

        module.packed_union_output_drives = true;
        let sv = to_sv(&module);
        assert_eq!(sv.matches("$bits(o)").count(), 1);
        assert_eq!(sv.matches("[__anvil_output_union_1_width-1:0]").count(), 2);
        let metrics = crate::metrics::compute(&module);
        assert_eq!(metrics.num_emitted_bits_width_queries, 1);
        assert_eq!(metrics.num_emitted_clog2_width_queries, 0);
    }

    #[test]
    fn power_width_package_avoids_module_names_and_preserves_symbolic_widths() {
        let mut module = comb_child("dut");
        module.inputs[0].width = 4;
        module.outputs[0].width = 4;
        module.nodes[0] = Node::PrimaryInput { port: 0, width: 4 };
        let (root, _) = module.intern_gate(
            GateOp::Power(PowerExponent::Square),
            vec![0],
            4,
            DepSet::from_port(0),
        );
        module.drives[0].1 = root;
        module.package_power_widths = true;

        let design = Design {
            top: module.name.clone(),
            modules: vec![comb_child("dut__anvil_power_widths"), module.clone()],
        };
        let source = to_sv_in_design(&module, &design);
        assert!(source.contains("package dut__anvil_power_widths_;"));
        assert!(source.contains("localparam int WIDTH_4 = 4;"));
        assert!(
            source.contains("__anvil_power_4_entries = 1 << dut__anvil_power_widths_::WIDTH_4;")
        );
        let metrics = crate::metrics::compute(&module);
        assert_eq!(metrics.num_emitted_power_width_packages, 1);
        assert_eq!(metrics.num_emitted_package_power_width_references, 1);

        let config = crate::config::Config {
            min_width: 2,
            max_width: 8,
            ..Default::default()
        };
        assert!(crate::ir::param::annotate_parameterized(
            &mut module,
            &config
        ));
        let symbolic_source = to_sv(&module);
        assert!(symbolic_source.contains("__anvil_power_4_entries = 1 << W;"));
        assert_eq!(
            crate::metrics::compute(&module).num_emitted_power_width_packages,
            0
        );
        module.package_power_widths = false;
        assert_eq!(to_sv(&module), symbolic_source);
    }

    fn seq_child(name: &str) -> Module {
        let mut child = Module {
            name: name.into(),
            ..Module::default()
        };
        child.inputs.push(port(0, "clk", 1, Direction::In));
        child.inputs.push(port(1, "rst_n", 1, Direction::In));
        child.inputs.push(port(2, "a", 8, Direction::In));
        child.outputs.push(port(3, "o", 8, Direction::Out));
        child.clock = Some(0);
        child.reset = Some(1);
        child.nodes.push(Node::PrimaryInput { port: 2, width: 8 });
        child.nodes.push(Node::FlopQ { flop: 0, width: 8 });
        child.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(0),
            q: 1,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        child.drives.push((3, 1));
        child
    }

    #[test]
    fn emits_module_header_and_endmodule() {
        let mut m = Module {
            name: "m_test".into(),
            ..Module::default()
        };
        let a = port(0, "a", 4, Direction::In);
        let o = port(1, "o", 4, Direction::Out);
        m.inputs.push(a.clone());
        m.outputs.push(o.clone());
        m.nodes.push(Node::PrimaryInput { port: 0, width: 4 });
        m.drives.push((1, 0));
        let sv = to_sv(&m);
        assert!(sv.contains("module m_test ("));
        assert!(sv.contains("endmodule"));
        assert!(sv.contains("input  logic [3:0] a"));
        assert!(sv.contains("output logic [3:0] o"));
        assert!(sv.contains("assign o = a;"));
    }

    #[test]
    fn emits_array_packed_aggregate_typedef_and_indexed_aliases() {
        // AGGREGATE-ARRAY-PACKING.2: a uniform-width group annotated
        // `ArrayPacked` renders a packed-array typedef + one aggregate
        // port/side + positional (`[i]`) boundary aliases — distinct
        // from the `StructPacked` `.field` accessor surface.
        use crate::ir::{AggregateGroup, AggregateKind, AggregateLayout};
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a0", 8, Direction::In));
        m.inputs.push(port(1, "a1", 8, Direction::In));
        m.outputs.push(port(100, "o0", 8, Direction::Out));
        m.outputs.push(port(101, "o1", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.drives.push((100, 0));
        m.drives.push((101, 0));
        m.aggregate_layout = Some(AggregateLayout {
            kind: AggregateKind::ArrayPacked,
            inputs: Some(AggregateGroup {
                type_name: "m_in_t".into(),
                port_name: "m_in".into(),
                fields: vec![("a0".into(), 0), ("a1".into(), 1)],
            }),
            outputs: Some(AggregateGroup {
                type_name: "m_out_t".into(),
                port_name: "m_out".into(),
                fields: vec![("o0".into(), 100), ("o1".into(), 101)],
            }),
        });
        let sv = to_sv(&m);
        // Packed-array typedefs (N=2 elements, each 8 bits), not structs.
        assert!(
            sv.contains("typedef logic [1:0][7:0] m_in_t;"),
            "expected packed-array input typedef:\n{sv}"
        );
        assert!(
            sv.contains("typedef logic [1:0][7:0] m_out_t;"),
            "expected packed-array output typedef:\n{sv}"
        );
        assert!(
            !sv.contains("struct packed"),
            "array kind must not emit a struct:\n{sv}"
        );
        // One aggregate port per side replaces the folded members.
        assert!(sv.contains("input  m_in_t m_in"));
        assert!(sv.contains("output m_out_t m_out"));
        assert!(
            !sv.contains(" a0,") && !sv.contains(" a1,"),
            "members must be folded out of the port list:\n{sv}"
        );
        // Positional boundary aliases (`[i]`), not `.field`.
        assert!(
            sv.contains("wire [7:0] a0 = m_in[0];"),
            "input alias a0:\n{sv}"
        );
        assert!(
            sv.contains("wire [7:0] a1 = m_in[1];"),
            "input alias a1:\n{sv}"
        );
        assert!(
            sv.contains("assign m_out[0] = o0;"),
            "output drive o0:\n{sv}"
        );
        assert!(
            sv.contains("assign m_out[1] = o1;"),
            "output drive o1:\n{sv}"
        );
        assert!(
            !sv.contains("m_in."),
            "array access must be positional, not .field:\n{sv}"
        );
    }

    #[test]
    fn array_packed_single_bit_elements_emit_vector_typedef() {
        // Uniform width W=1: `width_decl(1)` is empty, so the element
        // dimension collapses and the typedef is a plain N-bit vector.
        use crate::ir::{AggregateGroup, AggregateKind, AggregateLayout};
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a0", 1, Direction::In));
        m.inputs.push(port(1, "a1", 1, Direction::In));
        m.inputs.push(port(2, "a2", 1, Direction::In));
        m.outputs.push(port(100, "o0", 1, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 1 });
        m.drives.push((100, 0));
        m.aggregate_layout = Some(AggregateLayout {
            kind: AggregateKind::ArrayPacked,
            inputs: Some(AggregateGroup {
                type_name: "m_in_t".into(),
                port_name: "m_in".into(),
                fields: vec![("a0".into(), 0), ("a1".into(), 1), ("a2".into(), 2)],
            }),
            outputs: None,
        });
        let sv = to_sv(&m);
        assert!(
            sv.contains("typedef logic [2:0] m_in_t;"),
            "1-bit elements collapse to an N-bit packed vector:\n{sv}"
        );
        assert!(
            sv.contains("wire  a0 = m_in[0];"),
            "1-bit alias has no width decl:\n{sv}"
        );
    }

    #[test]
    fn omits_clk_rst_n_when_no_flops() {
        // clk/rst_n are declared as input ports in the IR, but the emitter
        // must hide them when the module has zero flops.
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "clk", 1, Direction::In));
        m.inputs.push(port(1, "rst_n", 1, Direction::In));
        m.inputs.push(port(2, "a", 4, Direction::In));
        m.outputs.push(port(3, "o", 4, Direction::Out));
        m.clock = Some(0);
        m.reset = Some(1);
        m.nodes.push(Node::PrimaryInput { port: 2, width: 4 });
        m.drives.push((3, 0));
        let sv = to_sv(&m);
        assert!(
            !sv.contains("clk"),
            "clk must be omitted when module has no flops:\n{sv}"
        );
        assert!(
            !sv.contains("rst_n"),
            "rst_n must be omitted when module has no flops"
        );
        assert!(sv.contains("input  logic [3:0] a"));
    }

    #[test]
    fn hierarchy_wrapper_emits_clk_rst_n_without_local_flops() {
        let child = seq_child("child");

        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "clk", 1, Direction::In));
        top.inputs.push(port(1, "rst_n", 1, Direction::In));
        top.inputs.push(port(2, "a", 8, Direction::In));
        top.outputs.push(port(3, "o", 8, Direction::Out));
        top.clock = Some(0);
        top.reset = Some(1);
        top.nodes.push(Node::PrimaryInput { port: 0, width: 1 }); // node 0
        top.nodes.push(Node::PrimaryInput { port: 1, width: 1 }); // node 1
        top.nodes.push(Node::PrimaryInput { port: 2, width: 8 }); // node 2
        top.instances.push(Instance {
            id: 0,
            name: "u_0".into(),
            module: "child".into(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(0, 0), (1, 1), (2, 2)],
            param_bindings: Vec::new(),
        });
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 3,
            width: 8,
        }); // node 3
        top.drives.push((3, 3));

        let design = Design {
            top: "top".into(),
            modules: vec![child, top.clone()],
        };
        let sv = to_sv_in_design(&top, &design);
        assert!(
            sv.contains("input  logic  clk"),
            "wrapper must emit clk when it feeds child instances:\n{sv}"
        );
        assert!(
            sv.contains("input  logic  rst_n"),
            "wrapper must emit rst_n when it feeds child instances:\n{sv}"
        );
        assert!(sv.contains(".clk(clk)"));
        assert!(sv.contains(".rst_n(rst_n)"));
    }

    #[test]
    fn control_only_non_ansi_header_counts_descendant_clock_ports() {
        let top = Module {
            name: "top".into(),
            inputs: vec![
                port(0, "clk", 1, Direction::In),
                port(1, "rst_n", 1, Direction::In),
            ],
            clock: Some(0),
            reset: Some(1),
            nodes: vec![
                Node::PrimaryInput { port: 0, width: 1 },
                Node::PrimaryInput { port: 1, width: 1 },
                Node::Constant { value: 0, width: 8 },
            ],
            instances: vec![Instance {
                id: 0,
                name: "u_0".into(),
                module: "child".into(),
                role: InstanceRole::PlannedChild,
                inputs: vec![(0, 0), (1, 1), (2, 2)],
                param_bindings: Vec::new(),
            }],
            non_ansi_ports: true,
            ..Module::default()
        };
        let design = Design {
            top: top.name.clone(),
            modules: vec![seq_child("child"), top],
        };
        crate::ir::validate::validate_design(&design).unwrap();
        let (top, metrics) = crate::metrics::compute_design_modules(&design)
            .last()
            .unwrap();
        assert!(to_sv_in_design(top, &design).contains("module top (\n    clk,\n    rst_n\n);"));
        assert_eq!(metrics.num_emitted_non_ansi_port_headers, 1);
        assert_eq!(
            crate::metrics::compute_design(&design).num_emitted_non_ansi_port_headers,
            1
        );
    }

    #[test]
    fn hierarchy_comb_only_wrapper_omits_clk_rst_n_even_if_tagged() {
        let child = comb_child("child");

        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "clk", 1, Direction::In));
        top.inputs.push(port(1, "rst_n", 1, Direction::In));
        top.inputs.push(port(2, "a", 8, Direction::In));
        top.outputs.push(port(3, "o", 8, Direction::Out));
        top.clock = Some(0);
        top.reset = Some(1);
        top.nodes.push(Node::PrimaryInput { port: 0, width: 1 });
        top.nodes.push(Node::PrimaryInput { port: 1, width: 1 });
        top.nodes.push(Node::PrimaryInput { port: 2, width: 8 });
        top.instances.push(Instance {
            id: 0,
            name: "u_0".into(),
            module: "child".into(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(0, 2)],
            param_bindings: Vec::new(),
        });
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 1,
            width: 8,
        });
        top.drives.push((3, 3));

        let design = Design {
            top: "top".into(),
            modules: vec![child, top.clone()],
        };
        let sv = to_sv_in_design(&top, &design);
        assert!(
            !sv.contains("input  logic  clk"),
            "comb-only wrappers must not expose clk:\n{sv}"
        );
        assert!(
            !sv.contains("input  logic  rst_n"),
            "comb-only wrappers must not expose rst_n:\n{sv}"
        );
        assert!(
            !sv.contains(".clk("),
            "comb-only wrapper bound stray clk:\n{sv}"
        );
        assert!(
            !sv.contains(".rst_n("),
            "comb-only wrapper bound stray rst_n:\n{sv}"
        );
        assert!(sv.contains("input  logic [7:0] a"));
    }

    #[test]
    fn hierarchy_emits_unconnected_child_outputs_when_unused() {
        let mut child = comb_child("child");
        child.outputs.push(port(2, "spare", 8, Direction::Out));

        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "a", 8, Direction::In));
        top.outputs.push(port(1, "o", 8, Direction::Out));
        top.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        top.instances.push(Instance {
            id: 0,
            name: "u_0".into(),
            module: "child".into(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(0, 0)],
            param_bindings: Vec::new(),
        });
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 1,
            width: 8,
        });
        top.drives.push((1, 1));

        let design = Design {
            top: "top".into(),
            modules: vec![child, top.clone()],
        };
        let sv = to_sv_in_design(&top, &design);
        assert!(sv.contains(".o(instout_0_1)"), "{sv}");
        assert!(sv.contains(".spare()"), "{sv}");
    }

    #[test]
    fn hierarchy_grandparent_emits_clk_rst_n_for_sequential_descendants() {
        let child = seq_child("child");

        let mut parent = Module {
            name: "parent".into(),
            ..Module::default()
        };
        parent.inputs.push(port(0, "clk", 1, Direction::In));
        parent.inputs.push(port(1, "rst_n", 1, Direction::In));
        parent.inputs.push(port(2, "a", 8, Direction::In));
        parent.outputs.push(port(3, "o", 8, Direction::Out));
        parent.clock = Some(0);
        parent.reset = Some(1);
        parent.nodes.push(Node::PrimaryInput { port: 0, width: 1 });
        parent.nodes.push(Node::PrimaryInput { port: 1, width: 1 });
        parent.nodes.push(Node::PrimaryInput { port: 2, width: 8 });
        parent.instances.push(Instance {
            id: 0,
            name: "u_child".into(),
            module: "child".into(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(0, 0), (1, 1), (2, 2)],
            param_bindings: Vec::new(),
        });
        parent.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 3,
            width: 8,
        });
        parent.drives.push((3, 3));

        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "clk", 1, Direction::In));
        top.inputs.push(port(1, "rst_n", 1, Direction::In));
        top.inputs.push(port(2, "a", 8, Direction::In));
        top.outputs.push(port(3, "o", 8, Direction::Out));
        top.clock = Some(0);
        top.reset = Some(1);
        top.nodes.push(Node::PrimaryInput { port: 0, width: 1 });
        top.nodes.push(Node::PrimaryInput { port: 1, width: 1 });
        top.nodes.push(Node::PrimaryInput { port: 2, width: 8 });
        top.instances.push(Instance {
            id: 0,
            name: "u_parent".into(),
            module: "parent".into(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(0, 0), (1, 1), (2, 2)],
            param_bindings: Vec::new(),
        });
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 3,
            width: 8,
        });
        top.drives.push((3, 3));

        let design = Design {
            top: "top".into(),
            modules: vec![child, parent.clone(), top.clone()],
        };
        let parent_sv = to_sv_in_design(&parent, &design);
        let top_sv = to_sv_in_design(&top, &design);

        assert!(parent_sv.contains("input  logic  clk"), "{parent_sv}");
        assert!(parent_sv.contains("input  logic  rst_n"), "{parent_sv}");
        assert!(parent_sv.contains(".clk(clk)"), "{parent_sv}");
        assert!(parent_sv.contains(".rst_n(rst_n)"), "{parent_sv}");

        assert!(top_sv.contains("input  logic  clk"), "{top_sv}");
        assert!(top_sv.contains("input  logic  rst_n"), "{top_sv}");
        assert!(top_sv.contains(".clk(clk)"), "{top_sv}");
        assert!(top_sv.contains(".rst_n(rst_n)"), "{top_sv}");
    }

    #[test]
    fn emits_always_ff_with_single_clk_and_async_rst_n() {
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "clk", 1, Direction::In));
        m.inputs.push(port(1, "rst_n", 1, Direction::In));
        m.inputs.push(port(2, "a", 4, Direction::In));
        m.outputs.push(port(3, "o", 4, Direction::Out));
        m.clock = Some(0);
        m.reset = Some(1);
        // PrimaryInput node for `a`, FlopQ node for the flop.
        m.nodes.push(Node::PrimaryInput { port: 2, width: 4 }); // node 0
        m.nodes.push(Node::FlopQ { flop: 0, width: 4 }); // node 1
        m.flops.push(Flop {
            id: 0,
            width: 4,
            d: Some(0), // D := a (the PrimaryInput)
            q: 1,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.drives.push((3, 1)); // o := Q
        let sv = to_sv(&m);
        assert!(sv.contains("input  logic  clk"), "clk input missing:\n{sv}");
        assert!(sv.contains("input  logic  rst_n"), "rst_n input missing");
        assert!(
            sv.contains("always_ff @(posedge clk or negedge rst_n)"),
            "canonical always_ff header missing"
        );
        assert!(sv.contains("if (!rst_n)"), "active-low reset guard missing");
        assert!(sv.contains("flop_0 <= 4'h0;"), "reset branch missing");
        assert!(
            sv.contains("flop_0 <= a;"),
            "active-clock assignment missing"
        );
        assert!(
            sv.contains("assign o = flop_0;"),
            "output wiring to Q missing"
        );
    }

    #[test]
    fn emits_distinct_reset_kinds_and_clock_only_flops() {
        let mut m = Module {
            name: "mixed_reset".into(),
            clock: Some(0),
            reset: Some(1),
            clock_domains: vec![crate::ir::ClockDomain {
                clk: 0,
                rst_n: 1,
                name: "primary".into(),
            }],
            inputs: vec![
                port(0, "clk", 1, Direction::In),
                port(1, "rst_n", 1, Direction::In),
                port(2, "data_i", 4, Direction::In),
            ],
            nodes: vec![Node::PrimaryInput { port: 2, width: 4 }],
            ..Module::default()
        };
        for (id, reset_kind) in [ResetKind::Async, ResetKind::Sync, ResetKind::None]
            .into_iter()
            .enumerate()
        {
            let id = id as u32;
            let q = id + 1;
            let output = id + 3;
            m.outputs
                .push(port(output, &format!("data_o{id}"), 4, Direction::Out));
            m.nodes.push(Node::FlopQ { flop: id, width: 4 });
            m.drives.push((output, q));
            m.flops.push(Flop {
                id,
                width: 4,
                d: Some(0),
                q,
                reset_val: u128::from(id + 1),
                reset_kind,
                enable: None,
                kind: FlopKind::ZeroDefault,
                mux: FlopMux::None,
            });
        }

        crate::ir::validate::validate(&m).unwrap();
        let sv = to_sv(&m);
        assert!(
            sv.contains(concat!(
                "    always_ff @(posedge clk or negedge rst_n) begin\n",
                "        if (!rst_n) begin\n",
                "            flop_0 <= 4'h1;\n",
                "        end else begin\n",
                "            flop_0 <= data_i;\n",
                "        end\n",
                "    end\n",
            )),
            "{sv}"
        );
        assert!(
            sv.contains(concat!(
                "    always_ff @(posedge clk) begin\n",
                "        if (!rst_n) begin\n",
                "            flop_1 <= 4'h2;\n",
                "        end else begin\n",
                "            flop_1 <= data_i;\n",
                "        end\n",
                "    end\n",
            )),
            "{sv}"
        );
        assert!(
            sv.contains(concat!(
                "    always_ff @(posedge clk) begin\n",
                "        flop_2 <= data_i;\n",
                "    end\n",
            )),
            "{sv}"
        );
        assert_eq!(sv.matches("always_ff").count(), 3, "{sv}");

        let mut enabled = m.clone();
        enabled.inputs.push(port(6, "en", 1, Direction::In));
        let guard = enabled.nodes.len() as NodeId;
        enabled.nodes.push(Node::PrimaryInput { port: 6, width: 1 });
        for flop in &mut enabled.flops {
            flop.enable = Some(guard);
        }
        crate::ir::validate::validate(&enabled).unwrap();
        let enabled_sv = to_sv(&enabled);
        for id in 0..3 {
            let update = format!("flop_{id} <= data_i;");
            assert!(enabled_sv.contains(&format!("if (en) {update}")));
        }
        let (_, body) = sv.split_once(");\n").unwrap();
        let (_, enabled_body) = enabled_sv.split_once(");\n").unwrap();
        assert_eq!(enabled_body.replace("if (en) ", ""), body);
        enabled.flops[0].enable = Some(0);
        assert!(matches!(
            crate::ir::validate::validate(&enabled),
            Err(crate::ir::validate::ValidateError::FlopEnableWidthMismatch { flop: 0, .. })
        ));
        enabled.flops[0].enable = Some(u32::MAX);
        assert!(matches!(
            crate::ir::validate::validate(&enabled),
            Err(crate::ir::validate::ValidateError::UndefinedFlopNode {
                flop: 0,
                field: "enable",
                ..
            })
        ));

        m.clock_domains.clear();
        m.reset = None;
        m.inputs.retain(|input| input.id != 1);
        for flop in &mut m.flops {
            flop.reset_kind = ResetKind::None;
        }
        crate::ir::validate::validate(&m).unwrap();
        let sv = to_sv(&m);
        assert!(
            sv.contains(concat!(
                "    always_ff @(posedge clk) begin\n",
                "        flop_0 <= data_i;\n",
                "        flop_1 <= data_i;\n",
                "        flop_2 <= data_i;\n",
                "    end\n",
            )),
            "{sv}"
        );
        assert_eq!(sv.matches("always_ff").count(), 1, "{sv}");
        assert!(!sv.contains("rst_n"), "{sv}");
    }

    #[test]
    fn constant_and_operators_rendered() {
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.inputs.push(port(1, "b", 8, Direction::In));
        m.outputs.push(port(2, "o", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 }); // 1
        m.nodes.push(Node::Constant {
            width: 8,
            value: 0x5a,
        }); // 2
            // w_3 = a & b
        m.nodes.push(Node::Gate {
            op: GateOp::And,
            operands: vec![0, 1],
            width: 8,
            deps: DepSet::union(&[&DepSet::from_port(0), &DepSet::from_port(1)]),
        }); // 3
            // w_4 = w_3 ^ 8'h5a
        m.nodes.push(Node::Gate {
            op: GateOp::Xor,
            operands: vec![3, 2],
            width: 8,
            deps: DepSet::union(&[&DepSet::from_port(0), &DepSet::from_port(1)]),
        }); // 4
        m.drives.push((2, 4));
        let sv = to_sv(&m);
        assert!(sv.contains("assign and_0 = a & b;"));
        assert!(sv.contains("assign xor_0 = and_0 ^ 8'h5a;"));
        assert!(sv.contains("assign o = xor_0;"));
    }

    #[test]
    fn slice_and_concat_rendered() {
        // Both gates must be reachable from the output drive so the
        // Rule-18 live-set filter keeps them. Chain: o <- concat <-
        // (slice, slice); slice <- a.
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 8, Direction::In));
        m.outputs.push(port(1, "o", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0
        m.nodes.push(Node::Gate {
            op: GateOp::Slice { hi: 3, lo: 0 },
            operands: vec![0],
            width: 4,
            deps: DepSet::from_port(0),
        }); // 1
        m.nodes.push(Node::Gate {
            op: GateOp::Concat,
            operands: vec![1, 1],
            width: 8,
            deps: DepSet::from_port(0),
        }); // 2
        m.drives.push((1, 2));
        let sv = to_sv(&m);
        assert!(sv.contains("assign slice_0 = a[3:0];"));
        assert!(sv.contains("assign concat_0 = {2{slice_0}};"));
    }

    #[test]
    fn scalar_slice_renders_without_range_select() {
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 1, Direction::In));
        m.outputs.push(port(1, "o", 1, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 1 }); // 0
        m.nodes.push(Node::Gate {
            op: GateOp::Slice { hi: 0, lo: 0 },
            operands: vec![0],
            width: 1,
            deps: DepSet::from_port(0),
        }); // 1
        m.drives.push((1, 1));

        let sv = to_sv(&m);
        assert!(sv.contains("assign slice_0 = a;"));
        assert!(!sv.contains("a[0:0]"));
    }

    #[test]
    fn constant_slice_renders_as_folded_literal_not_literal_indexing() {
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.outputs.push(port(0, "o", 18, Direction::Out));
        m.nodes.push(Node::Constant {
            width: 20,
            value: 0,
        }); // 0
        m.nodes.push(Node::Gate {
            op: GateOp::Slice { hi: 18, lo: 1 },
            operands: vec![0],
            width: 18,
            deps: DepSet::new(),
        }); // 1
        m.drives.push((0, 1));

        let sv = to_sv(&m);
        assert!(sv.contains("assign slice_0 = 18'h0;"));
        assert!(!sv.contains("20'h0[18:1]"));
    }

    #[test]
    fn mux_rendered_with_ternary() {
        let mut m = Module {
            name: "m".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "s", 1, Direction::In));
        m.inputs.push(port(1, "a", 4, Direction::In));
        m.inputs.push(port(2, "b", 4, Direction::In));
        m.outputs.push(port(3, "o", 4, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 1 }); // 0
        m.nodes.push(Node::PrimaryInput { port: 1, width: 4 }); // 1
        m.nodes.push(Node::PrimaryInput { port: 2, width: 4 }); // 2
        m.nodes.push(Node::Gate {
            op: GateOp::Mux,
            operands: vec![0, 1, 2],
            width: 4,
            deps: DepSet::from_port(0),
        }); // 3
        m.drives.push((3, 3));
        let sv = to_sv(&m);
        assert!(sv.contains("assign mux_0 = (s) ? (a) : (b);"));
    }

    #[test]
    fn case_mux_emits_logic_and_always_comb_case() {
        let mut m = Module {
            name: "m_case".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "sel", 2, Direction::In));
        m.inputs.push(port(1, "a", 8, Direction::In));
        m.inputs.push(port(2, "b", 8, Direction::In));
        m.inputs.push(port(3, "c", 8, Direction::In));
        m.outputs.push(port(4, "o", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 2 });
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 });
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 });
        m.nodes.push(Node::PrimaryInput { port: 3, width: 8 });
        m.nodes.push(Node::Gate {
            op: GateOp::CaseMux,
            operands: vec![0, 1, 2, 3],
            width: 8,
            deps: DepSet::from_port(0),
        });
        m.drives.push((4, 4));

        let sv = to_sv(&m);
        assert!(sv.contains("logic [7:0] case_mux_0;"));
        assert!(sv.contains("always_comb begin"));
        assert!(sv.contains("case (sel)"));
        assert!(sv.contains("2'd0: case_mux_0 = a;"));
        assert!(sv.contains("2'd1: case_mux_0 = b;"));
        assert!(sv.contains("2'd2: case_mux_0 = c;"));
        assert!(sv.contains("default: case_mux_0 = 8'h0;"));
    }

    #[test]
    fn enum_case_uses_named_results_in_case_and_if_forms() {
        let mut m = Module {
            name: "enum_case".into(),
            enum_case_outputs: true,
            ..Module::default()
        };
        m.inputs.push(port(0, "sel", 2, Direction::In));
        m.outputs.push(port(1, "o", 1, Direction::Out));
        m.nodes.extend([
            Node::PrimaryInput { port: 0, width: 2 },
            Node::Constant { width: 1, value: 1 },
            Node::Constant { width: 1, value: 0 },
            Node::Gate {
                op: GateOp::CaseMux,
                operands: vec![0, 1, 2, 1],
                width: 1,
                deps: DepSet::from_port(0),
            },
        ]);
        m.drives.push((1, 3));

        let sv = to_sv(&m);
        assert_eq!(sv.matches("case_mux_0__v_1 = 1'h1").count(), 1);
        assert!(sv.contains("2'd2: case_mux_0 = case_mux_0__v_1;"));
        assert!(sv.contains("default: case_mux_0 = case_mux_0__v_0;"));
        assert_eq!(crate::metrics::compute(&m).num_emitted_case_result_enums, 1);

        m.case_mux_if_gates.insert(3);
        let priority = to_sv(&m);
        assert!(priority.contains("if (sel == 2'd2) case_mux_0 = case_mux_0__v_1;"));
        assert!(priority.contains("else case_mux_0 = case_mux_0__v_0;"));
        assert_eq!(crate::metrics::compute(&m).num_emitted_case_result_enums, 1);
    }

    #[test]
    fn case_mux_constant_selector_emits_continuous_assign() {
        let mut m = Module {
            name: "m_case_const_sel".into(),
            ..Module::default()
        };
        m.outputs.push(port(0, "o", 8, Direction::Out));
        m.nodes.push(Node::Constant { width: 2, value: 2 });
        m.nodes.push(Node::Constant {
            width: 8,
            value: 0x11,
        });
        m.nodes.push(Node::Constant {
            width: 8,
            value: 0x22,
        });
        m.nodes.push(Node::Constant {
            width: 8,
            value: 0x55,
        });
        m.nodes.push(Node::Gate {
            op: GateOp::CaseMux,
            operands: vec![0, 1, 2, 3],
            width: 8,
            deps: DepSet::new(),
        });
        m.drives.push((0, 4));

        let sv = to_sv(&m);
        assert!(sv.contains("logic [7:0] case_mux_0;"));
        assert!(sv.contains("assign case_mux_0 = 8'h55;"));
        assert!(!sv.contains("always_comb begin"));
    }

    #[test]
    fn casez_mux_emits_logic_and_always_comb_casez() {
        let mut m = Module {
            name: "m_casez".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "sel", 3, Direction::In));
        m.inputs.push(port(1, "a", 8, Direction::In));
        m.inputs.push(port(2, "b", 8, Direction::In));
        m.outputs.push(port(3, "o", 8, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 3 });
        m.nodes.push(Node::PrimaryInput { port: 1, width: 8 });
        m.nodes.push(Node::PrimaryInput { port: 2, width: 8 });
        m.nodes.push(Node::Constant {
            width: 3,
            value: 0b000,
        });
        m.nodes.push(Node::Constant {
            width: 3,
            value: 0b001,
        });
        m.nodes.push(Node::Constant {
            width: 3,
            value: 0b010,
        });
        m.nodes.push(Node::Constant {
            width: 3,
            value: 0b001,
        });
        m.nodes.push(Node::Gate {
            op: GateOp::CasezMux,
            operands: vec![0, 3, 4, 1, 5, 6, 2],
            width: 8,
            deps: DepSet::from_port(0),
        });
        m.drives.push((3, 7));

        let sv = to_sv(&m);
        assert!(sv.contains("logic [7:0] casez_mux_0;"));
        assert!(sv.contains("always_comb begin"));
        assert!(sv.contains("casez (sel)"));
        assert!(sv.contains("3'b00?: casez_mux_0 = a;"));
        assert!(sv.contains("3'b01?: casez_mux_0 = b;"));
        assert!(sv.contains("default: casez_mux_0 = 8'h0;"));
    }

    #[test]
    fn casez_mux_constant_selector_emits_continuous_assign() {
        let mut m = Module {
            name: "m_casez_const_sel".into(),
            ..Module::default()
        };
        m.outputs.push(port(0, "o", 8, Direction::Out));
        m.nodes.push(Node::Constant {
            width: 3,
            value: 0b011,
        });
        m.nodes.push(Node::Constant {
            width: 3,
            value: 0b000,
        });
        m.nodes.push(Node::Constant {
            width: 3,
            value: 0b001,
        });
        m.nodes.push(Node::Constant {
            width: 8,
            value: 0xaa,
        });
        m.nodes.push(Node::Constant {
            width: 3,
            value: 0b010,
        });
        m.nodes.push(Node::Constant {
            width: 3,
            value: 0b001,
        });
        m.nodes.push(Node::Constant {
            width: 8,
            value: 0xbb,
        });
        m.nodes.push(Node::Gate {
            op: GateOp::CasezMux,
            operands: vec![0, 1, 2, 3, 4, 5, 6],
            width: 8,
            deps: DepSet::new(),
        });
        m.drives.push((0, 7));

        let sv = to_sv(&m);
        assert!(sv.contains("logic [7:0] casez_mux_0;"));
        assert!(sv.contains("assign casez_mux_0 = 8'hbb;"));
        assert!(!sv.contains("always_comb begin"));
    }

    #[test]
    fn for_fold_emits_logic_and_always_comb_for_loop() {
        let mut m = Module {
            name: "m_for_fold".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "src", 8, Direction::In));
        m.outputs.push(port(1, "o", 2, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.nodes.push(Node::Gate {
            op: GateOp::ForFold {
                kind: ForFoldKind::Xor,
                trip_count: 4,
                chunk_width: 2,
            },
            operands: vec![0],
            width: 2,
            deps: DepSet::from_port(0),
        });
        m.drives.push((1, 1));

        let sv = to_sv(&m);
        assert!(sv.contains("logic [1:0] for_fold_xor_0;"));
        assert!(sv.contains("always_comb begin"));
        assert!(sv.contains("for_fold_xor_0 = 2'h0;"));
        assert!(sv.contains("for (int i = 0; i < 4; i++) begin"));
        assert!(sv.contains("for_fold_xor_0 = for_fold_xor_0 ^ src[(i * 2) +: 2];"));
    }

    #[test]
    fn for_fold_constant_source_emits_continuous_assign() {
        let mut m = Module {
            name: "m_for_fold_const".into(),
            ..Module::default()
        };
        m.outputs.push(port(0, "o", 4, Direction::Out));
        m.nodes.push(Node::Constant {
            width: 8,
            value: 0xa5,
        });
        m.nodes.push(Node::Gate {
            op: GateOp::ForFold {
                kind: ForFoldKind::And,
                trip_count: 2,
                chunk_width: 4,
            },
            operands: vec![0],
            width: 4,
            deps: DepSet::new(),
        });
        m.drives.push((0, 1));

        let sv = to_sv(&m);
        assert!(sv.contains("logic [3:0] for_fold_and_0;"));
        assert!(sv.contains("assign for_fold_and_0 = 4'h0;"));
        assert!(!sv.contains("always_comb begin"));
    }

    #[test]
    fn hierarchical_design_emits_real_instance_connections() {
        let mut child = Module {
            name: "child".into(),
            ..Module::default()
        };
        child.inputs.push(port(0, "a", 8, Direction::In));
        child.outputs.push(port(1, "o", 8, Direction::Out));
        child.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        child.drives.push((1, 0));

        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "u_0__a", 8, Direction::In));
        top.outputs.push(port(1, "u_0__o", 8, Direction::Out));
        top.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        top.instances.push(crate::ir::Instance {
            id: 0,
            name: "u_0".into(),
            module: "child".into(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(0, 0)],
            param_bindings: Vec::new(),
        });
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 1,
            width: 8,
        });
        top.drives.push((1, 1));

        let design = Design {
            top: "top".into(),
            modules: vec![child, top],
        };

        let sv = to_sv_design(&design);
        assert!(sv.contains("module child"));
        assert!(sv.contains("module top"));
        assert!(sv.contains("wire [7:0] instout_0_1;"));
        assert!(sv.contains("child u_0 ("));
        assert!(sv.contains(".a(u_0__a)"));
        assert!(sv.contains(".o(instout_0_1)"));
        assert!(sv.contains("assign u_0__o = instout_0_1;"));
    }

    #[test]
    fn signed_resize_keeps_symbolic_width_in_assignments_and_functions() {
        let mut m = Module {
            name: "signed_resize_fixture".into(),
            param_env: Some(crate::ir::ParamEnv {
                name: "W".into(),
                design_value: 5,
                min: 5,
                max: 7,
            }),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 4, Direction::In));
        m.outputs.push(port(1, "y", 5, Direction::Out));
        m.parameterized_output_ports.push(1);
        m.nodes.push(Node::PrimaryInput { port: 0, width: 4 });
        let (resize, _) = m.intern_gate(
            GateOp::Signed(SignedOp::Resize),
            vec![0],
            5,
            DepSet::from_port(0),
        );
        m.drives.push((1, resize));
        crate::ir::validate::validate(&m).expect("valid parameterized signed resize");
        assert!(to_sv(&m).contains("assign signed_resize_0 = $unsigned(W'($signed(a)));"));

        m.function_emit_gates.insert(resize);
        assert!(to_sv(&m).contains("signed_resize_0__f = $unsigned(W'($signed(a0)));"));
    }

    #[test]
    fn signed_inline_negation_uses_a_typed_operand_and_signed_literal() {
        let mut m = Module {
            name: "signed_negation_fixture".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "a", 4, Direction::In));
        m.outputs.push(port(1, "y", 4, Direction::Out));
        m.nodes.push(Node::PrimaryInput { port: 0, width: 4 });
        let (negative_one, _) = m.intern_constant(4, 0xf);
        let (negated, _) = m.intern_gate(
            GateOp::Signed(SignedOp::Negate),
            vec![0],
            4,
            DepSet::from_port(0),
        );
        let (sum, _) = m.intern_gate(
            GateOp::Signed(SignedOp::Add),
            vec![negated, negative_one],
            4,
            DepSet::from_port(0),
        );
        m.drives.push((1, sum));

        crate::ir::validate::validate(&m).expect("valid signed arithmetic fixture");
        let sv = to_sv(&m);
        assert!(sv.contains("wire signed [3:0] signed_neg_0__signed_input = $signed(a);"));
        assert!(sv.contains("assign signed_neg_0 = $unsigned(-signed_neg_0__signed_input);"));
        assert!(sv.contains("assign signed_add_0 = $unsigned($signed(signed_neg_0) + 4'shf);"));
    }

    #[test]
    fn instance_with_param_bindings_emits_parameter_override_list() {
        let mut child = Module {
            name: "child".into(),
            param_env: Some(crate::ir::ParamEnv {
                name: "W".into(),
                min: 4,
                max: 8,
                design_value: 8,
            }),
            parameterized_input_ports: vec![0],
            parameterized_output_ports: vec![1],
            ..Module::default()
        };
        child.inputs.push(port(0, "a", 8, Direction::In));
        child.outputs.push(port(1, "o", 8, Direction::Out));
        child.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        child.drives.push((1, 0));

        let mut top = Module {
            name: "top".into(),
            ..Module::default()
        };
        top.inputs.push(port(0, "u_0__a", 6, Direction::In));
        top.inputs.push(port(2, "u_1__a", 8, Direction::In));
        top.outputs.push(port(1, "u_0__o", 6, Direction::Out));
        top.outputs.push(port(3, "u_1__o", 8, Direction::Out));
        top.nodes.push(Node::PrimaryInput { port: 0, width: 6 });
        top.nodes.push(Node::PrimaryInput { port: 2, width: 8 });
        // Instance 0: parameter override present.
        top.instances.push(crate::ir::Instance {
            id: 0,
            name: "u_0".into(),
            module: "child".into(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(0, 0)],
            param_bindings: vec![("W".to_string(), 6)],
        });
        // Instance 1: no overrides — must stay byte-identical form.
        top.instances.push(crate::ir::Instance {
            id: 1,
            name: "u_1".into(),
            module: "child".into(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(0, 1)],
            param_bindings: Vec::new(),
        });
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 1,
            width: 6,
        });
        top.nodes.push(Node::InstanceOutput {
            instance: 1,
            port: 1,
            width: 8,
        });
        top.drives.push((1, 2));
        top.drives.push((3, 3));

        let mut design = Design {
            top: "top".into(),
            modules: vec![child, top],
        };
        crate::ir::validate::validate_design(&design).unwrap();
        let sv = to_sv_design(&design);
        assert!(
            sv.contains("child #(.W(6)) u_0 ("),
            "instance with param_bindings must emit `#(.W(6))`:\n{sv}"
        );
        assert!(
            sv.contains("child u_1 ("),
            "instance with empty param_bindings must be byte-identical (no `#(`):\n{sv}"
        );
        design.modules[1].positional_param_overrides = true;
        assert_eq!(to_sv_design(&design), sv.replace("#(.W(6))", "#(6)"));
    }

    // ===================================================================
    // MULTI-CLOCK-CDC.2 — cargo-portable proofs of the IR-level
    // clock-domain extension + emitter's per-domain `always_ff` shape.
    // The K=1 default (empty `clock_domains`, empty `flop_domains`) is
    // byte-identical to pre-`.2` ANVIL — verified by the existing
    // `emits_always_ff_with_single_clk_and_async_rst_n` test above
    // continuing to pass, plus the `tests/snapshots.rs` golden-file
    // regression. The `effective_clock_domains` accessor and the K=2
    // multi-clock emit shape are the new behavior exercised here.
    // ===================================================================

    #[test]
    fn effective_clock_domains_synthesises_single_default_from_k1_module() {
        // K=1 default: empty `clock_domains`, but `clock`+`reset` are
        // set — should synthesise a single `ClockDomain { clk, rst_n,
        // name: "default" }`.
        let seq = seq_child("dummy");
        let domains = seq.effective_clock_domains();
        assert_eq!(domains.len(), 1);
        assert_eq!(domains[0].clk, 0);
        assert_eq!(domains[0].rst_n, 1);
        assert_eq!(domains[0].name, "default");

        // Pure-comb module (no clock at all) — effective is empty.
        let comb = comb_child("comb");
        assert!(comb.effective_clock_domains().is_empty());
    }

    #[test]
    fn flop_domain_defaults_to_zero_when_flop_domains_empty() {
        let seq = seq_child("dummy");
        // Empty `flop_domains` — every flop should default to domain 0.
        for flop in &seq.flops {
            assert_eq!(seq.flop_domain(flop.id), 0);
        }
    }

    #[test]
    fn emits_one_always_ff_block_per_clock_domain_when_k_equals_two() {
        // Build a hand-built K=2 module with two flops, one per
        // domain. The emit must produce TWO `always_ff` headers, each
        // with its own clk/rst_n.
        use crate::ir::ClockDomain;
        let mut m = Module {
            name: "two_domain".into(),
            ..Module::default()
        };
        m.inputs.push(port(0, "clk_a", 1, Direction::In));
        m.inputs.push(port(1, "rst_n_a", 1, Direction::In));
        m.inputs.push(port(2, "clk_b", 1, Direction::In));
        m.inputs.push(port(3, "rst_n_b", 1, Direction::In));
        m.inputs.push(port(4, "i_a", 4, Direction::In));
        m.inputs.push(port(5, "i_b", 4, Direction::In));
        m.outputs.push(port(6, "o_a", 4, Direction::Out));
        m.outputs.push(port(7, "o_b", 4, Direction::Out));
        // Two domains, no implicit fallback (clock/reset stay None).
        m.clock_domains.push(ClockDomain {
            clk: 0,
            rst_n: 1,
            name: "a".into(),
        });
        m.clock_domains.push(ClockDomain {
            clk: 2,
            rst_n: 3,
            name: "b".into(),
        });
        // The hierarchy-wrapper-emits-clk path expects `Module.clock`
        // to be `Some` for the port-decl gate; set it to the first
        // domain's clk to keep the port-emit happy. The
        // `effective_clock_domains` accessor still uses the
        // populated `clock_domains` (which takes precedence).
        m.clock = Some(0);
        m.reset = Some(1);
        // Two PrimaryInputs (i_a, i_b) + two FlopQ leaves.
        m.nodes.push(Node::PrimaryInput { port: 4, width: 4 }); // node 0
        m.nodes.push(Node::PrimaryInput { port: 5, width: 4 }); // node 1
        m.nodes.push(Node::FlopQ { flop: 0, width: 4 }); // node 2
        m.nodes.push(Node::FlopQ { flop: 1, width: 4 }); // node 3
        m.flops.push(Flop {
            id: 0,
            width: 4,
            d: Some(0),
            q: 2,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.flops.push(Flop {
            id: 1,
            width: 4,
            d: Some(1),
            q: 3,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.flop_domains.insert(0, 0); // flop 0 → domain 0 (a)
        m.flop_domains.insert(1, 1); // flop 1 → domain 1 (b)
        m.drives.push((6, 2));
        m.drives.push((7, 3));

        let sv = to_sv(&m);
        // Domain A: clk_a/rst_n_a, flop 0.
        assert!(
            sv.contains("always_ff @(posedge clk_a or negedge rst_n_a)"),
            "domain A always_ff header missing:\n{sv}"
        );
        // Domain B: clk_b/rst_n_b, flop 1.
        assert!(
            sv.contains("always_ff @(posedge clk_b or negedge rst_n_b)"),
            "domain B always_ff header missing:\n{sv}"
        );
        // Each domain has its own reset guard.
        assert!(sv.contains("if (!rst_n_a)"), "domain A reset guard missing");
        assert!(sv.contains("if (!rst_n_b)"), "domain B reset guard missing");
        // Two distinct `end else begin` halves (one per domain).
        let n_blocks = sv.matches("always_ff @(").count();
        assert_eq!(
            n_blocks, 2,
            "expected exactly 2 always_ff blocks (one per domain); got {n_blocks}:\n{sv}"
        );
        // Domain A's flop is assigned in domain A's block; domain B's
        // flop is assigned in domain B's block (verified by the
        // grouping logic — both `flop_0 <=` and `flop_1 <=` must
        // appear, but in their respective blocks).
        assert!(
            sv.contains("flop_0 <= 4'h0;"),
            "flop 0 reset assignment missing"
        );
        assert!(
            sv.contains("flop_1 <= 4'h0;"),
            "flop 1 reset assignment missing"
        );
        assert!(
            sv.contains("flop_0 <= i_a;"),
            "flop 0 active-clock assignment missing"
        );
        assert!(
            sv.contains("flop_1 <= i_b;"),
            "flop 1 active-clock assignment missing"
        );

        m.inputs[3].name = "reset_b".into();
        m.active_high_reset_ports.insert(3);
        m.falling_edge_clock_ports.insert(2);
        crate::ir::validate::validate(&m)
            .expect("mixed domain clock and reset controls must validate");
        let sv = to_sv(&m);
        assert!(sv.contains("@(posedge clk_a or negedge rst_n_a) begin\n        if (!rst_n_a)"));
        assert!(sv.contains("@(negedge clk_b or posedge reset_b) begin\n        if (reset_b)"));
        m.flops[1].reset_kind = ResetKind::Sync;
        let sv = to_sv(&m);
        assert!(sv.contains("@(negedge clk_b) begin\n        if (reset_b)"));
        assert!(!sv.contains("or posedge reset_b"));
    }

    #[test]
    fn flop_domain_lookup_honors_populated_flop_domains_map() {
        use crate::ir::ClockDomain;
        let mut m = Module::default();
        m.clock_domains.push(ClockDomain {
            clk: 0,
            rst_n: 1,
            name: "a".into(),
        });
        m.clock_domains.push(ClockDomain {
            clk: 2,
            rst_n: 3,
            name: "b".into(),
        });
        m.flop_domains.insert(0, 0);
        m.flop_domains.insert(1, 1);
        m.flop_domains.insert(2, 1);
        assert_eq!(m.flop_domain(0), 0);
        assert_eq!(m.flop_domain(1), 1);
        assert_eq!(m.flop_domain(2), 1);
        // Absent flop → defaults to 0.
        assert_eq!(m.flop_domain(99), 0);
    }

    /// `UNUSED-BITS-OF-SIGNAL.4a2` — the static-fold counter and the emitted
    /// text must answer the same question, gate for gate.
    ///
    /// **Why this test lives here and not in `tests/`.** The comparison needs
    /// `build_names`, which is private: reconstructing a wire name in an
    /// integration test would restate the naming rule and could drift from it,
    /// which is the same failure the counter itself was added to avoid. Inside
    /// this module both readers are visible, so neither side is approximated.
    ///
    /// The two readers are genuinely independent given the metric: one walks
    /// the IR through `resolve_static_structured_gate`, the other reads the
    /// characters `to_sv` produced. A folded structured gate is printed by the
    /// combinational-assign loop as `    assign <name> = …;`; an unfolded one
    /// gets an `always_comb` block instead and never carries that prefix.
    ///
    /// Scope, stated rather than assumed: the emit loop skips a structured gate
    /// that a default-off projection has claimed (cone-interior, generate-loop,
    /// nested generate-loop). All three knobs are `0.0` here, so no such gate
    /// exists and the population is every structured gate in the module.
    #[test]
    fn static_fold_counter_agrees_with_the_emitted_text() {
        use crate::config::{Config, ConstructionStrategy};
        use crate::gen::Generator;

        // One block motif at a time: the rolls are sequential, so a single
        // `case_mux_prob = 1.0` would starve the two after it.
        let motifs: [(&str, f64, f64, f64); 3] = [
            ("case_mux", 1.0, 0.0, 0.0),
            ("casez_mux", 0.0, 1.0, 0.0),
            ("for_fold", 0.0, 0.0, 1.0),
        ];
        let strategies = [
            ConstructionStrategy::Sequential,
            ConstructionStrategy::Shuffled,
            ConstructionStrategy::Interleaved,
        ];

        let mut total_folded = 0u32;
        let mut total_structured = 0u32;
        for (label, case_p, casez_p, fold_p) in motifs {
            for strategy in strategies {
                for seed in 0..8u64 {
                    let m = Generator::new(Config {
                        seed,
                        case_mux_prob: case_p,
                        casez_mux_prob: casez_p,
                        for_fold_prob: fold_p,
                        comb_mux_prob: 0.0,
                        priority_encoder_prob: 0.0,
                        flop_prob: 0.0,
                        max_depth: 3,
                        min_mux_arms: 2,
                        max_mux_arms: 4,
                        construction_strategy: strategy,
                        ..Config::default()
                    })
                    .generate_module();

                    let metrics = crate::metrics::compute(&m);
                    let (names, _) = build_names(&m);
                    let sv = to_sv(&m);

                    let (mut case_mux, mut casez_mux, mut for_fold) = (0u32, 0u32, 0u32);
                    for (idx, node) in m.nodes.iter().enumerate() {
                        let Node::Gate { op, .. } = node else {
                            continue;
                        };
                        if !matches!(
                            op,
                            GateOp::CaseMux | GateOp::CasezMux | GateOp::ForFold { .. }
                        ) {
                            continue;
                        }
                        total_structured += 1;
                        let name = names[idx].as_ref().expect("gate name assigned");
                        if !sv.contains(&format!("    assign {name} = ")) {
                            continue;
                        }
                        match op {
                            GateOp::CaseMux => case_mux += 1,
                            GateOp::CasezMux => casez_mux += 1,
                            _ => for_fold += 1,
                        }
                    }

                    let where_ = format!("{label}/{strategy:?}/seed {seed}");
                    assert_eq!(
                        (case_mux, casez_mux, for_fold),
                        (
                            metrics.num_statically_folded_case_mux_blocks,
                            metrics.num_statically_folded_casez_mux_blocks,
                            metrics.num_statically_folded_for_fold_blocks,
                        ),
                        "{where_}: the static-fold counter disagrees with the emitted text \
                         (text says case/casez/for-fold {case_mux}/{casez_mux}/{for_fold})"
                    );
                    total_folded += case_mux + casez_mux + for_fold;
                }
            }
        }

        // Non-vacuity, on BOTH sides. Without the first the equality above is
        // satisfied by a module with no structured gates at all; without the
        // second it is satisfied by a counter and an emitter that both report
        // zero because nothing ever folds — and the whole point of the counter
        // is that this population is not empty.
        assert!(
            total_structured > 0,
            "the sweep produced no structured gates, so the agreement asserted \
             above is vacuous"
        );
        assert!(
            total_folded > 0,
            "the sweep produced no statically folded structured gate, so the \
             agreement asserted above never exercised a non-zero count"
        );
        eprintln!(
            "static-fold counter: {total_folded} of {total_structured} structured \
             gates resolved at emit time, agreeing with the text on every module"
        );
    }
}
