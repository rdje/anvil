//! Leaf-module generation: N inputs, M outputs, internal cones with
//! optional flops. A shared clock and reset with declared polarity.

use super::{
    cone::{self, FlopWorklist},
    pool::SignalPool,
    Generator,
};
use crate::config::{Config, ConstructionStrategy, MemoryForm};
use crate::ir::{
    DepSet, Direction, Fsm, FsmEncoding, GateOp, KnobId, MemKind, Memory, MemoryWritePort, Module,
    ModuleInterfaceProfile, Node, NodeId, Port, PortId, ResetKind,
};
use rand::seq::SliceRandom;
use rand::Rng;
use tracing::{debug, info, instrument};

fn add_leaf_control_ports(module: &mut Module, config: &Config) {
    let clock = 0;
    let reset = 1;
    module.inputs.extend([
        Port {
            id: clock,
            name: super::generated_clock_name(config.falling_edge_clock).into(),
            width: 1,
            dir: Direction::In,
        },
        Port {
            id: reset,
            name: super::generated_reset_name(config.active_high_reset).into(),
            width: 1,
            dir: Direction::In,
        },
    ]);
    module.clock = Some(clock);
    module.reset = Some(reset);
    if config.falling_edge_clock {
        module.falling_edge_clock_ports.insert(clock);
    }
    if config.active_high_reset {
        module.active_high_reset_ports.insert(reset);
    }
}

/// Generate one leaf module: ports, internal cones, and optional state.
///
/// This remains the Phase 1/2/3 kernel. Future hierarchy should compose
/// leaf modules above this function rather than silently folding
/// inter-module generation into it.
#[instrument(level = "info", skip(g), fields(seed = g.cfg.seed))]
pub fn generate_leaf_module(g: &mut Generator, index: u64) -> Module {
    generate_leaf_module_with_interface_profile(g, index, None)
}

/// Rules-first parameterizable-leaf constructor
/// (PHASE-5-PARAMETERIZATION.2.2.2).
///
/// Builds a **width-homogeneous combinational leaf** by construction:
/// a single design width `W >= 2`; `n_in` data inputs and `n_out`
/// outputs all width `W`; no `clk`/`rst_n` (purely combinational, no
/// flops, no instances); each output driven by one N-arity
/// width-preserving gate (`Xor`/`And`/`Or`/`Add`) over *all* input
/// nodes, so every port and every node width equals `W`. No
/// `Constant`/`Slice`/`Concat`/`ForFold`/`Mux`/compare. The
/// `is_width_generic` soundness gate therefore always accepts the
/// result, and the single emitted SystemVerilog body text is correct
/// for every `W` — valid by construction, not by post-hoc filtering.
///
/// All random choices go through `g.rng` (reproducible). The op
/// palette is indexed by output position so the first outputs use
/// distinct ops (distinct expressions); identical expressions beyond
/// the palette legitimately share a node (fanout).
fn build_parameterizable_leaf(g: &mut Generator, index: u64) -> Module {
    let mut m = Module {
        name: g.module_name(index),
        max_ast_instances: g.cfg.max_ast_instances.max(1),
        mux_arm_duplication_rate: g.cfg.mux_arm_duplication_rate.clamp(0.0, 1.0),
        operand_duplication_rate: g.cfg.operand_duplication_rate.clamp(0.0, 1.0),
        identity_mode: g.cfg.identity_mode,
        factorization_level: g.cfg.factorization_level,
        bisimulation_flop_merge: g.cfg.bisimulation_flop_merge,
        ..Module::default()
    };

    // Design width: >= 2 (so `[W-1:0]` is well-formed) and within the
    // configured width band.
    let w_lo = g.cfg.min_width.max(2);
    let w_hi = g.cfg.max_width.max(w_lo);
    let width: u32 = g.rng.gen_range(w_lo..=w_hi);

    // N-arity width-preserving operators need >= 2 operands; keep the
    // interface small and bounded.
    let n_in: usize = g.rng.gen_range(2..=4);
    let n_out: usize = g.rng.gen_range(1..=3);

    // Data input ports (ids 0..n_in) + their PrimaryInput nodes. No
    // control ports: a width-homogeneous module is purely
    // combinational, so width-1 clk/rst_n must not appear.
    let mut input_nodes: Vec<NodeId> = Vec::with_capacity(n_in);
    let mut input_deps: Vec<DepSet> = Vec::with_capacity(n_in);
    for i in 0..n_in {
        let port_id = i as PortId;
        m.inputs.push(Port {
            id: port_id,
            name: format!("i_{}", i),
            width,
            dir: Direction::In,
        });
        let node_id = m.nodes.len() as NodeId;
        m.nodes.push(Node::PrimaryInput {
            port: port_id,
            width,
        });
        input_nodes.push(node_id);
        input_deps.push(DepSet::from_port(port_id));
    }

    // Output ports (ids n_in..n_in+n_out), each driven by one
    // width-preserving N-arity gate over all input nodes.
    let palette = [GateOp::Xor, GateOp::And, GateOp::Or, GateOp::Add];
    let deps = DepSet::union(&input_deps.iter().collect::<Vec<_>>());
    for o in 0..n_out {
        let port_id = (n_in + o) as PortId;
        m.outputs.push(Port {
            id: port_id,
            name: format!("o_{}", o),
            width,
            dir: Direction::Out,
        });
        let op = palette[o % palette.len()];
        let (root, _) = m.intern_gate(op, input_nodes.clone(), width, deps.clone());
        m.drives.push((port_id, root));
    }

    m
}

/// Build one memory and expose its port bindings directly on the leaf interface.
fn build_memory_leaf(g: &mut Generator, index: u64) -> Module {
    let mut m = Module {
        name: g.module_name(index),
        max_ast_instances: g.cfg.max_ast_instances.max(1),
        mux_arm_duplication_rate: g.cfg.mux_arm_duplication_rate.clamp(0.0, 1.0),
        operand_duplication_rate: g.cfg.operand_duplication_rate.clamp(0.0, 1.0),
        identity_mode: g.cfg.identity_mode,
        factorization_level: g.cfg.factorization_level,
        bisimulation_flop_merge: g.cfg.bisimulation_flop_merge,
        ..Module::default()
    };
    let addr_width: u32 = g.rng.gen_range(2..=4);
    let data_width = match g.cfg.memory_form {
        MemoryForm::Legacy => {
            let dw_lo = g.cfg.min_width.max(2);
            g.rng.gen_range(dw_lo..=g.cfg.max_width.max(dw_lo))
        }
        MemoryForm::ByteWrite => 8 * g.rng.gen_range(g.cfg.byte_write_word_bytes()),
        MemoryForm::AsyncRead | MemoryForm::TrueDualPort => {
            g.rng.gen_range(g.cfg.min_width..=g.cfg.max_width)
        }
    };
    let kind = match g.cfg.memory_form {
        MemoryForm::Legacy if g.rng.gen_bool(0.5) => MemKind::SimpleDualPort,
        MemoryForm::Legacy => MemKind::SinglePort,
        MemoryForm::AsyncRead => MemKind::AsyncRead,
        MemoryForm::ByteWrite => MemKind::ByteWrite,
        MemoryForm::TrueDualPort => MemKind::TrueDualPort,
    };

    add_leaf_control_ports(&mut m, &g.cfg);
    let mut add_input = |name: &str, width| {
        let port = m.inputs.len() as PortId;
        let node = m.nodes.len() as NodeId;
        m.inputs.push(Port {
            id: port,
            name: name.into(),
            width,
            dir: Direction::In,
        });
        m.nodes.push(Node::PrimaryInput { port, width });
        node
    };
    let (write_ports, read_addresses) = if kind == MemKind::TrueDualPort {
        let enable_a = add_input("we_a", 1);
        let enable_b = add_input("we_b", 1);
        let address_a = add_input("addr_a", addr_width);
        let address_b = add_input("addr_b", addr_width);
        let data_a = add_input("wdata_a", data_width);
        let data_b = add_input("wdata_b", data_width);
        (
            vec![
                MemoryWritePort {
                    enable: enable_a,
                    address: address_a,
                    data: data_a,
                    byte_enable: None,
                },
                MemoryWritePort {
                    enable: enable_b,
                    address: address_b,
                    data: data_b,
                    byte_enable: None,
                },
            ],
            vec![address_a, address_b],
        )
    } else {
        let enable = add_input("we", 1);
        let address = add_input("waddr", addr_width);
        let data = add_input("wdata", data_width);
        let read_address = if kind == MemKind::SinglePort {
            address
        } else {
            add_input("raddr", addr_width)
        };
        let byte_enable =
            (kind == MemKind::ByteWrite).then(|| add_input("byte_en", data_width / 8));
        (
            vec![MemoryWritePort {
                enable,
                address,
                data,
                byte_enable,
            }],
            vec![read_address],
        )
    };
    m.memories.push(Memory {
        id: 0,
        addr_width,
        data_width,
        kind,
        write_ports,
        read_addresses,
    });
    let output_names: &[&str] = if kind == MemKind::TrueDualPort {
        &["rdata_a", "rdata_b"]
    } else {
        &["rdata"]
    };
    for (read_port, &name) in output_names.iter().enumerate() {
        let port = (m.inputs.len() + read_port) as PortId;
        let node = m.nodes.len() as NodeId;
        m.outputs.push(Port {
            id: port,
            name: name.into(),
            width: data_width,
            dir: Direction::Out,
        });
        m.nodes.push(Node::MemRead {
            mem: 0,
            read_port: read_port as u32,
            width: data_width,
        });
        m.drives.push((port, node));
    }
    if g.cfg.stateful_cone_prob > 0.0
        && g.roll_knob(&mut m, KnobId::StatefulConeProb, g.cfg.stateful_cone_prob)
    {
        add_memory_cones(&mut m, kind);
    }
    m
}

fn mix_motif_signal(m: &mut Module, source: NodeId, name: &str) -> NodeId {
    let width = m.nodes[source as usize].width();
    let port = (m.inputs.len() + m.outputs.len()) as PortId;
    let input = m.nodes.len() as NodeId;
    m.inputs.push(Port {
        id: port,
        name: name.into(),
        width,
        dir: Direction::In,
    });
    m.nodes.push(Node::PrimaryInput { port, width });
    // The FSM state remains a dependency boundary. A Mealy result also
    // reads the selector on the same cycle.
    let selector_deps = match m.nodes[source as usize] {
        Node::FsmOut { fsm, .. } if m.fsms[fsm as usize].is_mealy() => {
            cone::node_deps(m, m.fsms[fsm as usize].sel)
        }
        _ => DepSet::new(),
    };
    let deps = DepSet::union(&[
        &cone::node_deps(m, source),
        &selector_deps,
        &DepSet::from_port(port),
    ]);
    m.intern_gate(GateOp::Xor, vec![source, input], width, deps)
        .0
}

fn add_memory_cones(m: &mut Module, kind: MemKind) {
    let paths: &[(&str, &str)] = if kind == MemKind::TrueDualPort {
        &[("write_mix_a", "read_mix_a"), ("write_mix_b", "read_mix_b")]
    } else {
        &[("write_mix", "read_mix")]
    };
    if kind == MemKind::AsyncRead {
        let address = m.memories[0].read_addresses[0];
        m.memories[0].read_addresses[0] = mix_motif_signal(m, address, "address_mix");
    }
    for (index, &(write_mix, read_mix)) in paths.iter().enumerate() {
        let data = m.memories[0].write_ports[index].data;
        m.memories[0].write_ports[index].data = mix_motif_signal(m, data, write_mix);
        let read = m.drives[index].1;
        m.drives[index].1 = mix_motif_signal(m, read, read_mix);
    }
}

/// `PHASE-6-ADVANCED-MOTIFS.3.2b`. Builds, by rule, a single-`Fsm`
/// generated-encoding Moore-FSM leaf whose emitted SV is the
/// `.3.1`-probed-clean template (encoding-derived `localparam` state
/// constants + an async-reset state register on the declared clock and
/// reset + `always_comb` next-state / Moore-output `case`s).
/// Valid by construction — not a post-hoc filter. All random choices
/// (state count, encoding, selector width, output width) go through
/// `g.rng` (reproducible). The FSM is the only state. By default
/// `sel` drives the next-state decode and the opaque `Node::FsmOut`
/// drives the output. The composition option adds logic on both paths.
fn build_fsm_block(g: &mut Generator, index: u64) -> Module {
    let mut m = Module {
        name: g.module_name(index),
        fsm_state_enum: g.cfg.fsm_state_enum,
        max_ast_instances: g.cfg.max_ast_instances.max(1),
        mux_arm_duplication_rate: g.cfg.mux_arm_duplication_rate.clamp(0.0, 1.0),
        operand_duplication_rate: g.cfg.operand_duplication_rate.clamp(0.0, 1.0),
        identity_mode: g.cfg.identity_mode,
        factorization_level: g.cfg.factorization_level,
        bisimulation_flop_merge: g.cfg.bisimulation_flop_merge,
        ..Module::default()
    };
    // Bounded, well-formed dimensions; all via g.rng (reproducible).
    let num_states: u32 = g.rng.gen_range(2..=6);
    let encoding = match g.rng.gen_range(0u8..3) {
        0 => FsmEncoding::Binary,
        1 => FsmEncoding::OneHot,
        _ => FsmEncoding::Gray,
    };
    let sel_width: u32 = g.rng.gen_range(1..=2);
    let ow_lo = g.cfg.min_width.max(2);
    let ow_hi = g.cfg.max_width.max(ow_lo);
    let out_width: u32 = g.rng.gen_range(ow_lo..=ow_hi);

    add_leaf_control_ports(&mut m, &g.cfg);
    m.inputs.push(Port {
        id: 2,
        name: "sel".into(),
        width: sel_width,
        dir: Direction::In,
    });
    let sel = m.nodes.len() as NodeId;
    m.nodes.push(Node::PrimaryInput {
        port: 2,
        width: sel_width,
    });
    m.outputs.push(Port {
        id: 3,
        name: "q".into(),
        width: out_width,
        dir: Direction::Out,
    });
    // Transition table by rule: every (state, sel) entry is in range
    // `0..num_states`; the rule fans the reachable states out so the
    // machine is not a trivial self-loop.
    let fanout = 1usize << sel_width;
    let transitions: Vec<Vec<u32>> = (0..num_states)
        .map(|s| {
            (0..fanout)
                .map(|j| (s + 1 + j as u32) % num_states)
                .collect()
        })
        .collect();
    // Distinct per-state Moore outputs, masked to out_width.
    let out_mask: u128 = if out_width >= 128 {
        u128::MAX
    } else {
        (1u128 << out_width) - 1
    };
    let outputs: Vec<u128> = (0..num_states)
        .map(|s| ((s as u128).wrapping_mul(0x9E37_79B1) ^ 0x5A5A) & out_mask)
        .collect();
    // CAPABILITY-BREADTH-EXPANSION.2b (decision 0024): optionally make this
    // FSM's output Mealy — a per-(state, sel_value) table decoded
    // combinationally over the current state AND the input-dependent `sel`
    // (the existing transition-select cone), mirroring `transitions`. The
    // state register stays Moore-clocked. Single opt-in roll; default-off
    // (`fsm_mealy_prob == 0.0`) draws nothing here ⇒ the Moore path stays
    // byte-identical. The table is a pure (state, sel_value) formula so the
    // output genuinely varies with the input (no extra RNG draw / no
    // stream perturbation beyond the one gating roll).
    let mealy_outputs: Option<Vec<Vec<u128>>> = if g.cfg.fsm_mealy_prob > 0.0
        && g.roll_knob(&mut m, KnobId::FsmMealyProb, g.cfg.fsm_mealy_prob)
    {
        Some(
            (0..num_states)
                .map(|s| {
                    (0..fanout)
                        .map(|j| {
                            ((s as u128).wrapping_mul(0x9E37_79B1)
                                ^ (j as u128).wrapping_mul(0x85EB_CA6B)
                                ^ 0x5A5A)
                                & out_mask
                        })
                        .collect()
                })
                .collect(),
        )
    } else {
        None
    };
    m.fsms.push(Fsm {
        id: 0,
        num_states,
        encoding,
        sel,
        sel_width,
        transitions,
        outputs,
        out_width,
        mealy_outputs,
    });
    let fo = m.nodes.len() as NodeId;
    m.nodes.push(Node::FsmOut {
        fsm: 0,
        width: out_width,
    });
    let output = if g.cfg.stateful_cone_prob > 0.0
        && g.roll_knob(&mut m, KnobId::StatefulConeProb, g.cfg.stateful_cone_prob)
    {
        m.fsms[0].sel = mix_motif_signal(&mut m, sel, "select_mix");
        mix_motif_signal(&mut m, fo, "output_mix")
    } else {
        fo
    };
    m.drives.push((3, output));
    m
}

/// Build one leaf module, then move any *pre-module* knob rolls into it.
///
/// `COVERAGE-STEERED-GENERATION.4b.1`: the motif-selection rolls below decide
/// **which builder to call**, so they happen before any `Module` exists and
/// land in `Generator::pending_knob_rolls`. This wrapper is the single drain
/// point — the inner function has four exits, and an attempt stranded on any
/// one of them would silently vanish from the coverage readout.
///
/// That is not hypothetical: the first cut of `.4b.1` drained only inside the
/// three *firing* branches, so a motif roll that came up **false** recorded an
/// attempt nobody ever saw. Measured, it turned `memory_prob`'s fire rate into
/// a constant `1.000` (only the modules where it fired reported at all) instead
/// of the true `8/30`. One drain, outside every branch, makes the omission
/// unconstructible.
pub(super) fn generate_leaf_module_with_interface_profile(
    g: &mut Generator,
    index: u64,
    interface_profile: Option<&ModuleInterfaceProfile>,
) -> Module {
    let mut m = build_leaf_module_dispatch(g, index, interface_profile);
    m.width_parameter_type = g.cfg.width_parameter_type;
    m.constant_literal_radix = g.cfg.constant_literal_radix;
    m.if_chain_qualifier = g.cfg.if_chain_qualifier;
    m.output_generate_form = g.cfg.output_generate_form;
    m.unbased_output_select = g.cfg.unbased_output_select;
    m.packed_union_output_drives = g.cfg.packed_union_output_drives;
    m.output_bits_width = g.cfg.output_bits_width;
    m.package_power_widths = g.cfg.package_power_widths;
    m.output_assignment_macros = g.cfg.output_assignment_macros;
    m.output_assignment_include = g.cfg.output_assignment_include;
    m.module_compilation_directives = g.cfg.module_compilation_directives;
    m.keep_gate_signal = g.cfg.keep_gate_signal;
    m.inline_genvar = g.cfg.inline_genvar;
    m.bare_generate = g.cfg.bare_generate;
    m.non_ansi_ports = g.cfg.non_ansi_ports;
    m.two_state_outputs = g.cfg.two_state_outputs;
    m.integer_output_type = g.cfg.integer_output_type;
    m.direct_packed_array_ports = g.cfg.direct_packed_array_ports;
    m.gate_primitives = g.cfg.gate_primitives;
    m.enum_case_outputs = g.cfg.enum_case_outputs;
    g.drain_pending_rolls(&mut m);
    m
}

fn build_leaf_module_dispatch(
    g: &mut Generator,
    index: u64,
    interface_profile: Option<&ModuleInterfaceProfile>,
) -> Module {
    // Phase 5 (PHASE-5-PARAMETERIZATION.2.2.2): rules-first
    // parameterizable lane. When the opt-in knob rolls true and this
    // is the free-standing single-module lane (no parent-demanded
    // interface profile), *construct* a width-homogeneous
    // combinational leaf by rule so the feature actually fires —
    // rather than generating a normal module and hoping it happens to
    // be width-homogeneous (inert + generate-then-filter). This is the
    // single opt-in roll; `param::annotate_parameterized` downstream
    // is non-rolling. Default-off (`prob == 0.0`) never enters here,
    // so emission stays byte-identical.
    if interface_profile.is_none()
        && g.cfg.width_parameterization_prob > 0.0
        && g.roll_knob_pending(
            KnobId::WidthParameterizationProb,
            g.cfg.width_parameterization_prob,
        )
    {
        let mut m = build_parameterizable_leaf(g, index);
        crate::ir::param::annotate_parameterized(&mut m, &g.cfg);
        return m;
    }

    // Phase 6 (PHASE-6-ADVANCED-MOTIFS.2.1b): rules-first
    // inferrable-memory lane. Mutually exclusive with the Phase 5
    // parameterization lane above (only reached when that did not
    // fire). Single opt-in roll; default-off (`memory_prob == 0.0`)
    // never enters here, so emission stays byte-identical.
    if interface_profile.is_none()
        && g.cfg.memory_prob > 0.0
        && g.roll_knob_pending(KnobId::MemoryProb, g.cfg.memory_prob)
    {
        return build_memory_leaf(g, index);
    }

    // Phase 6 (PHASE-6-ADVANCED-MOTIFS.3.2b): rules-first
    // generated-encoding FSM lane. Mutually exclusive with the Phase 5
    // parameterization and Phase 6 memory lanes above (only reached
    // when neither fired). Single opt-in roll; default-off
    // (`fsm_prob == 0.0`) never enters here, so emission stays
    // byte-identical.
    if interface_profile.is_none()
        && g.cfg.fsm_prob > 0.0
        && g.roll_knob_pending(KnobId::FsmProb, g.cfg.fsm_prob)
    {
        return build_fsm_block(g, index);
    }

    let planned_profile = interface_profile
        .cloned()
        .unwrap_or_else(|| sample_leaf_interface_profile(g));
    let n_in = planned_profile.data_input_widths.len();
    let n_out = planned_profile.output_widths.len();
    info!(
        n_in,
        n_out,
        strategy = ?g.cfg.construction_strategy,
        "🚀 build module"
    );

    let mut m = Module {
        name: g.module_name(index),
        max_ast_instances: g.cfg.max_ast_instances.max(1),
        mux_arm_duplication_rate: g.cfg.mux_arm_duplication_rate.clamp(0.0, 1.0),
        operand_duplication_rate: g.cfg.operand_duplication_rate.clamp(0.0, 1.0),
        identity_mode: g.cfg.identity_mode,
        factorization_level: g.cfg.factorization_level,
        bisimulation_flop_merge: g.cfg.bisimulation_flop_merge,
        planned_interface_profile: interface_profile.cloned(),
        ..Module::default()
    };

    // Reserve port ID 0 for the clock and 1 for reset. They are shared by every
    // flop in the module. Whether they appear in the emitted SV depends on
    // whether any flops are generated (decided post-hoc by the emitter).
    add_leaf_control_ports(&mut m, &g.cfg);

    // Primary data inputs: port ids 2..2+n_in.
    for (i, w) in planned_profile
        .data_input_widths
        .iter()
        .copied()
        .enumerate()
    {
        let port_id = (2 + i) as PortId;
        m.inputs.push(Port {
            id: port_id,
            name: format!("i_{}", i),
            width: w,
            dir: Direction::In,
        });
    }

    // Primary outputs: port ids start after all inputs.
    let out_id_base = 2 + n_in;
    for (i, w) in planned_profile.output_widths.iter().copied().enumerate() {
        let port_id = (out_id_base + i) as PortId;
        m.outputs.push(Port {
            id: port_id,
            name: format!("o_{}", i),
            width: w,
            dir: Direction::Out,
        });
    }

    // Only the data inputs enter the signal pool.
    let mut pool = SignalPool::new();
    let data_inputs: Vec<Port> = m.emitted_data_input_ports().cloned().collect();
    for p in &data_inputs {
        let node_id = m.nodes.len() as u32;
        m.nodes.push(Node::PrimaryInput {
            port: p.id,
            width: p.width,
        });
        pool.add(node_id, p.width, DepSet::from_port(p.id));
    }

    let mut worklist: FlopWorklist = Vec::new();

    // Build an output cone per primary output. The iteration order / the
    // overall scheduling is governed by `cfg.construction_strategy`:
    //
    // - `Sequential`: declaration order (0, 1, ..., n_out-1), depth-first.
    // - `Shuffled`: random permutation of output order, depth-first per cone.
    // - `Interleaved`: one global frame queue; cones grow in lockstep.
    //
    // Cones are recorded in `m.drives` in declaration order regardless —
    // this affects only which output's cone sees the richest pool at
    // leaf-selection time, not the SV emission order. See
    // `book/src/construction-strategies.md`.
    let per_output_drive: Vec<NodeId> = match g.cfg.construction_strategy {
        ConstructionStrategy::Sequential | ConstructionStrategy::Shuffled => {
            let build_order: Vec<usize> = match g.cfg.construction_strategy {
                ConstructionStrategy::Sequential => (0..m.outputs.len()).collect(),
                ConstructionStrategy::Shuffled => {
                    let mut idxs: Vec<usize> = (0..m.outputs.len()).collect();
                    idxs.shuffle(&mut g.rng);
                    idxs
                }
                _ => unreachable!(),
            };
            let mut slots: Vec<Option<NodeId>> = vec![None; m.outputs.len()];
            for idx in build_order {
                let out = m.outputs[idx].clone();
                let cone_root = cone::build_cone_with_retry(
                    g,
                    &mut m,
                    &mut pool,
                    &mut worklist,
                    out.width,
                    None,
                );
                slots[idx] = Some(cone_root);
            }
            slots.into_iter().map(|s| s.expect("drive root")).collect()
        }
        ConstructionStrategy::Interleaved | ConstructionStrategy::GraphFirst => {
            // GraphFirst routes to Interleaved — the original speculative
            // pool-growth implementation produced Rule-18-violating
            // orphan gates and has been retired. The `GraphFirst` CLI /
            // config value is kept as a silent alias for backward compat.
            cone::build_outputs_interleaved(g, &mut m, &mut pool, &mut worklist)
        }
    };

    for (idx, root) in per_output_drive.into_iter().enumerate() {
        m.drives.push((m.outputs[idx].id, root));
    }

    // Drain the flop worklist: each pending flop's D-cone is built with
    // the same recursion, possibly enqueuing more flops.
    debug!(
        pending_flops = worklist.len(),
        "drain flop worklist (recursive path)"
    );
    cone::drain_flop_worklist(g, &mut m, &mut pool, &mut worklist);

    finalize_generated_module(g, &mut m, &mut pool, None);
    omit_unused_flop_reset(&mut m, &g.cfg);
    m
}

/// Settle the control interface after flop construction. The caller has
/// ruled out memory, FSM and child interfaces that still declare a reset.
pub(super) fn omit_unused_flop_reset(module: &mut Module, config: &Config) {
    if config.flop_resetless_prob == 0.0
        || module
            .flops
            .iter()
            .any(|flop| flop.reset_kind != ResetKind::None)
    {
        return;
    }
    if let Some(reset) = module.reset.take() {
        module.inputs.retain(|port| port.id != reset);
        module.active_high_reset_ports.remove(&reset);
    }
}

pub(super) fn sample_leaf_interface_profile(g: &mut Generator) -> ModuleInterfaceProfile {
    let n_in = g.rng.gen_range(g.cfg.min_inputs..=g.cfg.max_inputs) as usize;
    let n_out = g.rng.gen_range(g.cfg.min_outputs..=g.cfg.max_outputs) as usize;
    ModuleInterfaceProfile {
        data_input_widths: (0..n_in)
            .map(|_| g.rng.gen_range(g.cfg.min_width..=g.cfg.max_width))
            .collect(),
        output_widths: (0..n_out)
            .map(|_| g.rng.gen_range(g.cfg.min_width..=g.cfg.max_width))
            .collect(),
    }
}

pub(super) fn finalize_generated_module(
    g: &mut Generator,
    m: &mut Module,
    pool: &mut SignalPool,
    decision_fallback_pool: Option<&SignalPool>,
) {
    // Stage counts for the Rule-18 audit (`RULE-18-COMPACTION.1`): what construction
    // handed over, before any cleanup pass runs. Read-only, so no RNG and no output moves.
    let orphans_at_entry = count_orphan_gates(m);
    let gates_at_entry = count_gates(m);

    // Flop-mux operand NodeIds are construction-time metadata only:
    // once D has been assembled, emission and validation care about
    // `flop.d` and its enable, not the intermediate select/data leaves that happened
    // to build it. Keep the variant shape for metrics/debugging, but
    // discard those operand references before liveness/compaction so
    // metadata-only cones do not survive into emitted SV.
    summarize_flop_mux_metadata(m);
    #[cfg(test)]
    g.check_module_ir("completed module construction", m);

    // Downstream-clean proof pass: revisit already-built cones using
    // the current graph so exact constants and constant-selector muxes
    // do not survive purely because the proof became visible late.
    crate::ir::compact::fold_proven_gates(m);
    #[cfg(test)]
    g.check_module_ir("initial exact fold", m);
    crate::ir::compact::flatten_posthoc_associative_gates(m);
    #[cfg(test)]
    g.check_module_ir("initial associative flattening", m);
    crate::ir::compact::fold_mixed_associative_constants(m);
    #[cfg(test)]
    g.check_module_ir("initial mixed constant fold", m);

    // Bounded semantic gate-sharing pass: once every output and flop D
    // cone exists, `identity_mode = node-id` at the live `EGraph`
    // fragment can collapse small-support combinational cones that are
    // proven functionally equal over the same canonical leaf
    // endpoints. Construction strategy is irrelevant here: this is a
    // post-construction identity pass, not a builder.
    let semantic_gates_merged = crate::ir::compact::merge_equivalent_gates(m);
    m.semantic_gates_merged = semantic_gates_merged;
    #[cfg(test)]
    g.check_module_ir("gate sharing", m);
    crate::ir::compact::flatten_posthoc_associative_gates(m);
    #[cfg(test)]
    g.check_module_ir("associative flattening after gate sharing", m);
    crate::ir::compact::fold_mixed_associative_constants(m);
    #[cfg(test)]
    g.check_module_ir("mixed constant fold after gate sharing", m);

    // Endpoint-preserving sequential sharing pass: once every flop has
    // a concrete D-cone, `identity_mode = node-id` can conservatively
    // merge duplicate state elements whose emitted semantics are the
    // same over the same canonical leaf variables. Today that proof is
    // the same bounded subset as the live `EGraph` fragment:
    // normalized structural proof first, plus a bounded semantic check
    // for small-support cones. Duplicates become dead Q nodes that the
    // compaction pass below removes.
    let flops_merged = crate::ir::compact::merge_equivalent_flops(m);
    m.flops_merged = flops_merged;

    // Opt-in bounded bisimulation flop-merge pass (`IDENTITY-DEEPENING`,
    // decision `0007`). Runs AFTER the exact `merge_equivalent_flops`
    // (so exact signature classes are already collapsed) and BEFORE the
    // FSM merge + compaction. Default-off / byte-identical: it fires only
    // when `bisimulation_flop_merge` is enabled under node-id / e-graph,
    // and proves flops sequentially equivalent up to a state
    // correspondence (e.g. mutually-recursive registers) that the exact
    // self-hold rule cannot. Extra duplicates become dead Q nodes the
    // compaction pass below removes.
    let bisimulation_flops_merged = crate::ir::compact::merge_bisimilar_flops(m);
    m.bisimulation_flops_merged = bisimulation_flops_merged;

    // Deterministic FSM state-sharing pass: generated FSMs reset to
    // state 0 and carry explicit transition/output tables, so under
    // `identity_mode = node-id` duplicate FSM blocks with the same
    // selector proof can safely collapse to one state block. Memories
    // stay opaque because their contents are not reset-defined.
    let fsms_merged = crate::ir::compact::merge_equivalent_fsms(m);
    m.fsms_merged = fsms_merged;

    // Sharing/remap can expose new exact cones, so rerun the
    // downstream-clean proof pass once on the settled graph.
    crate::ir::compact::fold_proven_gates(m);
    crate::ir::compact::flatten_posthoc_associative_gates(m);
    crate::ir::compact::fold_mixed_associative_constants(m);
    if crate::ir::compact::fold_equal_literal_muxes(m) > 0 {
        // A newly literal mux can make its consumers provably constant.
        // Normalize any remaps before checking the output roots.
        crate::ir::compact::fold_proven_gates(m);
        crate::ir::compact::flatten_posthoc_associative_gates(m);
        crate::ir::compact::fold_mixed_associative_constants(m);
    }

    let mut flop_facts = crate::ir::known_bits::flop_facts(m);
    if crate::ir::compact::fold_post_reset_overshifts(m, &flop_facts) > 0 {
        // A newly literal shift can expose another constant cone. Refresh the
        // invariants before checking the final output roots.
        crate::ir::compact::fold_proven_gates(m);
        flop_facts = crate::ir::known_bits::flop_facts(m);
    }

    // One-hop orphans about to reach the sweep. Construction does not hand
    // over a module free of them: the rewrite layers run on operands already
    // built and account for most (decision `0129`). This is measurement, so
    // nothing here warns; `scripts/orphan_sweep_census.py` reads it.
    let orphans_before_compact = count_orphan_gates(m);

    // Output roots must remain functions of primary inputs and/or leaf
    // endpoints rather than collapsing to trivial constants after the
    // late proof-cleanup passes.
    let repaired_constant_drives = repair_constant_output_roots(g, m, pool, &flop_facts);

    // Structured-gate decision operands must likewise remain non-constant after
    // the same late proof-cleanup passes, or the emitter statically folds the
    // gate and its losing arms stay declared, driven and read by nobody.
    // Default-off; the sibling above is default-on.
    let (repaired_decision_operands, skipped_decision_operands) =
        repair_static_fold_decision_operands(g, m, pool, decision_fallback_pool);

    // Parent-planned exact data interfaces are load-bearing in Phase 4:
    // if a profiled input would otherwise shrink or prune away, make it
    // genuinely live at full width by threading a reduction of that
    // full-width input into an output cone before compaction.
    let repaired_profiled_inputs = repair_profiled_input_coverage(m, pool);

    // NodeId compaction pass: remove any nodes that are unreachable
    // from roots (drives, flop fields). Idempotent. It lets construction-
    // time rewrites (e.g. the `Not(Not(x)) → x` peephole) orphan intermediate
    // gates safely, and it removes 15 % to 19 % of gates at default knobs
    // (decision `0129`), so it is not a rare safety net. It is dead-code
    // elimination rather than a validity repair: output stays valid without
    // it. The count is surfaced via `Metrics::nodes_compacted`.
    let gates_before_compact = count_gates(m);
    let flops_before_compact = m.flops.len();
    let compacted = crate::ir::compact::compact_node_ids(m);
    m.nodes_compacted = compacted;
    // The state merges redirect consumers and leave unreachable state nodes
    // for compaction. Check the complete IR once those nodes are gone.
    #[cfg(test)]
    g.check_module_ir("state sharing and compaction", m);

    // Post-compaction safety net. Should always be 0 — if compaction
    // leaves an orphan, it's a BFS or holder-enumeration bug in
    // `compact_node_ids`. It audits the sweep and says nothing about what
    // construction produced. Keep the warning (not an assertion) so a
    // release build degrades gracefully.
    let orphans = count_orphan_gates(m);
    let gates_after_compact = count_gates(m);
    if orphans > 0 {
        tracing::warn!(
            orphans,
            compacted,
            orphans_before_compact,
            "⚠️ module has orphan gates after compaction — compact_node_ids bug, please report"
        );
    }

    shrink_primary_inputs_to_live_width(m);
    prune_unused_input_ports(m);
    let enforced_profiled_interface = enforce_planned_interface_profile(m, pool);
    #[cfg(test)]
    g.check_module_ir("final module ports", m);

    info!(
        module = %m.name,
        nodes = m.nodes.len(),
        flops = m.flops.len(),
        semantic_gates_merged,
        flops_merged,
        fsms_merged,
        drives = m.drives.len(),
        orphans,
        compacted,
        orphans_at_entry,
        orphans_before_compact,
        gates_at_entry,
        gates_before_compact,
        gates_after_compact,
        flops_before_compact,
        repaired_constant_drives,
        repaired_decision_operands,
        skipped_decision_operands,
        repaired_profiled_inputs,
        enforced_profiled_interface,
        "✅ module finalized"
    );
}

/// Flop-mux operand NodeIds are only needed while D is being assembled.
/// After that, keep the variant shape but clear the operand lists so
/// later liveness reasoning matches the emitted hardware rather than
/// construction-time bookkeeping.
fn summarize_flop_mux_metadata(m: &mut Module) {
    use crate::ir::FlopMux;

    for flop in &mut m.flops {
        match &mut flop.mux {
            FlopMux::None => {}
            FlopMux::OneHot(arms) => arms.clear(),
            FlopMux::Encoded { sel, data } => {
                *sel = flop.q;
                data.clear();
            }
        }
    }
}

/// Replace any output drive root that has collapsed to a dependency-free node with
/// a dep-bearing terminal, so no module output is emitted as `assign o_N = <literal>`.
///
/// **The result is asserted, and the assertion is live in release builds.** This is
/// option (vi) of decision `0125` — the floor under the treatment, not the treatment.
/// The picker below now decides admissibility from the node
/// ([`cone::is_dep_bearing_source`]), so a `Node::Constant` coming back out of it
/// means that predicate has been re-broken — and the only alternative to failing
/// loudly is to install the very thing this function exists to remove, which is what
/// happened silently on 2 of 513 output ports for the whole life of the shipped
/// repair (`POOL-INDEX-STALENESS.1`).
///
/// `debug_assert!` was rejected rather than overlooked: every census, gate and
/// corpus run builds `--release`, so the floor would be absent in exactly the regime
/// where the defect was measured. A hard abort is also the stance this helper
/// already takes one call deep — `pick_terminal_dep_bearing` panics in release on
/// the sibling *precondition* — and it is the stance `README.md`'s second principle
/// takes on the class: an artifact that violates a by-construction guarantee is a
/// generator bug, not an output.
fn repair_constant_output_roots(
    g: &mut Generator,
    m: &mut Module,
    pool: &mut SignalPool,
    facts: &crate::ir::known_bits::FlopFacts,
) -> u32 {
    let repairs: Vec<(usize, u32)> = m
        .drives
        .iter()
        .enumerate()
        .filter(|(_, (_, root))| output_root_has_empty_deps(m, *root, facts))
        .map(|(idx, (port, _root))| {
            let width = m
                .outputs
                .iter()
                .find(|out| out.id == *port)
                .expect("drive port must exist in outputs")
                .width;
            (idx, width)
        })
        .collect();

    for (idx, width) in &repairs {
        let port = m.drives[*idx].0;
        let name = &m
            .outputs
            .iter()
            .find(|out| out.id == port)
            .expect("drive port must exist in outputs")
            .name;
        // `literal` is a root that folded to a literal, which this repair has always caught.
        // Otherwise the proof came from `known_bits`, and the two need telling apart to check it.
        let literal = matches!(m.nodes[m.drives[*idx].1 as usize], Node::Constant { .. });
        tracing::debug!(
            module = %m.name,
            output = %name,
            literal,
            "output root holds one value, replacing it"
        );
        // The pool's filter reads dependencies, and a constant gate can have them, so what it
        // hands back gets the same question as the root it replaces. The first pick stands
        // when it is fine, which leaves every other module's random stream where it was.
        let mut replacement = cone::pick_terminal_dep_bearing(g, m, pool, *width, None);
        if crate::ir::known_bits::is_constant(m, replacement, facts) {
            let live = |module: &Module, node: NodeId| {
                !crate::ir::known_bits::is_constant(module, node, facts)
            };
            if let Some(found) = cone::pick_terminal_dep_bearing_where(g, m, pool, *width, live) {
                replacement = found;
            }
        }
        if crate::ir::compact::sampled_output_changes(m, replacement) == Some(false) {
            // A direct data input can take both binary values. Keep the RNG
            // stream from the original pick and use its low bits or replicate
            // it through the ordinary width adapter.
            if let Some(input) = pool
                .iter()
                .filter(|entry| {
                    matches!(
                        m.nodes[entry.node as usize],
                        Node::PrimaryInput { port, .. }
                            if !m.is_declared_clock_port(port)
                                && !m.declared_reset_ports().any(|reset| reset == port)
                    )
                })
                .max_by_key(|entry| (entry.width == *width, entry.width))
                .cloned()
            {
                replacement =
                    cone::make_width_adapter(m, pool, input.node, input.width, input.deps, *width);
            }
        }
        assert!(
            !matches!(m.nodes[replacement as usize], Node::Constant { .. }),
            "repair_constant_output_roots: the dep-bearing picker returned a \
             Node::Constant for a {width}-bit output root — the admissibility \
             predicate has been re-broken (POOL-INDEX-STALENESS, decision 0125)"
        );
        m.drives[*idx].1 = replacement;
    }

    repairs.len() as u32
}

/// Re-establish `dynamic_decision_operand_prob`'s guarantee where the cleanup
/// passes above undo it (`UNUSED-BITS-OF-SIGNAL.4a1a1`, decision `0124`).
///
/// `gen::cone::motifs::dynamic_decision_operand` removes a `Node::Constant`
/// decision operand **at the builders**. `fold_proven_gates` puts one back by
/// rewriting a provably-exact gate into a `Node::Constant` in place, and
/// `merge_equivalent_gates` by remapping a gate onto an existing constant with the
/// same proof — each individually sufficient (`0122` §(D)). Both are downstream of
/// any construction-time guard by design: their whole purpose is the proof that
/// *"became visible late"*.
///
/// This is the **same act at the second point where the condition can arise**: the
/// emitter's own predicate (operand 0 is a `Node::Constant`, matching
/// `emit::sv::resolve_static_structured_gate`) and the same dep-bearing terminal
/// as a replacement. One mechanism, two call sites.
///
/// **It is α, not β** (`book/src/by-construction.md`): nothing built is discarded.
/// The losing arms were dead in the emitted *text*, and after the substitution
/// every one of them is referenced by a real `case` / `casez` / `for` block — the
/// emitted logic goes up, which is the opposite of a tree-shake. No liveness set is
/// computed; the test is one node and one variant check, exactly as at the builders.
///
/// Three properties are load-bearing:
///
/// 1. **The `> 0.0` guard comes first**, so at the default this function draws
///    nothing from the RNG and touches no node ⇒ DUT output is byte-identical
///    (`.4a1`'s `aggregate_array_prob` idiom, and the reason `tests/snapshots.rs`
///    is untouched by the landing commit).
/// 2. **Selection goes through the post-construction picker**, which rejects
///    constants and prefers a leaf endpoint. When no eligible leaf has the width,
///    [`cone::pick_existing_source_below_gate`] checks earlier nodes and their
///    fan-in. Hierarchical parents can then try their full construction pool.
///    This gives selectors access to local signals while output-root repair keeps
///    its child-dependent pool.
/// 3. **The repaired gate's `DepSet` is recomputed**, because `intern_gate`
///    supplies it once and swapping an operand afterwards leaves it stale.
///    The repair refreshes the changed gate directly, like the cleanup passes
///    above. Its readers keep their recorded sets.
///
/// The displaced `Node::Constant` is not a `Node::Gate`, so it can strand no orphan
/// gate; if nothing else reads it, `compact_node_ids` below removes it.
///
/// Returns `(substituted, skipped)`. A skip leaves a statically folded gate
/// because the available pools have no admissible source of its selector width.
fn repair_static_fold_decision_operands(
    g: &mut Generator,
    m: &mut Module,
    pool: &SignalPool,
    fallback_pool: Option<&SignalPool>,
) -> (u32, u32) {
    if g.cfg.dynamic_decision_operand_prob <= 0.0 {
        return (0, 0);
    }

    // Collect first: the scan borrows `m.nodes` twice (the gate and its operand).
    let candidates: Vec<(NodeId, u32)> = (0..m.nodes.len() as NodeId)
        .filter_map(|node_id| {
            let Node::Gate { op, operands, .. } = &m.nodes[node_id as usize] else {
                return None;
            };
            if !matches!(
                op,
                GateOp::CaseMux | GateOp::CasezMux | GateOp::ForFold { .. }
            ) {
                return None;
            }
            let decision = *operands.first()?;
            matches!(m.nodes[decision as usize], Node::Constant { .. })
                .then(|| (node_id, m.nodes[decision as usize].width()))
        })
        .collect();

    let (mut repaired, mut skipped) = (0u32, 0u32);
    for (node_id, operand_width) in candidates {
        if !g.roll_knob(
            m,
            KnobId::DynamicDecisionOperandProb,
            g.cfg.dynamic_decision_operand_prob,
        ) {
            continue;
        }
        let replacement =
            cone::pick_terminal_dep_bearing_post_construction(g, m, pool, operand_width, node_id)
                .or_else(|| {
                    cone::pick_existing_source_below_gate(g, m, pool, operand_width, node_id)
                })
                .or_else(|| {
                    cone::pick_existing_source_below_gate(
                        g,
                        m,
                        fallback_pool?,
                        operand_width,
                        node_id,
                    )
                });
        let Some(replacement) = replacement else {
            skipped += 1;
            continue;
        };
        let Node::Gate { operands, .. } = &mut m.nodes[node_id as usize] else {
            unreachable!("candidate ids were filtered to Node::Gate");
        };
        operands[0] = replacement;
        let refreshed: Vec<NodeId> = operands.clone();
        let deps_vec: Vec<DepSet> = refreshed.iter().map(|id| cone::node_deps(m, *id)).collect();
        let deps = DepSet::union(&deps_vec.iter().collect::<Vec<_>>());
        if let Node::Gate { deps: slot, .. } = &mut m.nodes[node_id as usize] {
            *slot = deps;
        }
        repaired += 1;
    }
    (repaired, skipped)
}

fn output_root_has_empty_deps(
    m: &Module,
    root: NodeId,
    facts: &crate::ir::known_bits::FlopFacts,
) -> bool {
    match &m.nodes[root as usize] {
        Node::FlopQ { .. } => crate::ir::known_bits::is_constant(m, root, facts),
        Node::PrimaryInput { .. }
        | Node::MemRead { .. }
        | Node::FsmOut { .. }
        | Node::InstanceOutput { .. } => false,
        Node::Constant { .. } => true,
        // A gate's `DepSet` counts operands, and an arm it can never select or a bit a
        // mask clears is still an operand. A `CaseMux` with a constant selector and a
        // literal arm prints as `assign case_mux_0 = 28'hbbd81a3;`, and
        // `add & 8'h84 & add` sliced at bits 6 to 3 and reduced is always 0. Both are what
        // Rule 9 exists to prevent, and both have dependencies. `fold_proven_gates` has a
        // rule for a constant-selector `Mux` and none for these, and its prover's cost
        // bound counts the dead arms' leaves.
        Node::Gate { deps, .. } => {
            deps.is_empty() || crate::ir::known_bits::is_constant(m, root, facts)
        }
    }
}

/// Shrink each surviving primary data input down to the highest bit
/// that any live consumer actually touches. This trims warnings like
/// "bits of signal are not used" on ports that only ever feed low-bit
/// slices. The analysis is conservative: any non-Slice consumer
/// demands the full current width.
fn compute_required_primary_input_widths(m: &Module) -> std::collections::HashMap<PortId, u32> {
    use std::collections::HashMap;

    let mut required: HashMap<PortId, u32> = HashMap::new();
    let mut note_use = |port: PortId, width: u32| {
        required
            .entry(port)
            .and_modify(|w| *w = (*w).max(width))
            .or_insert(width);
    };

    for node in &m.nodes {
        if let Node::Gate { op, operands, .. } = node {
            for (operand_idx, operand) in operands.iter().enumerate() {
                let Node::PrimaryInput { port, width } = &m.nodes[*operand as usize] else {
                    continue;
                };
                let needed = op.primary_input_bits_used(operand_idx, *width);
                note_use(*port, needed);
            }
        }
    }

    for (_, root) in &m.drives {
        if let Node::PrimaryInput { port, width } = &m.nodes[*root as usize] {
            note_use(*port, *width);
        }
    }
    for instance in &m.instances {
        for (_, node_id) in &instance.inputs {
            if let Node::PrimaryInput { port, width } = &m.nodes[*node_id as usize] {
                note_use(*port, *width);
            }
        }
    }
    for flop in &m.flops {
        for node in flop.update_inputs() {
            if let Node::PrimaryInput { port, width } = &m.nodes[node as usize] {
                note_use(*port, *width);
            }
        }
    }

    required
}

fn shrink_primary_inputs_to_live_width(m: &mut Module) {
    let required = compute_required_primary_input_widths(m);

    for node in &mut m.nodes {
        if let Node::PrimaryInput { port, width } = node {
            if let Some(new_width) = required.get(port).copied() {
                *width = new_width;
            }
        }
    }
    for input in &mut m.inputs {
        let is_clock = m.clock == Some(input.id);
        let is_reset = m.reset == Some(input.id);
        if is_clock || is_reset {
            continue;
        }
        if let Some(new_width) = required.get(&input.id).copied() {
            input.width = new_width;
        }
    }
}

/// Drop primary data-input ports that no surviving node references.
/// Clock/reset stay declared unconditionally; the emitter already hides
/// them when the module contains no flops.
fn prune_unused_input_ports(m: &mut Module) {
    use std::collections::BTreeSet;

    let live_ports: BTreeSet<_> = m
        .nodes
        .iter()
        .filter_map(|node| match node {
            Node::PrimaryInput { port, .. } => Some(*port),
            _ => None,
        })
        .collect();

    m.inputs.retain(|p| {
        let is_clock = m.clock == Some(p.id);
        let is_reset = m.reset == Some(p.id);
        is_clock || is_reset || live_ports.contains(&p.id)
    });
}

fn repair_profiled_input_coverage(m: &mut Module, pool: &mut SignalPool) -> u32 {
    if m.planned_interface_profile.is_none() || m.drives.is_empty() {
        return 0;
    }

    let required = compute_required_primary_input_widths(m);
    let primary_inputs = m
        .nodes
        .iter()
        .enumerate()
        .filter_map(|(idx, node)| match node {
            Node::PrimaryInput { port, width } => Some((*port, (idx as NodeId, *width))),
            _ => None,
        })
        .collect::<std::collections::HashMap<_, _>>();
    let profiled_ports: Vec<_> = m
        .inputs
        .iter()
        .filter(|input| m.clock != Some(input.id) && m.reset != Some(input.id))
        .map(|input| (input.id, input.width))
        .collect();

    let mut repairs = 0;
    for (repair_idx, (port_id, width)) in profiled_ports.into_iter().enumerate() {
        if required.get(&port_id).copied().unwrap_or(0) >= width {
            continue;
        }

        let Some((src_node, _)) = primary_inputs.get(&port_id).copied() else {
            continue;
        };
        thread_profiled_input_into_output(m, pool, repair_idx, port_id, src_node);
        repairs += 1;
    }

    repairs
}

fn enforce_planned_interface_profile(m: &mut Module, pool: &mut SignalPool) -> u32 {
    let Some(profile) = m.planned_interface_profile.clone() else {
        return 0;
    };
    if m.drives.is_empty() {
        return 0;
    }

    let mut repairs = 0;
    let control_inputs = m
        .inputs
        .iter()
        .take_while(|input| m.clock == Some(input.id) || m.reset == Some(input.id))
        .count();

    for (idx, expected_width) in profile.data_input_widths.iter().copied().enumerate() {
        let expected_name = format!("i_{}", idx);
        let port_id = if let Some(existing_port) = m
            .inputs
            .iter()
            .find(|input| {
                m.clock != Some(input.id)
                    && m.reset != Some(input.id)
                    && input.name == expected_name
            })
            .map(|input| input.id)
        {
            let port = m
                .inputs
                .iter_mut()
                .find(|input| input.id == existing_port)
                .expect("existing profiled data port must still be present");
            if port.width != expected_width {
                port.width = expected_width;
                repairs += 1;
            }
            port.name = expected_name.clone();
            existing_port
        } else {
            let new_port_id = m
                .inputs
                .iter()
                .chain(m.outputs.iter())
                .map(|port| port.id)
                .max()
                .map_or(0, |max_id| max_id + 1);
            m.inputs.insert(
                control_inputs + idx,
                Port {
                    id: new_port_id,
                    name: expected_name,
                    width: expected_width,
                    dir: Direction::In,
                },
            );
            repairs += 1;
            new_port_id
        };

        let src_node = if let Some((node_id, _)) =
            m.nodes
                .iter_mut()
                .enumerate()
                .find_map(|(node_id, node)| match node {
                    Node::PrimaryInput { port, width } if *port == port_id => {
                        if *width != expected_width {
                            *width = expected_width;
                        }
                        Some((node_id as NodeId, *width))
                    }
                    _ => None,
                }) {
            node_id
        } else {
            let node_id = m.nodes.len() as NodeId;
            m.nodes.push(Node::PrimaryInput {
                port: port_id,
                width: expected_width,
            });
            repairs += 1;
            node_id
        };

        if compute_required_primary_input_widths(m)
            .get(&port_id)
            .copied()
            .unwrap_or(0)
            < expected_width
        {
            thread_profiled_input_into_output(m, pool, idx, port_id, src_node);
            repairs += 1;
        }
    }

    let mut control_ports = Vec::new();
    let mut data_ports = Vec::new();
    for input in std::mem::take(&mut m.inputs) {
        if m.clock == Some(input.id) || m.reset == Some(input.id) {
            control_ports.push(input);
        } else {
            data_ports.push(input);
        }
    }
    data_ports.sort_by_key(|input| {
        input
            .name
            .strip_prefix("i_")
            .and_then(|slot| slot.parse::<usize>().ok())
            .unwrap_or(usize::MAX)
    });
    control_ports.extend(data_ports);
    m.inputs = control_ports;

    repairs
}

fn thread_profiled_input_into_output(
    m: &mut Module,
    pool: &mut SignalPool,
    repair_idx: usize,
    port_id: PortId,
    src_node: NodeId,
) {
    let src_deps = DepSet::from_port(port_id);
    let (reduced, is_new) = m.intern_gate(GateOp::RedXor, vec![src_node], 1, src_deps.clone());
    if is_new {
        pool.add(reduced, 1, src_deps);
    }

    let drive_idx = repair_idx % m.drives.len();
    let (out_port, root) = m.drives[drive_idx];
    let out_width = m
        .outputs
        .iter()
        .find(|output| output.id == out_port)
        .expect("drive output must exist")
        .width;
    let reduced_deps = cone::node_deps(m, reduced);
    let widened = cone::make_width_adapter(m, pool, reduced, 1, reduced_deps, out_width);
    let deps = DepSet::union(&[&cone::node_deps(m, root), &cone::node_deps(m, widened)]);
    let (mixed, is_new) = m.intern_gate(GateOp::Xor, vec![root, widened], out_width, deps.clone());
    if is_new {
        pool.add(mixed, out_width, deps);
    }
    m.drives[drive_idx].1 = mixed;
}

/// Count gate nodes with no consumer among gate operands, stateful input
/// bindings, instance bindings or output drives. Used as a Rule-18 audit
/// at the end of leaf generation.
fn count_orphan_gates(m: &Module) -> usize {
    use crate::ir::Node;

    let mut used = vec![false; m.nodes.len()];
    for node in &m.nodes {
        if let Node::Gate { operands, .. } = node {
            for &op in operands {
                used[op as usize] = true;
            }
        }
    }
    for f in &m.flops {
        for node in f.update_inputs() {
            used[node as usize] = true;
        }
    }
    for node in m.memory_and_fsm_inputs() {
        used[node as usize] = true;
    }
    for (_, root) in &m.drives {
        used[*root as usize] = true;
    }
    for instance in &m.instances {
        for (_, node_id) in &instance.inputs {
            used[*node_id as usize] = true;
        }
    }
    m.nodes
        .iter()
        .enumerate()
        .filter(|(i, n)| matches!(n, Node::Gate { .. }) && !used[*i])
        .count()
}

/// Count `Node::Gate` entries, for the Rule-18 stage counts in the finalization trace line.
fn count_gates(m: &Module) -> usize {
    m.nodes
        .iter()
        .filter(|n| matches!(n, crate::ir::Node::Gate { .. }))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Instance, InstanceRole};
    use crate::Config;

    #[test]
    fn generated_module_propagates_literals_exposed_by_mux_cleanup() {
        let mut module = Generator::new(Config {
            seed: 95,
            ..Config::default()
        })
        .generate_module();
        crate::ir::validate::validate(&module).unwrap();
        // The equal-arm mux fold exposes a zero replication and an AND
        // that reads it. Both must fold during normal finalization.
        assert_eq!(crate::ir::compact::fold_proven_gates(&mut module), 0);
    }

    #[test]
    fn generated_module_bounded_cleanup_uses_live_input_bits() {
        let mut module = Generator::new(Config {
            seed: 131,
            ..Config::default()
        })
        .generate_module();
        crate::ir::validate::validate(&module).unwrap();
        assert_eq!(crate::ir::compact::fold_proven_gates(&mut module), 0);
    }

    #[test]
    fn synchronous_reset_probability_selects_generated_flops() {
        for (probability, kind, event) in [
            (0.0, ResetKind::Async, "posedge clk or negedge rst_n"),
            (1.0, ResetKind::Sync, "posedge clk"),
        ] {
            let module = Generator::new(Config {
                seed: 44,
                flop_prob: 1.0,
                max_flops_per_module: 4,
                max_depth: 4,
                flop_sync_reset_prob: probability,
                ..Config::default()
            })
            .generate_module();

            assert!(!module.flops.is_empty());
            assert!(module.flops.iter().all(|flop| flop.reset_kind == kind));
            let sv = crate::emit::sv::to_sv(&module);
            assert!(sv.contains(&format!("always_ff @({event})")));
            assert!(sv.contains("if (!rst_n) begin"));
        }
    }

    #[test]
    fn resetless_selection_takes_precedence_and_omits_the_reset() {
        let module = Generator::new(Config {
            seed: 44,
            flop_prob: 1.0,
            max_flops_per_module: 4,
            max_depth: 4,
            flop_resetless_prob: 1.0,
            flop_sync_reset_prob: 1.0,
            active_high_reset: true,
            falling_edge_clock: true,
            ..Config::default()
        })
        .generate_module();
        crate::ir::validate::validate(&module).unwrap();
        assert!(!module.flops.is_empty());
        assert!(module
            .flops
            .iter()
            .all(|flop| flop.reset_kind == ResetKind::None));
        assert!(module.reset.is_none());
        assert!(module.active_high_reset_ports.is_empty());
        let sv = crate::emit::sv::to_sv(&module);
        assert!(sv.contains("always_ff @(negedge clk_n)"));
        assert!(!sv.contains("rst"));
    }

    #[test]
    fn generated_flop_enables_use_primary_data_inputs() {
        for width in [1, 4] {
            let module = Generator::new(Config {
                seed: 44,
                min_inputs: 2,
                max_inputs: 2,
                min_width: width,
                max_width: width,
                flop_prob: 1.0,
                max_flops_per_module: 4,
                max_depth: 4,
                flop_enable_prob: 1.0,
                flop_resetless_prob: 1.0,
                falling_edge_clock: true,
                ..Config::default()
            })
            .generate_module();
            crate::ir::validate::validate(&module).unwrap();
            assert!(!module.flops.is_empty());
            for flop in &module.flops {
                let enable = flop.enable.expect("every ordinary flop has an enable");
                let node = &module.nodes[enable as usize];
                assert_eq!(node.width(), 1);
                let source = match node {
                    Node::Gate {
                        op: GateOp::Slice { hi: 0, lo: 0 },
                        operands,
                        ..
                    } if width == 4 => &module.nodes[operands[0] as usize],
                    source => source,
                };
                let Node::PrimaryInput { port, .. } = source else {
                    panic!("expected a primary data input, got {source:?}");
                };
                assert!(module
                    .emitted_data_input_ports()
                    .any(|input| input.id == *port));
            }
        }
    }

    #[test]
    fn parent_decision_repair_uses_local_fallback_and_rejects_child_feedback() {
        let input = 0;
        let literal = 1;
        let child_output = 2;
        let receiver = 3;
        let instance = 0;
        let mut m = Module {
            nodes: vec![
                Node::PrimaryInput { port: 0, width: 2 },
                Node::Constant { width: 2, value: 0 },
                Node::InstanceOutput {
                    instance,
                    port: 1,
                    width: 2,
                },
                Node::Gate {
                    op: GateOp::CaseMux,
                    operands: vec![literal, input, literal],
                    width: 2,
                    deps: DepSet::from_port(0),
                },
            ],
            instances: vec![Instance {
                id: instance,
                name: "u".into(),
                module: "child".into(),
                role: InstanceRole::PlannedChild,
                inputs: vec![(0, receiver)],
                param_bindings: vec![],
            }],
            ..Module::default()
        };
        let mut g = Generator::new(crate::Config {
            dynamic_decision_operand_prob: 1.0,
            ..Default::default()
        });
        let mut preferred = SignalPool::new();
        preferred.add(
            child_output,
            2,
            DepSet::from_instance_output_virtual(instance, 1),
        );
        let mut full = preferred.clone();
        full.add(input, 2, DepSet::from_port(0));

        assert_eq!(
            repair_static_fold_decision_operands(&mut g, &mut m, &preferred, None),
            (0, 1),
            "selecting the child output would feed the receiver back into itself"
        );
        assert_eq!(
            repair_static_fold_decision_operands(&mut g, &mut m, &preferred, Some(&full)),
            (1, 0)
        );
        let Node::Gate { operands, .. } = &mut m.nodes[receiver as usize] else {
            panic!("expected a structured gate");
        };
        assert_eq!(operands[0], input);
        operands[0] = literal;

        m.instances[0].inputs[0].1 = input;
        assert_eq!(
            repair_static_fold_decision_operands(&mut g, &mut m, &preferred, Some(&full)),
            (1, 0)
        );
        let Node::Gate { operands, deps, .. } = &m.nodes[receiver as usize] else {
            panic!("expected a structured gate");
        };
        assert_eq!(operands[0], child_output);
        assert!(deps.contains_instance_output_virtual(instance, 1));
        assert_eq!(m.nodes.len(), 4);
    }

    #[test]
    fn memory_cones_keep_state_and_drive_dependencies() {
        for (form, gates, uses) in [
            (MemoryForm::Legacy, 2, 9),
            (MemoryForm::AsyncRead, 3, 11),
            (MemoryForm::ByteWrite, 2, 10),
            (MemoryForm::TrueDualPort, 4, 18),
        ] {
            let config = Config {
                seed: 1,
                memory_prob: 1.0,
                memory_form: form,
                min_width: 16,
                max_width: 16,
                ..Config::default()
            };
            let plain = Generator::new(config.clone()).generate_module();
            let mut composed = Generator::new(Config {
                stateful_cone_prob: 1.0,
                ..config
            })
            .generate_module();
            crate::ir::validate::validate(&composed).unwrap();
            assert_eq!(crate::ir::compact_node_ids(&mut composed), 0);
            let metrics = crate::metrics::compute(&composed);
            assert_eq!(metrics.num_gates, gates);
            assert_eq!(
                metrics.avg_fanout,
                uses as f64 / composed.nodes.len() as f64
            );
            assert_eq!(count_orphan_gates(&composed), 0);
            assert_eq!(metrics.knob_roll_attempts["stateful_cone_prob"], 1);
            assert_eq!(metrics.knob_roll_fires["stateful_cone_prob"], 1);
            assert_eq!(plain.outputs.len(), composed.outputs.len());
            for (base, mixed) in plain.outputs.iter().zip(&composed.outputs) {
                assert_eq!(
                    (base.id, &base.name, base.width),
                    (mixed.id, &mixed.name, mixed.width)
                );
            }
            let memory = &composed.memories[0];
            assert_eq!(memory.kind, plain.memories[0].kind);
            assert_eq!(memory.data_width, plain.memories[0].data_width);
            for (write, original) in memory
                .write_ports
                .iter()
                .zip(&plain.memories[0].write_ports)
            {
                assert_eq!(write.enable, original.enable);
                assert_eq!(write.address, original.address);
                assert_eq!(write.byte_enable, original.byte_enable);
                let Node::Gate {
                    op: GateOp::Xor,
                    operands,
                    ..
                } = &composed.nodes[write.data as usize]
                else {
                    panic!("expected logic on the write-data path");
                };
                assert!(operands.contains(&original.data));
            }
            for (index, &(_, root)) in composed.drives.iter().enumerate() {
                let Node::Gate {
                    op: GateOp::Xor,
                    operands,
                    deps,
                    ..
                } = &composed.nodes[root as usize]
                else {
                    panic!("expected logic on the read-data path");
                };
                assert!(operands.contains(&plain.drives[index].1));
                let expected_support = if form == MemoryForm::AsyncRead { 4 } else { 2 };
                assert_eq!(deps.len(), expected_support);
                let output_mix = &composed.nodes[operands[1] as usize];
                let Node::PrimaryInput { port, .. } = output_mix else {
                    panic!("expected an independent read-data input");
                };
                assert!(deps.contains_port(*port));
            }
            if form == MemoryForm::AsyncRead {
                assert!(matches!(
                    composed.nodes[memory.read_addresses[0] as usize],
                    Node::Gate {
                        op: GateOp::Xor,
                        ..
                    }
                ));
            } else {
                assert_eq!(memory.read_addresses, plain.memories[0].read_addresses);
            }
            let source = memory.write_ports[0].data;
            let width = composed.nodes[source as usize].width();
            let deps = cone::node_deps(&composed, source);
            composed.intern_gate(GateOp::Not, vec![source], width, deps);
            assert_eq!(count_orphan_gates(&composed), 1);
        }
    }

    // CAPABILITY-BREADTH-EXPANSION.2b (decision 0024): Mealy FSM outputs.
    #[test]
    fn build_fsm_block_is_moore_by_default() {
        // fsm_mealy_prob defaults to 0.0.
        let cfg = crate::config::Config {
            fsm_prob: 1.0,
            ..Default::default()
        };
        let mut g = crate::gen::Generator::new(cfg);
        let m = build_fsm_block(&mut g, 0);
        assert_eq!(m.fsms.len(), 1);
        assert!(
            m.fsms[0].mealy_outputs.is_none(),
            "fsm_mealy_prob=0.0 must build a Moore FSM (byte-identical path)"
        );
    }

    #[test]
    fn fsm_cones_preserve_tables_and_mealy_select_support() {
        for mealy in [false, true] {
            let config = Config {
                seed: 3,
                fsm_prob: 1.0,
                fsm_mealy_prob: if mealy { 1.0 } else { 0.0 },
                ..Config::default()
            };
            let baseline = Generator::new(config.clone()).generate_module();
            let mut composed = Generator::new(Config {
                stateful_cone_prob: 1.0,
                ..config
            })
            .generate_module();
            crate::ir::validate::validate(&composed).unwrap();
            assert_eq!(crate::ir::compact_node_ids(&mut composed), 0);
            let original = &baseline.fsms[0];
            let fsm = &composed.fsms[0];
            assert_eq!(fsm.encoding, original.encoding);
            assert_eq!(fsm.transitions, original.transitions);
            assert_eq!(fsm.outputs, original.outputs);
            assert_eq!(fsm.mealy_outputs, original.mealy_outputs);
            assert_eq!(composed.clock, baseline.clock);
            assert_eq!(composed.reset, baseline.reset);

            let mix_port = |name| {
                composed
                    .inputs
                    .iter()
                    .find(|port| port.name == name)
                    .unwrap()
            };
            let select_mix = mix_port("select_mix");
            let output_mix = mix_port("output_mix");
            let select = mix_port("sel");
            let (_, root) = composed.drives[0];
            let Node::Gate {
                op: GateOp::Xor,
                deps,
                ..
            } = &composed.nodes[root as usize]
            else {
                panic!("expected logic on FSM output");
            };
            assert!(deps.contains_fsm_virtual(fsm.id));
            assert!(deps.contains_port(output_mix.id));
            assert_eq!(deps.contains_port(select.id), mealy);
            assert_eq!(deps.contains_port(select_mix.id), mealy);
            assert_eq!(select_mix.width, fsm.sel_width);
            assert_eq!(output_mix.width, fsm.out_width);
            let metrics = crate::metrics::compute(&composed);
            assert_eq!(metrics.num_gates, 2);
            assert_eq!(metrics.avg_fanout, 1.0);
            assert_eq!(count_orphan_gates(&composed), 0);
        }
    }

    #[test]
    fn fsm_state_enum_uses_the_same_generated_machine() {
        let config = Config {
            fsm_prob: 1.0,
            fsm_mealy_prob: 1.0,
            ..Config::default()
        };
        let plain = Generator::new(config.clone()).generate_module();
        let typed = Generator::new(Config {
            fsm_state_enum: true,
            ..config
        })
        .generate_module();

        let a = &plain.fsms[0];
        let b = &typed.fsms[0];
        assert_eq!(a.num_states, b.num_states);
        assert_eq!(a.encoding, b.encoding);
        assert_eq!(a.transitions, b.transitions);
        assert_eq!(a.mealy_outputs, b.mealy_outputs);
        assert_eq!(
            crate::metrics::compute(&plain).num_emitted_fsm_state_enums,
            0
        );
        assert_eq!(
            crate::metrics::compute(&typed).num_emitted_fsm_state_enums,
            1
        );

        let sv = crate::emit::to_sv(&typed);
        assert!(sv.contains("typedef enum logic"));
        assert!(sv.contains("fsm_0_state_t fsm_state_0, fsm_next_0;"));
        assert!(!sv.contains("localparam logic"));
    }

    #[test]
    fn build_fsm_block_is_mealy_when_knob_on() {
        let cfg = crate::config::Config {
            fsm_prob: 1.0,
            fsm_mealy_prob: 1.0,
            ..Default::default()
        };
        let mut g = crate::gen::Generator::new(cfg);
        let m = build_fsm_block(&mut g, 0);
        assert_eq!(m.fsms.len(), 1);
        let fsm = &m.fsms[0];
        let mealy = fsm
            .mealy_outputs
            .as_ref()
            .expect("fsm_mealy_prob=1.0 must build a Mealy FSM");
        // Table shape [num_states][1<<sel_width], each entry masked to out_width.
        assert_eq!(mealy.len(), fsm.num_states as usize);
        let fanout = 1usize << fsm.sel_width;
        let out_mask: u128 = if fsm.out_width >= 128 {
            u128::MAX
        } else {
            (1u128 << fsm.out_width) - 1
        };
        for row in mealy {
            assert_eq!(row.len(), fanout);
            assert!(row.iter().all(|&v| v & !out_mask == 0));
        }
        // The Mealy FSM validates and emits the nested case(state)->case(sel)
        // output decode (output depends on the current input `sel`).
        crate::ir::validate::validate(&m).expect("mealy fsm must validate");
        let sv = crate::emit::to_sv(&m);
        assert!(
            sv.contains("case (sel)"),
            "mealy output decode must read `sel`:\n{sv}"
        );
    }

    /// Outputs these seeds held at one value, which is what Rule 9 exists to prevent: a mask
    /// clearing the bits a slice reads, `x & ~x`, and a flop stuck at its reset value. Yosys
    /// proved most of them, and a simulator over 1024 vectors saw every one hold still.
    #[test]
    fn a_root_proved_constant_is_replaced() {
        let seeds = [
            3, 14, 26, 49, 79, 100, 104, 140, 144, 145, 146, 154, 155, 161, 192,
        ];
        let mut replaced_checked = 0;
        for seed in seeds {
            let mut generator = crate::Generator::new(crate::Config {
                seed,
                ..crate::Config::default()
            });
            let m = generator.generate_module();
            let facts = crate::ir::known_bits::flop_facts(&m);
            for (port, root) in &m.drives {
                assert!(
                    !crate::ir::known_bits::is_constant(&m, *root, &facts),
                    "seed {seed} port {port}: this output still holds one value"
                );
                replaced_checked += 1;
            }
        }
        assert!(
            replaced_checked > 30,
            "only {replaced_checked} roots were read"
        );
    }

    #[test]
    fn shrink_primary_input_trims_unused_high_bits() {
        let mut m = Module::default();
        m.inputs.push(Port {
            id: 0,
            name: "a".into(),
            width: 29,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 1,
            name: "y".into(),
            width: 20,
            dir: Direction::Out,
        });
        m.nodes.push(Node::PrimaryInput { port: 0, width: 29 });
        m.nodes.push(Node::Gate {
            op: GateOp::Slice { hi: 19, lo: 0 },
            operands: vec![0],
            width: 20,
            deps: DepSet::from_port(0),
        });
        m.drives.push((1, 1));

        shrink_primary_inputs_to_live_width(&mut m);

        assert_eq!(m.inputs[0].width, 20);
        match &m.nodes[0] {
            Node::PrimaryInput { width, .. } => assert_eq!(*width, 20),
            other => panic!("expected primary input, got {other:?}"),
        }
    }

    #[test]
    fn shrink_primary_input_keeps_full_width_for_non_slice_use() {
        let mut m = Module::default();
        m.inputs.push(Port {
            id: 0,
            name: "a".into(),
            width: 12,
            dir: Direction::In,
        });
        m.inputs.push(Port {
            id: 1,
            name: "b".into(),
            width: 12,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 2,
            name: "y".into(),
            width: 12,
            dir: Direction::Out,
        });
        m.nodes.push(Node::PrimaryInput { port: 0, width: 12 });
        m.nodes.push(Node::PrimaryInput { port: 1, width: 12 });
        m.nodes.push(Node::Gate {
            op: GateOp::Add,
            operands: vec![0, 1],
            width: 12,
            deps: DepSet::from_port(0),
        });
        m.drives.push((2, 2));

        shrink_primary_inputs_to_live_width(&mut m);

        assert_eq!(m.inputs[0].width, 12);
        match &m.nodes[0] {
            Node::PrimaryInput { width, .. } => assert_eq!(*width, 12),
            other => panic!("expected primary input, got {other:?}"),
        }
    }

    #[test]
    fn shrink_primary_input_keeps_full_width_for_instance_input_binding() {
        let mut m = Module::default();
        m.inputs.push(Port {
            id: 0,
            name: "a".into(),
            width: 25,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 1,
            name: "y".into(),
            width: 3,
            dir: Direction::Out,
        });
        m.nodes.push(Node::PrimaryInput { port: 0, width: 25 });
        m.nodes.push(Node::Gate {
            op: GateOp::Slice { hi: 2, lo: 0 },
            operands: vec![0],
            width: 3,
            deps: DepSet::from_port(0),
        });
        m.drives.push((1, 1));
        m.instances.push(Instance {
            id: 0,
            name: "u_0".into(),
            module: "child".into(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(3, 0)],
            param_bindings: Vec::new(),
        });

        shrink_primary_inputs_to_live_width(&mut m);

        assert_eq!(m.inputs[0].width, 25);
        match &m.nodes[0] {
            Node::PrimaryInput { width, .. } => assert_eq!(*width, 25),
            other => panic!("expected primary input, got {other:?}"),
        }
    }

    #[test]
    fn orphan_gate_count_treats_instance_input_binding_as_consumer() {
        let mut m = Module::default();
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        m.nodes.push(Node::Gate {
            op: GateOp::Not,
            operands: vec![0],
            width: 8,
            deps: DepSet::from_port(0),
        });
        m.instances.push(Instance {
            id: 0,
            name: "u_0".into(),
            module: "child".into(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(0, 1)],
            param_bindings: Vec::new(),
        });

        assert_eq!(count_orphan_gates(&m), 0);
    }
}
