//! IR invariant checker. A development-time safety net — if this rejects
//! generator output in production, that's a generator bug to fix.

use super::types::*;
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ValidateError {
    #[error("node {0} references undefined operand {1}")]
    UndefinedOperand(NodeId, NodeId),
    #[error("output port {port} is driven by undefined node {node}")]
    UndefinedDriveRoot { port: PortId, node: NodeId },
    #[error("gate {op:?} at node {node}: expected {expected} operands, got {got}")]
    GateArity {
        node: NodeId,
        op: GateOp,
        expected: String,
        got: usize,
    },
    #[error("signed gate {op:?} at node {node} requires positive operand and result widths")]
    ZeroWidthSignedGate { node: NodeId, op: GateOp },
    #[error("logic gate {op:?} at node {node} requires positive operand and result widths")]
    ZeroWidthLogicGate { node: NodeId, op: GateOp },
    #[error("guarded gate {op:?} at node {node} requires a positive result width")]
    ZeroWidthGuardedGate { node: NodeId, op: GateOp },
    #[error("power gate at node {node} requires a result width in 1..={limit}, got {width}")]
    PowerWidth {
        node: NodeId,
        width: u32,
        limit: u32,
    },
    #[error("power gate at node {node} has parameter range {min}..={max} with design width {width}, expected a range within 1..={limit} containing the design width")]
    PowerParamRange {
        node: NodeId,
        min: u32,
        max: u32,
        width: u32,
        limit: u32,
    },
    #[error(
        "gate {op:?} at node {node}: operand {operand_idx} width {got} != expected {expected}"
    )]
    GateOperandWidth {
        node: NodeId,
        op: GateOp,
        operand_idx: usize,
        expected: u32,
        got: u32,
    },
    #[error("gate {op:?} at node {node}: output width {got} != expected {expected}")]
    GateOutputWidth {
        node: NodeId,
        op: GateOp,
        expected: u32,
        got: u32,
    },
    #[error("gate {op:?} at node {node}: derived width exceeds the IR width range")]
    GateWidthOverflow { node: NodeId, op: GateOp },
    #[error(
        "gate {op:?} at node {node}: operand {a_idx} and {b_idx} must have equal width (got {a_w} vs {b_w})"
    )]
    GateOperandsMustMatch {
        node: NodeId,
        op: GateOp,
        a_idx: usize,
        b_idx: usize,
        a_w: u32,
        b_w: u32,
    },
    #[error("output port {0} is driven {1} times (expected 1)")]
    DriveCount(PortId, usize),
    #[error("flop table slot {index} stores id {id} (expected {expected})")]
    FlopIdMismatch {
        index: usize,
        id: FlopId,
        expected: FlopId,
    },
    #[error("flop {0} has no D input set")]
    FlopMissingD(FlopId),
    #[error(
        "flop {flop} references clock domain {domain}, but the module has {domain_count} domain(s)"
    )]
    FlopDomainOutOfBounds {
        flop: FlopId,
        domain: u32,
        domain_count: usize,
    },
    #[error("flop {flop} in domain {domain} has no {role} port")]
    MissingFlopControlPort {
        flop: FlopId,
        domain: u32,
        role: &'static str,
    },
    #[error("flop {flop} in domain {domain}: {role} port {port} must be a one-bit input")]
    InvalidFlopControlPort {
        flop: FlopId,
        domain: u32,
        role: &'static str,
        port: PortId,
    },
    #[error("active-high reset port {port} must be a declared one-bit reset input")]
    InvalidActiveHighResetPort { port: PortId },
    #[error("falling-edge clock port {port} must be a declared one-bit clock input")]
    InvalidFallingEdgeClockPort { port: PortId },
    #[error("flop {flop} field `{field}` references undefined node {node}")]
    UndefinedFlopNode {
        flop: FlopId,
        field: &'static str,
        node: NodeId,
    },
    #[error("flop {flop} enable node {node} has width {width}, expected one bit")]
    FlopEnableWidthMismatch {
        flop: FlopId,
        node: NodeId,
        width: u32,
    },
    #[error("instance table slot {index} stores id {id} (expected {expected})")]
    InstanceIdMismatch {
        index: usize,
        id: InstanceId,
        expected: InstanceId,
    },
    #[error("instance {instance} input port {port} is driven by undefined node {node}")]
    UndefinedInstanceInput {
        instance: InstanceId,
        port: PortId,
        node: NodeId,
    },
    #[error("instance-output node {node} references undefined instance {instance}")]
    DanglingInstanceOutput { node: NodeId, instance: InstanceId },
    #[error("flop {flop} q node {q} is not a FlopQ node")]
    FlopQNotNode { flop: FlopId, q: NodeId },
    #[error("flop {flop} q node {q} points back to flop {got}")]
    FlopQBackrefMismatch {
        flop: FlopId,
        q: NodeId,
        got: FlopId,
    },
    #[error("flop {flop} width {flop_width} != FlopQ node {q} width {q_width}")]
    FlopQWidthMismatch {
        flop: FlopId,
        q: NodeId,
        flop_width: u32,
        q_width: u32,
    },
    #[error("FlopQ node {node} references undefined flop {flop}")]
    DanglingFlopQ { node: NodeId, flop: FlopId },
    #[error(
        "FlopQ node {node} is not the canonical q for flop {flop} (expected node {expected_q})"
    )]
    NonCanonicalFlopQ {
        node: NodeId,
        flop: FlopId,
        expected_q: NodeId,
    },
    #[error("FlopQ node {node} width {q_width} != flop {flop} width {flop_width}")]
    FlopNodeWidthMismatch {
        node: NodeId,
        flop: FlopId,
        q_width: u32,
        flop_width: u32,
    },
    /// Legacy diagnostic for a gate output with an empty dependency cache.
    #[error("output cone for port {0} has empty dep-set (trivially constant)")]
    TrivialOutput(PortId),
    #[error("memory {mem} is malformed: {reason}")]
    BadMemory {
        mem: crate::ir::MemId,
        reason: &'static str,
    },
    #[error("memory {mem} field `{field}` references undefined node {node}")]
    UndefinedMemoryNode {
        mem: crate::ir::MemId,
        field: &'static str,
        node: NodeId,
    },
    #[error("memory {mem} field `{field}` node {node} width {got} != expected {expected}")]
    MemoryNodeWidthMismatch {
        mem: crate::ir::MemId,
        field: &'static str,
        node: NodeId,
        got: u32,
        expected: u32,
    },
    #[error("MemRead node {node} references undefined memory {mem}")]
    DanglingMemRead { node: NodeId, mem: crate::ir::MemId },
    #[error("MemRead node {node} references undefined read port {read_port} of memory {mem}")]
    UndefinedMemoryReadPort {
        node: NodeId,
        mem: crate::ir::MemId,
        read_port: crate::ir::MemReadPortId,
    },
    #[error("asynchronous read node {read} reaches a combinational cycle at node {node}")]
    AsyncReadCycle { read: NodeId, node: NodeId },
    #[error("MemRead node {node} width {got} != memory {mem} data_width {expected}")]
    MemReadWidthMismatch {
        node: NodeId,
        mem: crate::ir::MemId,
        got: u32,
        expected: u32,
    },
    #[error("fsm {fsm} is malformed: {reason}")]
    BadFsm {
        fsm: crate::ir::FsmId,
        reason: &'static str,
    },
    #[error("fsm {fsm} `sel` references undefined node {node}")]
    UndefinedFsmSel { fsm: crate::ir::FsmId, node: NodeId },
    #[error("fsm {fsm} `sel` node {node} width {got} != sel_width {expected}")]
    FsmSelWidthMismatch {
        fsm: crate::ir::FsmId,
        node: NodeId,
        got: u32,
        expected: u32,
    },
    #[error("FsmOut node {node} references undefined fsm {fsm}")]
    DanglingFsmOut { node: NodeId, fsm: crate::ir::FsmId },
    #[error("FsmOut node {node} width {got} != fsm {fsm} out_width {expected}")]
    FsmOutWidthMismatch {
        node: NodeId,
        fsm: crate::ir::FsmId,
        got: u32,
        expected: u32,
    },
}

#[derive(Debug, Error)]
pub enum DesignValidateError {
    #[error("top module `{0}` not found in design")]
    MissingTop(String),
    #[error("duplicate module name `{0}` in design")]
    DuplicateModuleName(String),
    #[error("module `{module}` failed local validation: {source}")]
    Module {
        module: String,
        #[source]
        source: ValidateError,
    },
    #[error("module `{module}` instance `{instance}` references unknown child module `{child}`")]
    UnknownChildModule {
        module: String,
        instance: String,
        child: String,
    },
    #[error("module `{module}` portless instance `{instance}` requires a child with no port list")]
    NoPortChildInterface { module: String, instance: String },
    #[error(
        "module `{module}` instance `{instance}` overrides unknown child parameter `{parameter}`"
    )]
    UnknownChildParameter {
        module: String,
        instance: String,
        parameter: String,
    },
    #[error("module `{module}` instance `{instance}` overrides child parameter `{parameter}` more than once")]
    DuplicateChildParameterBinding {
        module: String,
        instance: String,
        parameter: String,
    },
    #[error("module `{module}` instance `{instance}` child parameter `{parameter}` must be in {min}..={max}, got {value}")]
    ChildParameterOutOfRange {
        module: String,
        instance: String,
        parameter: String,
        min: u32,
        max: u32,
        value: u32,
    },
    #[error("module `{module}` instance `{instance}` binds unknown child input port {port}")]
    UnknownChildInputPort {
        module: String,
        instance: String,
        port: PortId,
    },
    #[error(
        "module `{module}` instance `{instance}` binds child input port {port} more than once"
    )]
    DuplicateChildInputBinding {
        module: String,
        instance: String,
        port: PortId,
    },
    #[error("module `{module}` instance `{instance}` is missing child input port {port}")]
    MissingChildInputBinding {
        module: String,
        instance: String,
        port: PortId,
    },
    #[error("module `{module}` instance `{instance}` child input port {port} width {expected} is driven by width {got}")]
    ChildInputWidthMismatch {
        module: String,
        instance: String,
        port: PortId,
        expected: u32,
        got: u32,
    },
    #[error("module `{module}` instance `{instance}` exposes unknown child output port {port}")]
    UnknownChildOutputPort {
        module: String,
        instance: String,
        port: PortId,
    },
    #[error(
        "module `{module}` instance `{instance}` exposes child output port {port} more than once"
    )]
    DuplicateChildOutputExposure {
        module: String,
        instance: String,
        port: PortId,
    },
    #[error("module `{module}` instance `{instance}` child output port {port} width {expected} is exposed as width {got}")]
    ChildOutputWidthMismatch {
        module: String,
        instance: String,
        port: PortId,
        expected: u32,
        got: u32,
    },
    #[error(
        "module `{module}` planned data-input profile {expected:?} != emitted data-input widths {got:?}"
    )]
    PlannedDataInputProfileMismatch {
        module: String,
        expected: Vec<u32>,
        got: Vec<u32>,
    },
    #[error(
        "module `{module}` planned output profile {expected:?} != emitted output widths {got:?}"
    )]
    PlannedOutputProfileMismatch {
        module: String,
        expected: Vec<u32>,
        got: Vec<u32>,
    },
    #[error("cyclic hierarchy detected at module `{0}`")]
    CyclicHierarchy(String),
}

/// Validate the structural invariants of a complete module before emission.
/// Outputs may be driven by either literals or constant expressions.
pub fn validate(m: &Module) -> Result<(), ValidateError> {
    // 1. Every NodeId referenced by an operand exists.
    for (idx, node) in m.nodes.iter().enumerate() {
        if let Node::Gate { operands, .. } = node {
            for op_id in operands {
                if (*op_id as usize) >= m.nodes.len() {
                    return Err(ValidateError::UndefinedOperand(idx as NodeId, *op_id));
                }
            }
        }
    }

    // 2. Every drive root exists.
    for (port, node) in &m.drives {
        if !node_exists(m, *node) {
            return Err(ValidateError::UndefinedDriveRoot {
                port: *port,
                node: *node,
            });
        }
    }

    // 3. Every flop's structural references are self-consistent.
    for (index, flop) in m.flops.iter().enumerate() {
        let expected = index as FlopId;
        if flop.id != expected {
            return Err(ValidateError::FlopIdMismatch {
                index,
                id: flop.id,
                expected,
            });
        }
        let Some(d) = flop.d else {
            return Err(ValidateError::FlopMissingD(flop.id));
        };
        if !node_exists(m, d) {
            return Err(ValidateError::UndefinedFlopNode {
                flop: flop.id,
                field: "d",
                node: d,
            });
        }
        if let Some(enable) = flop.enable {
            let Some(node) = m.nodes.get(enable as usize) else {
                return Err(ValidateError::UndefinedFlopNode {
                    flop: flop.id,
                    field: "enable",
                    node: enable,
                });
            };
            if node.width() != 1 {
                return Err(ValidateError::FlopEnableWidthMismatch {
                    flop: flop.id,
                    node: enable,
                    width: node.width(),
                });
            }
        }
        if !node_exists(m, flop.q) {
            return Err(ValidateError::UndefinedFlopNode {
                flop: flop.id,
                field: "q",
                node: flop.q,
            });
        }
        match &m.nodes[flop.q as usize] {
            Node::FlopQ {
                flop: backref,
                width,
            } => {
                if *backref != flop.id {
                    return Err(ValidateError::FlopQBackrefMismatch {
                        flop: flop.id,
                        q: flop.q,
                        got: *backref,
                    });
                }
                if *width != flop.width {
                    return Err(ValidateError::FlopQWidthMismatch {
                        flop: flop.id,
                        q: flop.q,
                        flop_width: flop.width,
                        q_width: *width,
                    });
                }
            }
            _ => {
                return Err(ValidateError::FlopQNotNode {
                    flop: flop.id,
                    q: flop.q,
                });
            }
        }
        validate_flop_mux_refs(flop, m)?;
    }

    // 4. Every instance's local references are self-consistent.
    for (index, instance) in m.instances.iter().enumerate() {
        let expected = index as InstanceId;
        if instance.id != expected {
            return Err(ValidateError::InstanceIdMismatch {
                index,
                id: instance.id,
                expected,
            });
        }
        for (port, node) in &instance.inputs {
            if !node_exists(m, *node) {
                return Err(ValidateError::UndefinedInstanceInput {
                    instance: instance.id,
                    port: *port,
                    node: *node,
                });
            }
        }
    }

    // 5. Every FlopQ node points at a real flop and is canonical.
    for (node_id, node) in m.nodes.iter().enumerate() {
        let node_id = node_id as NodeId;
        match node {
            Node::FlopQ { flop, width } => {
                let Some(owner) = m.flops.get(*flop as usize) else {
                    return Err(ValidateError::DanglingFlopQ {
                        node: node_id,
                        flop: *flop,
                    });
                };
                if owner.width != *width {
                    return Err(ValidateError::FlopNodeWidthMismatch {
                        node: node_id,
                        flop: *flop,
                        q_width: *width,
                        flop_width: owner.width,
                    });
                }
                if owner.q != node_id {
                    return Err(ValidateError::NonCanonicalFlopQ {
                        node: node_id,
                        flop: *flop,
                        expected_q: owner.q,
                    });
                }
            }
            Node::InstanceOutput { instance, .. } if (*instance as usize) >= m.instances.len() => {
                return Err(ValidateError::DanglingInstanceOutput {
                    node: node_id,
                    instance: *instance,
                });
            }
            Node::InstanceOutput { .. } => {}
            _ => {}
        }
    }

    // 5b. Validate memory port bindings and the read endpoint of each MemRead.
    let node_w = |id: NodeId| -> Option<u32> { m.nodes.get(id as usize).map(|n| n.width()) };
    for (slot, mem) in m.memories.iter().enumerate() {
        if mem.id as usize != slot {
            return Err(ValidateError::BadMemory {
                mem: mem.id,
                reason: "memory table slot id mismatch",
            });
        }
        if mem.addr_width == 0 || mem.data_width == 0 {
            return Err(ValidateError::BadMemory {
                mem: mem.id,
                reason: "addr_width and data_width must be >= 1",
            });
        }
        let dual_port = mem.kind == MemKind::TrueDualPort;
        let port_count = if dual_port { 2 } else { 1 };
        if mem.write_ports.len() != port_count || mem.read_addresses.len() != port_count {
            return Err(ValidateError::BadMemory {
                mem: mem.id,
                reason: if dual_port {
                    "true dual-port memory requires two write ports and two read ports"
                } else {
                    "memory kind requires one write port and one read port"
                },
            });
        }
        if matches!(
            mem.kind,
            MemKind::AsyncRead | MemKind::ByteWrite | MemKind::TrueDualPort
        ) && !m.clock.is_some_and(|port| is_one_bit_input(m, port))
        {
            return Err(ValidateError::BadMemory {
                mem: mem.id,
                reason: "memory kind requires a one-bit write clock input",
            });
        }
        let byte_write = mem.kind == MemKind::ByteWrite;
        if byte_write && (mem.data_width < 16 || !mem.data_width.is_multiple_of(8)) {
            return Err(ValidateError::BadMemory {
                mem: mem.id,
                reason: "byte-write memory requires at least two whole bytes per word",
            });
        }
        if mem
            .write_ports
            .iter()
            .any(|port| port.byte_enable.is_some() != byte_write)
        {
            return Err(ValidateError::BadMemory {
                mem: mem.id,
                reason: "exactly the byte-write kind requires a byte enable",
            });
        }
        let writes = mem.write_ports.iter().flat_map(|port| {
            [
                ("we", port.enable, 1),
                ("waddr", port.address, mem.addr_width),
                ("wdata", port.data, mem.data_width),
            ]
            .into_iter()
            .chain(
                port.byte_enable
                    .map(|mask| ("byte_en", mask, mem.data_width / 8)),
            )
        });
        let reads = mem
            .read_addresses
            .iter()
            .map(|&address| ("raddr", address, mem.addr_width));
        for (field, src, expected) in writes.chain(reads) {
            let Some(w) = node_w(src) else {
                return Err(ValidateError::UndefinedMemoryNode {
                    mem: mem.id,
                    field,
                    node: src,
                });
            };
            if w != expected {
                return Err(ValidateError::MemoryNodeWidthMismatch {
                    mem: mem.id,
                    field,
                    node: src,
                    got: w,
                    expected,
                });
            }
        }
        if matches!(mem.kind, MemKind::SinglePort | MemKind::TrueDualPort)
            && mem
                .read_addresses
                .iter()
                .zip(&mem.write_ports)
                .any(|(&read_address, write)| read_address != write.address)
        {
            return Err(ValidateError::BadMemory {
                mem: mem.id,
                reason: "each read/write port must share one address",
            });
        }
    }
    for (node_id, node) in m.nodes.iter().enumerate() {
        if let Node::MemRead {
            mem,
            read_port,
            width,
        } = node
        {
            let Some(owner) = m.memories.get(*mem as usize) else {
                return Err(ValidateError::DanglingMemRead {
                    node: node_id as NodeId,
                    mem: *mem,
                });
            };
            if (*read_port as usize) >= owner.read_addresses.len() {
                return Err(ValidateError::UndefinedMemoryReadPort {
                    node: node_id as NodeId,
                    mem: *mem,
                    read_port: *read_port,
                });
            }
            if owner.data_width != *width {
                return Err(ValidateError::MemReadWidthMismatch {
                    node: node_id as NodeId,
                    mem: *mem,
                    got: *width,
                    expected: owner.data_width,
                });
            }
        }
    }

    // 5c. Phase 6 (PHASE-6-ADVANCED-MOTIFS.3.2a): every Fsm is
    // well-formed and every FsmOut resolves to a declared fsm at the
    // right width. Mirrors 5b for memories.
    for (slot, fsm) in m.fsms.iter().enumerate() {
        if fsm.id as usize != slot {
            return Err(ValidateError::BadFsm {
                fsm: fsm.id,
                reason: "fsm table slot id mismatch",
            });
        }
        if fsm.num_states == 0 {
            return Err(ValidateError::BadFsm {
                fsm: fsm.id,
                reason: "num_states must be >= 1",
            });
        }
        if fsm.sel_width == 0 || fsm.out_width == 0 {
            return Err(ValidateError::BadFsm {
                fsm: fsm.id,
                reason: "sel_width and out_width must be >= 1",
            });
        }
        let Some(sel_w) = node_w(fsm.sel) else {
            return Err(ValidateError::UndefinedFsmSel {
                fsm: fsm.id,
                node: fsm.sel,
            });
        };
        if sel_w != fsm.sel_width {
            return Err(ValidateError::FsmSelWidthMismatch {
                fsm: fsm.id,
                node: fsm.sel,
                got: sel_w,
                expected: fsm.sel_width,
            });
        }
        if fsm.transitions.len() != fsm.num_states as usize {
            return Err(ValidateError::BadFsm {
                fsm: fsm.id,
                reason: "transitions table must have one row per state",
            });
        }
        let Some(fanout) = 1usize.checked_shl(fsm.sel_width) else {
            return Err(ValidateError::BadFsm {
                fsm: fsm.id,
                reason: "transition row size cannot be represented",
            });
        };
        for row in &fsm.transitions {
            if row.len() != fanout {
                return Err(ValidateError::BadFsm {
                    fsm: fsm.id,
                    reason: "each transition row must have 1<<sel_width entries",
                });
            }
            if row.iter().any(|&ns| ns >= fsm.num_states) {
                return Err(ValidateError::BadFsm {
                    fsm: fsm.id,
                    reason: "transition target out of range",
                });
            }
        }
        if fsm.outputs.len() != fsm.num_states as usize {
            return Err(ValidateError::BadFsm {
                fsm: fsm.id,
                reason: "outputs must have one value per state",
            });
        }
        let out_mask: u128 = if fsm.out_width >= 128 {
            u128::MAX
        } else {
            (1u128 << fsm.out_width) - 1
        };
        if fsm.outputs.iter().any(|&v| v & !out_mask != 0) {
            return Err(ValidateError::BadFsm {
                fsm: fsm.id,
                reason: "output value exceeds out_width",
            });
        }
        // CAPABILITY-BREADTH-EXPANSION.2b (decision 0024): a Mealy FSM's
        // output table is shape [num_states][1<<sel_width], masked to
        // out_width. `None` ⇒ Moore (unchecked here).
        if let Some(mealy) = fsm.mealy_outputs.as_ref() {
            if mealy.len() != fsm.num_states as usize {
                return Err(ValidateError::BadFsm {
                    fsm: fsm.id,
                    reason: "mealy_outputs must have one row per state",
                });
            }
            for row in mealy {
                if row.len() != fanout {
                    return Err(ValidateError::BadFsm {
                        fsm: fsm.id,
                        reason: "each mealy_outputs row must have 1<<sel_width entries",
                    });
                }
                if row.iter().any(|&v| v & !out_mask != 0) {
                    return Err(ValidateError::BadFsm {
                        fsm: fsm.id,
                        reason: "mealy output value exceeds out_width",
                    });
                }
            }
        }
    }
    for (node_id, node) in m.nodes.iter().enumerate() {
        if let Node::FsmOut { fsm, width } = node {
            let Some(owner) = m.fsms.get(*fsm as usize) else {
                return Err(ValidateError::DanglingFsmOut {
                    node: node_id as NodeId,
                    fsm: *fsm,
                });
            };
            if owner.out_width != *width {
                return Err(ValidateError::FsmOutWidthMismatch {
                    node: node_id as NodeId,
                    fsm: *fsm,
                    got: *width,
                    expected: owner.out_width,
                });
            }
        }
    }

    // 6. Each output port is driven exactly once.
    for out in &m.outputs {
        let count = m.drives.iter().filter(|(p, _)| *p == out.id).count();
        if count != 1 {
            return Err(ValidateError::DriveCount(out.id, count));
        }
    }

    // 7. Per-gate operand widths and arity.
    for (idx, node) in m.nodes.iter().enumerate() {
        if let Node::Gate {
            op,
            operands,
            width,
            ..
        } = node
        {
            check_gate_shape(idx as NodeId, *op, operands, *width, m)?;
        }
    }

    validate_flop_controls(m)?;
    for &port in &m.falling_edge_clock_ports {
        if !m.is_declared_clock_port(port) || !is_one_bit_input(m, port) {
            return Err(ValidateError::InvalidFallingEdgeClockPort { port });
        }
    }
    for &port in &m.active_high_reset_ports {
        if !m.declared_reset_ports().any(|reset| reset == port) || !is_one_bit_input(m, port) {
            return Err(ValidateError::InvalidActiveHighResetPort { port });
        }
    }
    validate_async_read_paths(m)
}

fn validate_async_read_paths(m: &Module) -> Result<(), ValidateError> {
    if !m.has_async_reads() {
        return Ok(());
    }

    let mut visiting = vec![false; m.nodes.len()];
    let mut finished = vec![false; m.nodes.len()];
    let mut stack = Vec::new();
    for (index, node) in m.nodes.iter().enumerate() {
        if !matches!(node, Node::MemRead { .. }) || m.combinational_operands(node).is_empty() {
            continue;
        }
        let read = index as NodeId;
        stack.push((read, false));
        while let Some((id, exit)) = stack.pop() {
            let index = id as usize;
            if exit {
                visiting[index] = false;
                finished[index] = true;
                continue;
            }
            if finished[index] {
                continue;
            }
            if visiting[index] {
                return Err(ValidateError::AsyncReadCycle { read, node: id });
            }
            visiting[index] = true;
            stack.push((id, true));
            let node = &m.nodes[index];
            stack.extend(
                m.combinational_operands(node)
                    .iter()
                    .map(|&operand| (operand, false)),
            );
            if let Node::FsmOut { fsm, .. } = node {
                if m.fsms[*fsm as usize].is_mealy() {
                    stack.push((m.fsms[*fsm as usize].sel, false));
                }
            }
        }
    }
    Ok(())
}

fn validate_flop_controls(m: &Module) -> Result<(), ValidateError> {
    if !m.has_local_flops() {
        return Ok(());
    }

    let domains: Vec<_> = m.flop_clock_domain_ports().collect();
    let mut checked_clocks = BTreeSet::new();
    let mut checked_resets = BTreeSet::new();
    for flop in &m.flops {
        let domain = m.flop_domain(flop.id);
        let Some(&(clock, reset)) = domains.get(domain as usize) else {
            return Err(ValidateError::FlopDomainOutOfBounds {
                flop: flop.id,
                domain,
                domain_count: domains.len(),
            });
        };
        if checked_clocks.insert(domain) {
            validate_flop_control_port(m, flop.id, domain, "clock", clock)?;
        }
        if flop.reset_kind != ResetKind::None && checked_resets.insert(domain) {
            validate_flop_control_port(m, flop.id, domain, "reset", reset)?;
        }
    }
    Ok(())
}

fn validate_flop_control_port(
    m: &Module,
    flop: FlopId,
    domain: u32,
    role: &'static str,
    port: Option<PortId>,
) -> Result<(), ValidateError> {
    let port = port.ok_or(ValidateError::MissingFlopControlPort { flop, domain, role })?;
    if is_one_bit_input(m, port) {
        return Ok(());
    }
    Err(ValidateError::InvalidFlopControlPort {
        flop,
        domain,
        role,
        port,
    })
}

fn is_one_bit_input(m: &Module, port: PortId) -> bool {
    m.input_port(port)
        .is_some_and(|input| input.width == 1 && input.dir == Direction::In)
}

fn validate_width_parameter_binding(
    parent: &Module,
    instance: &Instance,
    child: &Module,
) -> Result<Option<u32>, DesignValidateError> {
    let mut resolved_width = None;
    for (name, value) in &instance.param_bindings {
        let env = child
            .param_env
            .as_ref()
            .filter(|env| env.name == *name)
            .ok_or_else(|| DesignValidateError::UnknownChildParameter {
                module: parent.name.clone(),
                instance: instance.name.clone(),
                parameter: name.clone(),
            })?;
        if resolved_width.is_some() {
            return Err(DesignValidateError::DuplicateChildParameterBinding {
                module: parent.name.clone(),
                instance: instance.name.clone(),
                parameter: name.clone(),
            });
        }
        if !(env.min..=env.max).contains(value) {
            return Err(DesignValidateError::ChildParameterOutOfRange {
                module: parent.name.clone(),
                instance: instance.name.clone(),
                parameter: name.clone(),
                min: env.min,
                max: env.max,
                value: *value,
            });
        }
        resolved_width = Some(*value);
    }
    Ok(resolved_width)
}

pub fn validate_design(d: &Design) -> Result<(), DesignValidateError> {
    let mut modules = BTreeMap::new();
    for module in &d.modules {
        if modules.insert(module.name.clone(), module).is_some() {
            return Err(DesignValidateError::DuplicateModuleName(
                module.name.clone(),
            ));
        }
    }

    if !modules.contains_key(d.top.as_str()) {
        return Err(DesignValidateError::MissingTop(d.top.clone()));
    }

    let modules_view: BTreeMap<_, _> = d
        .modules
        .iter()
        .map(|module| (module.name.as_str(), module))
        .collect();

    for module in &d.modules {
        validate(module).map_err(|source| DesignValidateError::Module {
            module: module.name.clone(),
            source,
        })?;

        if let Some(profile) = &module.planned_interface_profile {
            let got_data_inputs: Vec<_> = module
                .emitted_data_input_ports_in(Some(&modules_view))
                .map(|port| port.width)
                .collect();
            if got_data_inputs != profile.data_input_widths {
                return Err(DesignValidateError::PlannedDataInputProfileMismatch {
                    module: module.name.clone(),
                    expected: profile.data_input_widths.clone(),
                    got: got_data_inputs,
                });
            }

            let got_outputs: Vec<_> = module.outputs.iter().map(|port| port.width).collect();
            if got_outputs != profile.output_widths {
                return Err(DesignValidateError::PlannedOutputProfileMismatch {
                    module: module.name.clone(),
                    expected: profile.output_widths.clone(),
                    got: got_outputs,
                });
            }
        }

        for instance in &module.instances {
            let Some(child) = modules.get(&instance.module) else {
                return Err(DesignValidateError::UnknownChildModule {
                    module: module.name.clone(),
                    instance: instance.name.clone(),
                    child: instance.module.clone(),
                });
            };

            if instance.role == InstanceRole::NoPortChild && !child.emits_no_port_list() {
                return Err(DesignValidateError::NoPortChildInterface {
                    module: module.name.clone(),
                    instance: instance.name.clone(),
                });
            }
            let width_override = validate_width_parameter_binding(module, instance, child)?;
            let resolved_child_width = |port_id: PortId, is_input: bool, template_w: u32| -> u32 {
                if let Some(width) = width_override {
                    let parameterized_ports = if is_input {
                        &child.parameterized_input_ports
                    } else {
                        &child.parameterized_output_ports
                    };
                    if parameterized_ports.contains(&port_id) {
                        return width;
                    }
                }
                template_w
            };

            let expected_inputs: BTreeMap<PortId, &Port> = child
                .emitted_input_ports_in(Some(&modules_view))
                .map(|port| (port.id, port))
                .collect();
            let mut seen_inputs = BTreeSet::new();
            for (port_id, node_id) in &instance.inputs {
                let Some(child_port) = expected_inputs.get(port_id) else {
                    return Err(DesignValidateError::UnknownChildInputPort {
                        module: module.name.clone(),
                        instance: instance.name.clone(),
                        port: *port_id,
                    });
                };
                if !seen_inputs.insert(*port_id) {
                    return Err(DesignValidateError::DuplicateChildInputBinding {
                        module: module.name.clone(),
                        instance: instance.name.clone(),
                        port: *port_id,
                    });
                }
                let got = module.nodes[*node_id as usize].width();
                let expected = resolved_child_width(*port_id, true, child_port.width);
                if got != expected {
                    return Err(DesignValidateError::ChildInputWidthMismatch {
                        module: module.name.clone(),
                        instance: instance.name.clone(),
                        port: *port_id,
                        expected,
                        got,
                    });
                }
            }
            for port_id in expected_inputs.keys() {
                if !seen_inputs.contains(port_id) {
                    return Err(DesignValidateError::MissingChildInputBinding {
                        module: module.name.clone(),
                        instance: instance.name.clone(),
                        port: *port_id,
                    });
                }
            }

            let expected_outputs: BTreeMap<PortId, &Port> =
                child.outputs.iter().map(|port| (port.id, port)).collect();
            let mut seen_outputs = BTreeSet::new();
            for node in &module.nodes {
                let Node::InstanceOutput {
                    instance: owner,
                    port,
                    width,
                } = node
                else {
                    continue;
                };
                if *owner != instance.id {
                    continue;
                }
                let Some(child_port) = expected_outputs.get(port) else {
                    return Err(DesignValidateError::UnknownChildOutputPort {
                        module: module.name.clone(),
                        instance: instance.name.clone(),
                        port: *port,
                    });
                };
                if !seen_outputs.insert(*port) {
                    return Err(DesignValidateError::DuplicateChildOutputExposure {
                        module: module.name.clone(),
                        instance: instance.name.clone(),
                        port: *port,
                    });
                }
                let expected_out = resolved_child_width(*port, false, child_port.width);
                if *width != expected_out {
                    return Err(DesignValidateError::ChildOutputWidthMismatch {
                        module: module.name.clone(),
                        instance: instance.name.clone(),
                        port: *port,
                        expected: expected_out,
                        got: *width,
                    });
                }
            }
        }
    }

    enum Mark {
        Visiting,
        Done,
    }

    fn dfs(
        module_name: &str,
        modules: &BTreeMap<String, &Module>,
        marks: &mut BTreeMap<String, Mark>,
    ) -> Result<(), DesignValidateError> {
        match marks.get(module_name) {
            Some(Mark::Done) => return Ok(()),
            Some(Mark::Visiting) => {
                return Err(DesignValidateError::CyclicHierarchy(
                    module_name.to_string(),
                ))
            }
            None => {}
        }
        marks.insert(module_name.to_string(), Mark::Visiting);
        let module = modules
            .get(module_name)
            .expect("module exists while DFSing");
        for instance in &module.instances {
            dfs(&instance.module, modules, marks)?;
        }
        marks.insert(module_name.to_string(), Mark::Done);
        Ok(())
    }

    let mut marks = BTreeMap::new();
    for module_name in modules.keys() {
        dfs(module_name, &modules, &mut marks)?;
    }

    Ok(())
}

fn node_exists(m: &Module, id: NodeId) -> bool {
    (id as usize) < m.nodes.len()
}

fn validate_flop_mux_refs(flop: &Flop, m: &Module) -> Result<(), ValidateError> {
    match &flop.mux {
        FlopMux::None => {}
        FlopMux::OneHot(arms) => {
            for arm in arms {
                for (field, node) in [("mux.data", arm.data), ("mux.sel", arm.sel)] {
                    if !node_exists(m, node) {
                        return Err(ValidateError::UndefinedFlopNode {
                            flop: flop.id,
                            field,
                            node,
                        });
                    }
                }
            }
        }
        FlopMux::Encoded { sel, data } => {
            if !node_exists(m, *sel) {
                return Err(ValidateError::UndefinedFlopNode {
                    flop: flop.id,
                    field: "mux.sel",
                    node: *sel,
                });
            }
            for node in data {
                if !node_exists(m, *node) {
                    return Err(ValidateError::UndefinedFlopNode {
                        flop: flop.id,
                        field: "mux.data",
                        node: *node,
                    });
                }
            }
        }
    }
    Ok(())
}

fn check_gate_shape(
    id: NodeId,
    op: GateOp,
    operands: &[NodeId],
    out_w: u32,
    m: &Module,
) -> Result<(), ValidateError> {
    use crate::ir::MAX_POWER_WIDTH;
    use GateOp::*;
    let w = |i: usize| m.nodes[operands[i] as usize].width();
    let arity_err = |expected: &str| ValidateError::GateArity {
        node: id,
        op,
        expected: expected.to_string(),
        got: operands.len(),
    };
    let width_overflow = || ValidateError::GateWidthOverflow { node: id, op };
    if matches!(op, Signed(_)) && (out_w == 0 || (0..operands.len()).any(|i| w(i) == 0)) {
        return Err(ValidateError::ZeroWidthSignedGate { node: id, op });
    }
    if matches!(op, Logic(_)) && (out_w == 0 || (0..operands.len()).any(|i| w(i) == 0)) {
        return Err(ValidateError::ZeroWidthLogicGate { node: id, op });
    }
    if matches!(op, Guarded(_)) && out_w == 0 {
        return Err(ValidateError::ZeroWidthGuardedGate { node: id, op });
    }
    if matches!(op, Power(_)) {
        if !(1..=MAX_POWER_WIDTH).contains(&out_w) {
            return Err(ValidateError::PowerWidth {
                node: id,
                width: out_w,
                limit: MAX_POWER_WIDTH,
            });
        }
        if let Some(env) = &m.param_env {
            if env.design_value == out_w
                && (env.min == 0
                    || !(env.min..=env.max).contains(&out_w)
                    || env.max > MAX_POWER_WIDTH)
            {
                return Err(ValidateError::PowerParamRange {
                    node: id,
                    min: env.min,
                    max: env.max,
                    width: out_w,
                    limit: MAX_POWER_WIDTH,
                });
            }
        }
    }

    match op {
        // N-arity associative operators (N >= 2). Every operand's width
        // matches the output width. N = 2 recovers the classic binary form.
        // Sub is handled separately because subtraction is not associative.
        And | Or | Xor | Add | Mul => {
            if operands.len() < 2 {
                return Err(arity_err(">= 2"));
            }
            for i in 0..operands.len() {
                if w(i) != out_w {
                    return Err(ValidateError::GateOperandWidth {
                        node: id,
                        op,
                        operand_idx: i,
                        expected: out_w,
                        got: w(i),
                    });
                }
            }
        }
        // These binary forms take two operands at the result width.
        Sub
        | Guarded(_)
        | Logic(LogicOp::Xnor)
        | Signed(SignedOp::Add | SignedOp::Subtract | SignedOp::Multiply) => {
            if operands.len() != 2 {
                return Err(arity_err("2"));
            }
            for i in 0..2 {
                if w(i) != out_w {
                    return Err(ValidateError::GateOperandWidth {
                        node: id,
                        op,
                        operand_idx: i,
                        expected: out_w,
                        got: w(i),
                    });
                }
            }
        }
        // Unary operations preserve the operand width.
        Not | Power(_) | Signed(SignedOp::Negate) => {
            if operands.len() != 1 {
                return Err(arity_err("1"));
            }
            if w(0) != out_w {
                return Err(ValidateError::GateOperandWidth {
                    node: id,
                    op,
                    operand_idx: 0,
                    expected: out_w,
                    got: w(0),
                });
            }
        }
        // Mux: [sel (1-bit), a (out_w), b (out_w)].
        Mux => {
            if operands.len() != 3 {
                return Err(arity_err("3"));
            }
            if w(0) != 1 {
                return Err(ValidateError::GateOperandWidth {
                    node: id,
                    op,
                    operand_idx: 0,
                    expected: 1,
                    got: w(0),
                });
            }
            for i in 1..3 {
                if w(i) != out_w {
                    return Err(ValidateError::GateOperandWidth {
                        node: id,
                        op,
                        operand_idx: i,
                        expected: out_w,
                        got: w(i),
                    });
                }
            }
        }
        // CaseMux: [sel (K bits), data_0, data_1, ...]. At least 2
        // data arms, each data arm width == out_w, and the number of
        // data arms must fit in the select domain.
        CaseMux => {
            let data_arms = operands.len().saturating_sub(1);
            if data_arms < 2 {
                return Err(arity_err("sel + >= 2 data arms"));
            }
            let sel_w = w(0);
            if sel_w < 1 {
                return Err(ValidateError::GateOperandWidth {
                    node: id,
                    op,
                    operand_idx: 0,
                    expected: 1,
                    got: sel_w,
                });
            }
            if sel_w < 32 {
                let max_arms = 1usize << sel_w;
                if data_arms > max_arms {
                    return Err(ValidateError::GateArity {
                        node: id,
                        op,
                        expected: format!("sel + 2..={} data arms", max_arms),
                        got: operands.len(),
                    });
                }
            }
            for i in 1..operands.len() {
                if w(i) != out_w {
                    return Err(ValidateError::GateOperandWidth {
                        node: id,
                        op,
                        operand_idx: i,
                        expected: out_w,
                        got: w(i),
                    });
                }
            }
        }
        // CasezMux: [sel (K bits), value_0, wild_0, data_0, ...].
        // At least 2 arms, each value/wild constant width == sel_w,
        // and each data arm width == out_w.
        CasezMux => {
            let tail = operands.len().saturating_sub(1);
            if tail < 6 || !tail.is_multiple_of(3) {
                return Err(arity_err("sel + >= 2 (value, wild, data) arms"));
            }
            let sel_w = w(0);
            if sel_w < 1 {
                return Err(ValidateError::GateOperandWidth {
                    node: id,
                    op,
                    operand_idx: 0,
                    expected: 1,
                    got: sel_w,
                });
            }
            for arm_base in (1..operands.len()).step_by(3) {
                for operand_idx in [arm_base, arm_base + 1] {
                    if w(operand_idx) != sel_w {
                        return Err(ValidateError::GateOperandWidth {
                            node: id,
                            op,
                            operand_idx,
                            expected: sel_w,
                            got: w(operand_idx),
                        });
                    }
                    if !matches!(
                        m.nodes[operands[operand_idx] as usize],
                        Node::Constant { .. }
                    ) {
                        return Err(ValidateError::GateArity {
                            node: id,
                            op,
                            expected: "constant pattern and wildcard operands".to_string(),
                            got: operands.len(),
                        });
                    }
                }
                let data_idx = arm_base + 2;
                if w(data_idx) != out_w {
                    return Err(ValidateError::GateOperandWidth {
                        node: id,
                        op,
                        operand_idx: data_idx,
                        expected: out_w,
                        got: w(data_idx),
                    });
                }
            }
        }
        ForFold {
            trip_count,
            chunk_width,
            ..
        } => {
            if operands.len() != 1 {
                return Err(arity_err("1"));
            }
            if trip_count < 2 {
                return Err(ValidateError::GateArity {
                    node: id,
                    op,
                    expected: "trip_count >= 2".to_string(),
                    got: operands.len(),
                });
            }
            if out_w != chunk_width {
                return Err(ValidateError::GateOutputWidth {
                    node: id,
                    op,
                    expected: chunk_width,
                    got: out_w,
                });
            }
            let expected_src_w = trip_count
                .checked_mul(chunk_width)
                .ok_or_else(width_overflow)?;
            if w(0) != expected_src_w {
                return Err(ValidateError::GateOperandWidth {
                    node: id,
                    op,
                    operand_idx: 0,
                    expected: expected_src_w,
                    got: w(0),
                });
            }
        }
        // Comparisons and logical connectives produce a single bit.
        Eq
        | Neq
        | Lt
        | Gt
        | Le
        | Ge
        | Signed(SignedOp::LessThan)
        | Logic(LogicOp::CaseEq | LogicOp::CaseNeq | LogicOp::LogicalAnd | LogicOp::LogicalOr) => {
            if operands.len() != 2 {
                return Err(arity_err("2"));
            }
            if out_w != 1 {
                return Err(ValidateError::GateOutputWidth {
                    node: id,
                    op,
                    expected: 1,
                    got: out_w,
                });
            }
            if !matches!(op, Logic(LogicOp::LogicalAnd | LogicOp::LogicalOr)) && w(0) != w(1) {
                return Err(ValidateError::GateOperandsMustMatch {
                    node: id,
                    op,
                    a_idx: 0,
                    b_idx: 1,
                    a_w: w(0),
                    b_w: w(1),
                });
            }
        }
        // Reductions: out_w == 1, 1 operand of any width.
        RedAnd
        | RedOr
        | RedXor
        | Logic(LogicOp::ReduceNand | LogicOp::ReduceNor | LogicOp::ReduceXnor) => {
            if operands.len() != 1 {
                return Err(arity_err("1"));
            }
            if out_w != 1 {
                return Err(ValidateError::GateOutputWidth {
                    node: id,
                    op,
                    expected: 1,
                    got: out_w,
                });
            }
        }
        BitQuery(query) => {
            if operands.len() != 1 {
                return Err(arity_err("1"));
            }
            if w(0) == 0 {
                return Err(ValidateError::GateOperandWidth {
                    node: id,
                    op,
                    operand_idx: 0,
                    expected: 1,
                    got: w(0),
                });
            }
            let expected = query.result_width(w(0));
            if out_w != expected {
                return Err(ValidateError::GateOutputWidth {
                    node: id,
                    op,
                    expected,
                    got: out_w,
                });
            }
        }
        // Shifts: [value (out_w), amount (any)].
        Shl | Shr | Signed(SignedOp::ShiftLeft | SignedOp::ShiftRight) => {
            if operands.len() != 2 {
                return Err(arity_err("2"));
            }
            if w(0) != out_w {
                return Err(ValidateError::GateOperandWidth {
                    node: id,
                    op,
                    operand_idx: 0,
                    expected: out_w,
                    got: w(0),
                });
            }
        }
        Signed(SignedOp::Resize) => {
            if operands.len() != 1 {
                return Err(arity_err("1"));
            }
        }
        // Slice: out_w == hi-lo+1, source wider than hi.
        Slice { hi, lo } => {
            if operands.len() != 1 {
                return Err(arity_err("1"));
            }
            if hi < lo {
                return Err(ValidateError::GateOutputWidth {
                    node: id,
                    op,
                    expected: 0,
                    got: out_w,
                });
            }
            let expected = (hi - lo).checked_add(1).ok_or_else(width_overflow)?;
            if out_w != expected {
                return Err(ValidateError::GateOutputWidth {
                    node: id,
                    op,
                    expected,
                    got: out_w,
                });
            }
            let required_source_width = hi.checked_add(1).ok_or_else(width_overflow)?;
            if w(0) < required_source_width {
                return Err(ValidateError::GateOperandWidth {
                    node: id,
                    op,
                    operand_idx: 0,
                    expected: required_source_width,
                    got: w(0),
                });
            }
        }
        // Concat: variadic, out_w == sum of operand widths.
        Concat => {
            if operands.is_empty() {
                return Err(arity_err(">= 1"));
            }
            let sum = (0..operands.len())
                .try_fold(0u32, |sum, index| sum.checked_add(w(index)))
                .ok_or_else(width_overflow)?;
            if sum != out_w {
                return Err(ValidateError::GateOutputWidth {
                    node: id,
                    op,
                    expected: sum,
                    got: out_w,
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_module() -> Module {
        Module {
            name: "m".into(),
            ..Module::default()
        }
    }

    fn add_input(m: &mut Module, name: &str, width: u32) -> (PortId, NodeId) {
        let port_id = m.inputs.len() as PortId + m.outputs.len() as PortId;
        m.inputs.push(Port {
            id: port_id,
            name: name.into(),
            width,
            dir: Direction::In,
        });
        let node_id = m.nodes.len() as NodeId;
        m.nodes.push(Node::PrimaryInput {
            port: port_id,
            width,
        });
        (port_id, node_id)
    }

    fn add_output(m: &mut Module, name: &str, width: u32, driver: NodeId) {
        let port_id = (m.inputs.len() + m.outputs.len()) as PortId;
        m.outputs.push(Port {
            id: port_id,
            name: name.into(),
            width,
            dir: Direction::Out,
        });
        m.drives.push((port_id, driver));
    }

    fn gate_shape_fixture(op: GateOp, operand_widths: &[u32], width: u32) -> (Module, NodeId) {
        let mut m = empty_module();
        let operands = operand_widths
            .iter()
            .enumerate()
            .map(|(index, &width)| add_input(&mut m, &format!("input_{index}"), width).1)
            .collect();
        let gate = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op,
            operands,
            width,
            deps: DepSet::new(),
        });
        add_output(&mut m, "output", width, gate);
        (m, gate)
    }

    #[test]
    fn derived_gate_widths_reject_unrepresentable_sizes() {
        let max = u32::MAX;
        let cases: [(GateOp, &[u32], u32); 4] = [
            (GateOp::Slice { hi: max, lo: 0 }, &[max], max),
            (GateOp::Slice { hi: max, lo: max }, &[max], 1),
            (GateOp::Concat, &[max, 1], 1),
            (
                GateOp::ForFold {
                    kind: ForFoldKind::Add,
                    trip_count: 2,
                    chunk_width: max,
                },
                &[max],
                max,
            ),
        ];
        for (op, operand_widths, width) in cases {
            let (m, gate) = gate_shape_fixture(op, operand_widths, width);
            let error = validate(&m).expect_err("unrepresentable gate width must be rejected");
            assert!(
                matches!(error, ValidateError::GateWidthOverflow { node, op: got } if node == gate && got == op),
                "unexpected error for {op:?}: {error:?}"
            );
        }
    }

    #[test]
    fn derived_gate_widths_accept_representable_sizes() {
        let max = u32::MAX;
        let cases: [(GateOp, &[u32], u32); 3] = [
            (GateOp::Slice { hi: max - 1, lo: 0 }, &[max], max),
            (GateOp::Concat, &[max - 1, 1], max),
            (
                GateOp::ForFold {
                    kind: ForFoldKind::Add,
                    trip_count: 2,
                    chunk_width: max / 2,
                },
                &[max - 1],
                max / 2,
            ),
        ];
        for (op, operand_widths, width) in cases {
            let (m, _) = gate_shape_fixture(op, operand_widths, width);
            validate(&m).unwrap_or_else(|error| panic!("valid {op:?} rejected: {error}"));
        }
    }

    #[test]
    fn bit_query_gates_check_arity_and_natural_result_width() {
        use crate::ir::BitQueryOp;
        let mut m = Module::default();
        let (_, operand) = add_input(&mut m, "data", 8);
        for (query, width) in [
            (BitQueryOp::CountOnes, 4),
            (BitQueryOp::OneHot, 1),
            (BitQueryOp::OneHot0, 1),
        ] {
            let op = GateOp::BitQuery(query);
            assert!(check_gate_shape(1, op, &[operand], width, &m).is_ok());
            assert!(matches!(
                check_gate_shape(1, op, &[], width, &m),
                Err(ValidateError::GateArity { .. })
            ));
            assert!(matches!(
                check_gate_shape(1, op, &[operand], width + 1, &m),
                Err(ValidateError::GateOutputWidth { .. })
            ));
        }
        assert_eq!(BitQueryOp::CountOnes.evaluate(0xff), 8);
        assert_eq!(BitQueryOp::OneHot.evaluate(0), 0);
        assert_eq!(BitQueryOp::OneHot0.evaluate(0), 1);
        assert_eq!(BitQueryOp::OneHot.evaluate(0x10), 1);
        assert_eq!(BitQueryOp::OneHot0.evaluate(0x11), 0);
    }

    #[test]
    fn extended_logic_gate_shapes_check_arity_and_width() {
        use LogicOp::*;

        let mut m = empty_module();
        let (_, a) = add_input(&mut m, "a", 4);
        let (_, b) = add_input(&mut m, "b", 4);
        let (_, c) = add_input(&mut m, "c", 3);
        let (_, empty) = add_input(&mut m, "empty", 0);
        let check = |op, operands: &[NodeId], width| {
            check_gate_shape(4, GateOp::Logic(op), operands, width, &m)
        };

        assert!(check(LogicalAnd, &[a, c], 1).is_ok());
        assert!(check(CaseEq, &[a, b], 1).is_ok());
        assert!(check(ReduceXnor, &[a], 1).is_ok());
        assert!(check(Xnor, &[a, b], 4).is_ok());
        assert!(matches!(
            check(LogicalOr, &[a, c], 3),
            Err(ValidateError::GateOutputWidth { .. })
        ));
        assert!(matches!(
            check(CaseNeq, &[a, c], 1),
            Err(ValidateError::GateOperandsMustMatch { .. })
        ));
        assert!(matches!(
            check(ReduceNor, &[a, c], 1),
            Err(ValidateError::GateArity { .. })
        ));
        assert!(matches!(
            check(Xnor, &[a, b], 1),
            Err(ValidateError::GateOperandWidth { .. })
        ));
        assert!(matches!(
            check(ReduceNand, &[empty], 1),
            Err(ValidateError::ZeroWidthLogicGate { .. })
        ));
    }

    #[test]
    fn signed_gate_shapes_check_arity_and_width() {
        let mut m = empty_module();
        let (_, value) = add_input(&mut m, "value", 4);
        let (_, other_width) = add_input(&mut m, "other_width", 3);
        let (_, empty) = add_input(&mut m, "empty", 0);
        let resize = GateOp::Signed(SignedOp::Resize);
        let compare = GateOp::Signed(SignedOp::LessThan);
        let shift = GateOp::Signed(SignedOp::ShiftRight);

        assert!(check_gate_shape(3, resize, &[value], 3, &m).is_ok());
        assert!(check_gate_shape(3, resize, &[value], 5, &m).is_ok());
        assert!(check_gate_shape(3, shift, &[value, other_width], 4, &m).is_ok());
        assert!(matches!(
            check_gate_shape(3, resize, &[empty], 5, &m),
            Err(ValidateError::ZeroWidthSignedGate { .. })
        ));
        assert!(matches!(
            check_gate_shape(3, compare, &[value, other_width], 1, &m),
            Err(ValidateError::GateOperandsMustMatch { .. })
        ));
        assert!(matches!(
            check_gate_shape(3, compare, &[value], 1, &m),
            Err(ValidateError::GateArity { .. })
        ));
        assert!(matches!(
            check_gate_shape(3, shift, &[value, other_width], 5, &m),
            Err(ValidateError::GateOperandWidth { .. })
        ));
    }

    #[test]
    fn guarded_division_requires_two_result_width_operands() {
        use crate::ir::GuardedOp;

        let mut m = empty_module();
        let (_, word) = add_input(&mut m, "word", 4);
        let (_, short) = add_input(&mut m, "short", 3);
        let (_, empty) = add_input(&mut m, "empty", 0);
        for op in [GuardedOp::Divide, GuardedOp::Remainder] {
            let op = GateOp::Guarded(op);
            assert!(check_gate_shape(3, op, &[word, word], 4, &m).is_ok());
            assert!(matches!(
                check_gate_shape(3, op, &[word], 4, &m),
                Err(ValidateError::GateArity { .. })
            ));
            assert!(matches!(
                check_gate_shape(3, op, &[word, short], 4, &m),
                Err(ValidateError::GateOperandWidth { operand_idx: 1, .. })
            ));
            assert!(matches!(
                check_gate_shape(3, op, &[empty, empty], 0, &m),
                Err(ValidateError::ZeroWidthGuardedGate { .. })
            ));
        }
    }

    #[test]
    fn power_requires_one_operand_and_bounded_concrete_or_symbolic_width() {
        use crate::ir::{ParamEnv, PowerExponent};

        let mut m = empty_module();
        let (_, word) = add_input(&mut m, "word", 8);
        let (_, wide) = add_input(&mut m, "wide", 9);
        let op = GateOp::Power(PowerExponent::Square);
        assert!(check_gate_shape(2, op, &[word], 8, &m).is_ok());
        assert!(matches!(
            check_gate_shape(2, op, &[word, word], 8, &m),
            Err(ValidateError::GateArity { .. })
        ));
        assert!(matches!(
            check_gate_shape(2, op, &[word], 7, &m),
            Err(ValidateError::GateOperandWidth { .. })
        ));
        assert!(matches!(
            check_gate_shape(2, op, &[wide], 9, &m),
            Err(ValidateError::PowerWidth { .. })
        ));

        m.param_env = Some(ParamEnv {
            name: "W".into(),
            min: 2,
            max: 9,
            design_value: 8,
        });
        assert!(matches!(
            check_gate_shape(2, op, &[word], 8, &m),
            Err(ValidateError::PowerParamRange { .. })
        ));
        m.param_env.as_mut().unwrap().max = 8;
        assert!(check_gate_shape(2, op, &[word], 8, &m).is_ok());
    }

    fn add_and(m: &mut Module, a: NodeId, b: NodeId, width: u32, deps: DepSet) -> NodeId {
        let id = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::And,
            operands: vec![a, b],
            width,
            deps,
        });
        id
    }

    fn add_flop(m: &mut Module, width: u32, q: NodeId, d: Option<NodeId>) -> FlopId {
        let flop_id = m.flops.len() as FlopId;
        m.flops.push(Flop {
            id: flop_id,
            width,
            d,
            q,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        flop_id
    }

    fn flop_module() -> Module {
        let mut m = empty_module();
        let (clock, _) = add_input(&mut m, "clk", 1);
        let (reset, _) = add_input(&mut m, "rst_n", 1);
        let (_, d) = add_input(&mut m, "data_i", 4);
        let q = m.nodes.len() as NodeId;
        m.nodes.push(Node::FlopQ { flop: 0, width: 4 });
        add_flop(&mut m, 4, q, Some(d));
        add_output(&mut m, "data_o", 4, q);
        m.clock = Some(clock);
        m.reset = Some(reset);
        m
    }

    fn fsm_module() -> Module {
        let mut m = empty_module();
        let (clock, _) = add_input(&mut m, "clk", 1);
        let (reset, _) = add_input(&mut m, "rst_n", 1);
        let (_, sel) = add_input(&mut m, "sel", 1);
        m.clock = Some(clock);
        m.reset = Some(reset);
        m.fsms.push(Fsm {
            id: 0,
            num_states: 2,
            encoding: FsmEncoding::Binary,
            sel,
            sel_width: 1,
            transitions: vec![vec![0, 1], vec![1, 0]],
            outputs: vec![0, 1],
            out_width: 1,
            mealy_outputs: None,
        });
        let out = m.nodes.len() as NodeId;
        m.nodes.push(Node::FsmOut { fsm: 0, width: 1 });
        add_output(&mut m, "out", 1, out);
        m
    }

    #[test]
    fn rejects_fsm_transition_row_size_outside_host_range() {
        let mut m = fsm_module();
        validate(&m).expect("valid FSM with two entries per row must pass");
        for (width, expected) in [
            (
                usize::BITS - 1,
                "each transition row must have 1<<sel_width entries",
            ),
            (usize::BITS, "transition row size cannot be represented"),
        ] {
            m.fsms[0].sel_width = width;
            let Node::PrimaryInput {
                port,
                width: input_width,
            } = &mut m.nodes[m.fsms[0].sel as usize]
            else {
                panic!("FSM fixture selector must be a primary input");
            };
            *input_width = width;
            m.inputs[*port as usize].width = width;

            let error = validate(&m).expect_err("oversized transition row must be rejected");
            assert!(
                matches!(error, ValidateError::BadFsm { fsm: 0, reason } if reason == expected),
                "unexpected error for selector width {width}: {error:?}"
            );
        }
    }

    fn assert_bad_fsm(m: &Module, expected_id: FsmId, expected_reason: &str) {
        let error = validate(m).expect_err(expected_reason);
        assert!(
            matches!(error, ValidateError::BadFsm { fsm, reason } if fsm == expected_id && reason == expected_reason),
            "expected FSM {expected_id} to report {expected_reason:?}, got {error:?}"
        );
    }

    #[test]
    fn rejects_fsm_slot_and_zero_dimensions() {
        let mut m = fsm_module();
        validate(&m).expect("valid FSM slot and dimensions must pass");
        m.fsms[0].id = 1;
        assert_bad_fsm(&m, 1, "fsm table slot id mismatch");

        m.fsms[0].id = 0;
        m.fsms[0].num_states = 0;
        assert_bad_fsm(&m, 0, "num_states must be >= 1");

        m.fsms[0].num_states = 2;
        m.fsms[0].sel_width = 0;
        assert_bad_fsm(&m, 0, "sel_width and out_width must be >= 1");

        m.fsms[0].sel_width = 1;
        m.fsms[0].out_width = 0;
        assert_bad_fsm(&m, 0, "sel_width and out_width must be >= 1");
    }

    #[test]
    fn rejects_fsm_selector_width_mismatch() {
        let mut m = fsm_module();
        let (_, wrong_width) = add_input(&mut m, "wide_sel", 2);
        validate(&m).expect("the fixture with its original selector must pass");
        m.fsms[0].sel = wrong_width;
        assert!(matches!(
            validate(&m),
            Err(ValidateError::FsmSelWidthMismatch {
                fsm: 0,
                node,
                got: 2,
                expected: 1,
            }) if node == wrong_width
        ));
    }

    #[test]
    fn rejects_fsm_transition_row_count_and_targets() {
        let mut m = fsm_module();
        validate(&m).expect("valid FSM transitions must pass");
        m.fsms[0].transitions = vec![vec![0, 1]];
        assert_bad_fsm(&m, 0, "transitions table must have one row per state");

        m.fsms[0].transitions = vec![vec![0, 2], vec![1, 0]];
        assert_bad_fsm(&m, 0, "transition target out of range");
    }

    #[test]
    fn rejects_fsm_moore_output_count_and_value_width() {
        let mut m = fsm_module();
        validate(&m).expect("valid Moore outputs must pass");
        m.fsms[0].outputs = vec![0];
        assert_bad_fsm(&m, 0, "outputs must have one value per state");

        m.fsms[0].outputs = vec![0, 2];
        assert_bad_fsm(&m, 0, "output value exceeds out_width");
    }

    #[test]
    fn rejects_fsm_mealy_output_shape_and_value_width() {
        let mut m = fsm_module();
        m.fsms[0].mealy_outputs = Some(vec![vec![0, 1], vec![1, 0]]);
        validate(&m).expect("valid Mealy outputs must pass");

        m.fsms[0].mealy_outputs = Some(vec![vec![0, 1]]);
        assert_bad_fsm(&m, 0, "mealy_outputs must have one row per state");

        m.fsms[0].mealy_outputs = Some(vec![vec![0], vec![1, 0]]);
        assert_bad_fsm(
            &m,
            0,
            "each mealy_outputs row must have 1<<sel_width entries",
        );

        m.fsms[0].mealy_outputs = Some(vec![vec![0, 2], vec![1, 0]]);
        assert_bad_fsm(&m, 0, "mealy output value exceeds out_width");
    }

    #[test]
    fn rejects_fsm_output_node_width_mismatch() {
        let mut m = fsm_module();
        validate(&m).expect("FSM output node with the declared width must pass");
        let (_, output) = m.drives[0];
        let Node::FsmOut { width, .. } = &mut m.nodes[output as usize] else {
            panic!("the FSM fixture output must be driven by an FSM output node");
        };
        *width = 2;
        m.outputs[0].width = 2;

        assert!(matches!(
            validate(&m),
            Err(ValidateError::FsmOutWidthMismatch {
                node,
                fsm: 0,
                got: 2,
                expected: 1,
            }) if node == output
        ));
    }

    #[test]
    fn rejects_undefined_fsm_selector_and_output_owner() {
        let mut m = fsm_module();
        validate(&m).expect("existing FSM selector and output owner must pass");
        let missing_selector = m.nodes.len() as NodeId;
        let selector = std::mem::replace(&mut m.fsms[0].sel, missing_selector);
        assert!(matches!(
            validate(&m),
            Err(ValidateError::UndefinedFsmSel { fsm: 0, node }) if node == missing_selector
        ));

        m.fsms[0].sel = selector;
        let (_, output) = m.drives[0];
        let missing_owner = m.fsms.len() as FsmId;
        let Node::FsmOut { fsm, .. } = &mut m.nodes[output as usize] else {
            panic!("the FSM fixture output must be driven by an FSM output node");
        };
        *fsm = missing_owner;
        assert!(matches!(
            validate(&m),
            Err(ValidateError::DanglingFsmOut { node, fsm })
                if node == output && fsm == missing_owner
        ));
    }

    fn minimal_valid_module() -> Module {
        let mut m = empty_module();
        let (p_a, n_a) = add_input(&mut m, "a", 4);
        let (p_b, n_b) = add_input(&mut m, "b", 4);
        let deps = DepSet::union(&[&DepSet::from_port(p_a), &DepSet::from_port(p_b)]);
        let n_and = add_and(&mut m, n_a, n_b, 4, deps);
        add_output(&mut m, "o", 4, n_and);
        m
    }

    #[test]
    fn accepts_minimal_valid_module() {
        let m = minimal_valid_module();
        validate(&m).expect("valid module must pass");
    }

    #[test]
    fn rejects_undefined_gate_operand() {
        let mut m = minimal_valid_module();
        validate(&m).expect("valid AND gate must pass");
        let (_, gate) = m.drives[0];
        let missing = m.nodes.len() as NodeId;
        let Node::Gate { operands, .. } = &mut m.nodes[gate as usize] else {
            panic!("the fixture output must be driven by a gate");
        };
        operands[1] = missing;

        assert!(matches!(
            validate(&m),
            Err(ValidateError::UndefinedOperand(node, operand)) if node == gate && operand == missing
        ));
    }

    #[test]
    fn rejects_missing_or_duplicate_output_drives() {
        let mut m = minimal_valid_module();
        validate(&m).expect("one drive must pass");
        let drive = m.drives[0];
        m.drives.clear();
        assert!(matches!(
            validate(&m),
            Err(ValidateError::DriveCount(port, 0)) if port == drive.0
        ));

        m.drives.extend([drive, drive]);
        assert!(matches!(
            validate(&m),
            Err(ValidateError::DriveCount(port, 2)) if port == drive.0
        ));
    }

    #[test]
    fn accepts_equivalent_constant_output_representations() {
        let mut prefix = empty_module();
        let (input, _) = add_input(&mut prefix, "unrelated", 1);
        let (zero, _) = prefix.intern_constant(1, 0);
        let (one, _) = prefix.intern_constant(1, 1);
        let check_output = |root| {
            let mut m = prefix.clone();
            let driver = m.nodes.len() as NodeId;
            m.nodes.push(root);
            add_output(&mut m, "data", 2, driver);
            validate(&m).expect("caller-built constant output is valid");
            let design = Design {
                top: m.name.clone(),
                modules: vec![m],
            };
            validate_design(&design).expect("the design accepts the same output");
            crate::metrics::semantic_module_proof_with_modules(&design.modules[0], &BTreeMap::new())
                .expect("the fixture fits the proof budget")
        };

        let literal = check_output(Node::Constant { width: 2, value: 1 });
        for deps in [DepSet::new(), DepSet::from_port(input)] {
            let expression = check_output(Node::Gate {
                op: GateOp::Concat,
                operands: vec![zero, one],
                width: 2,
                deps,
            });
            assert_eq!(literal, expression);
        }
    }

    #[test]
    fn rejects_undefined_drive_root() {
        let mut m = empty_module();
        add_output(&mut m, "o", 4, 99);
        let err = validate(&m).expect_err("undefined drive root must be rejected");
        assert!(matches!(err, ValidateError::UndefinedDriveRoot { .. }));
    }

    #[test]
    fn validates_required_implicit_flop_controls() {
        let mut m = flop_module();
        validate(&m).expect("implicit asynchronous clock and reset must validate");
        let clock = m.clock.take();
        assert!(matches!(
            validate(&m),
            Err(ValidateError::MissingFlopControlPort {
                flop: 0,
                domain: 0,
                role: "clock",
            })
        ));
        m.clock = clock;
        m.reset = None;
        for kind in [ResetKind::Async, ResetKind::Sync] {
            m.flops[0].reset_kind = kind;
            assert!(matches!(
                validate(&m),
                Err(ValidateError::MissingFlopControlPort {
                    flop: 0,
                    domain: 0,
                    role: "reset",
                })
            ));
        }
        m.flops[0].reset_kind = ResetKind::None;
        validate(&m).expect("an implicit clock suffices for a resetless flop");

        let q = m.nodes.len() as NodeId;
        let d = m.flops[0].d;
        m.nodes.push(Node::FlopQ { flop: 1, width: 4 });
        add_flop(&mut m, 4, q, d);
        add_output(&mut m, "second_o", 4, q);
        assert!(matches!(
            validate(&m),
            Err(ValidateError::MissingFlopControlPort {
                flop: 1,
                domain: 0,
                role: "reset",
            })
        ));
    }

    #[test]
    fn active_high_metadata_requires_a_declared_one_bit_reset_input() {
        let mut m = flop_module();
        m.active_high_reset_ports.insert(m.reset.unwrap());
        validate(&m).expect("implicit active-high reset must validate");

        let mut wrapper = empty_module();
        let (port, _) = add_input(&mut wrapper, "control", 1);
        wrapper.active_high_reset_ports.insert(port);
        assert!(matches!(
            validate(&wrapper),
            Err(ValidateError::InvalidActiveHighResetPort { port: bad }) if bad == port
        ));
        wrapper.reset = Some(port);
        validate(&wrapper).expect("a wrapper may declare its reset polarity");
        wrapper.inputs[0].width = 2;
        assert!(matches!(
            validate(&wrapper),
            Err(ValidateError::InvalidActiveHighResetPort { port: bad }) if bad == port
        ));
    }

    #[test]
    fn falling_edge_metadata_requires_a_declared_one_bit_clock_input() {
        let mut m = flop_module();
        m.falling_edge_clock_ports.insert(m.clock.unwrap());
        validate(&m).expect("implicit falling-edge clock must validate");

        let mut wrapper = empty_module();
        let (port, _) = add_input(&mut wrapper, "control", 1);
        wrapper.falling_edge_clock_ports.insert(port);
        assert!(matches!(
            validate(&wrapper),
            Err(ValidateError::InvalidFallingEdgeClockPort { port: bad }) if bad == port
        ));
        wrapper.clock = Some(port);
        validate(&wrapper).expect("a wrapper may declare its clock edge");
        wrapper.inputs[0].width = 2;
        assert!(matches!(
            validate(&wrapper),
            Err(ValidateError::InvalidFallingEdgeClockPort { port: bad }) if bad == port
        ));
    }

    #[test]
    fn rejects_bad_used_domain_indices_and_control_inputs() {
        let mut m = flop_module();
        let domain = ClockDomain {
            clk: m.clock.take().unwrap(),
            rst_n: m.reset.take().unwrap(),
            name: "primary".into(),
        };
        m.clock_domains.push(domain.clone());
        validate(&m).expect("an explicit domain supplies both control ports");

        m.flop_domains.insert(0, 1);
        assert!(matches!(
            validate(&m),
            Err(ValidateError::FlopDomainOutOfBounds {
                flop: 0,
                domain: 1,
                domain_count: 1,
            })
        ));
        m.flop_domains.clear();
        m.clock_domains[0].clk = 99;
        assert!(matches!(
            validate(&m),
            Err(ValidateError::InvalidFlopControlPort {
                flop: 0,
                domain: 0,
                role: "clock",
                port: 99,
            })
        ));
        m.clock_domains[0].clk = domain.clk;
        let data_port = m.inputs.iter().find(|port| port.width == 4).unwrap().id;
        m.clock_domains[0].rst_n = data_port;
        let design = Design {
            top: m.name.clone(),
            modules: vec![m],
        };
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::Module {
                source: ValidateError::InvalidFlopControlPort {
                    flop: 0,
                    domain: 0,
                    role: "reset",
                    port,
                },
                ..
            }) if port == data_port
        ));
    }

    #[test]
    fn rejects_flop_id_mismatch() {
        let mut m = empty_module();
        m.nodes.push(Node::FlopQ { flop: 0, width: 4 });
        let flop_id = add_flop(&mut m, 4, 0, Some(0));
        m.flops[flop_id as usize].id = 7;
        add_output(&mut m, "o", 4, 0);
        let err = validate(&m).expect_err("flop ids must stay dense and canonical");
        assert!(matches!(err, ValidateError::FlopIdMismatch { .. }));
    }

    #[test]
    fn rejects_flop_missing_d() {
        let mut m = empty_module();
        m.nodes.push(Node::FlopQ { flop: 0, width: 4 });
        add_flop(&mut m, 4, 0, None);
        add_output(&mut m, "o", 4, 0);
        let err = validate(&m).expect_err("flop without D must be rejected");
        assert!(matches!(err, ValidateError::FlopMissingD(..)));
    }

    #[test]
    fn rejects_undefined_flop_d_and_q() {
        let mut m = flop_module();
        validate(&m).expect("defined flop D and Q must pass");
        let missing = m.nodes.len() as NodeId;
        let d = m.flops[0].d.replace(missing);
        assert!(matches!(
            validate(&m),
            Err(ValidateError::UndefinedFlopNode { flop: 0, field: "d", node }) if node == missing
        ));

        m.flops[0].d = d;
        m.flops[0].q = missing;
        assert!(matches!(
            validate(&m),
            Err(ValidateError::UndefinedFlopNode { flop: 0, field: "q", node }) if node == missing
        ));
    }

    #[test]
    fn rejects_flop_q_that_is_not_a_flopq_node() {
        let mut m = empty_module();
        m.nodes.push(Node::Constant { width: 4, value: 0 }); // node 0
        add_flop(&mut m, 4, 0, Some(0));
        add_output(&mut m, "o", 4, 0);
        let err = validate(&m).expect_err("flop q must point at a FlopQ node");
        assert!(matches!(err, ValidateError::FlopQNotNode { .. }));
    }

    #[test]
    fn rejects_flop_q_backref_mismatch() {
        let mut m = empty_module();
        m.nodes.push(Node::FlopQ { flop: 1, width: 4 });
        add_flop(&mut m, 4, 0, Some(0));
        add_output(&mut m, "o", 4, 0);
        let err = validate(&m).expect_err("flop q backref must match owner flop");
        assert!(matches!(err, ValidateError::FlopQBackrefMismatch { .. }));
    }

    #[test]
    fn rejects_flop_q_width_mismatch() {
        let mut m = empty_module();
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 });
        add_flop(&mut m, 4, 0, Some(0));
        add_output(&mut m, "o", 4, 0);
        let err = validate(&m).expect_err("flop q width must match flop width");
        assert!(matches!(err, ValidateError::FlopQWidthMismatch { .. }));
    }

    #[test]
    fn rejects_noncanonical_flopq_node() {
        let mut m = empty_module();
        m.nodes.push(Node::FlopQ { flop: 0, width: 4 }); // canonical q: node 0
        add_flop(&mut m, 4, 0, Some(0));
        m.nodes.push(Node::FlopQ { flop: 0, width: 4 }); // stale duplicate q: node 1
        add_output(&mut m, "o", 4, 1);
        let err = validate(&m).expect_err("duplicate stale FlopQ must be rejected");
        assert!(matches!(err, ValidateError::NonCanonicalFlopQ { .. }));
    }

    #[test]
    fn rejects_flopq_node_width_mismatch() {
        let mut m = empty_module();
        m.nodes.push(Node::FlopQ { flop: 0, width: 4 }); // canonical q
        add_flop(&mut m, 4, 0, Some(0));
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // stale duplicate with wrong width
        add_output(&mut m, "o", 8, 1);
        let err = validate(&m).expect_err("FlopQ node width must match owning flop width");
        assert!(matches!(err, ValidateError::FlopNodeWidthMismatch { .. }));
    }

    #[test]
    fn rejects_dangling_flopq_node() {
        let mut m = empty_module();
        m.nodes.push(Node::FlopQ { flop: 9, width: 4 });
        add_output(&mut m, "o", 4, 0);
        let err = validate(&m).expect_err("FlopQ must reference a real flop");
        assert!(matches!(err, ValidateError::DanglingFlopQ { .. }));
    }

    #[test]
    fn rejects_flop_mux_reference_to_undefined_node() {
        let mut m = empty_module();
        m.nodes.push(Node::FlopQ { flop: 0, width: 4 }); // q
        m.nodes.push(Node::Constant { width: 1, value: 1 }); // valid sel
        let flop_id = add_flop(&mut m, 4, 0, Some(0));
        m.flops[flop_id as usize].mux = FlopMux::OneHot(vec![MuxArm { data: 99, sel: 1 }]);
        add_output(&mut m, "o", 4, 0);
        let err = validate(&m).expect_err("flop mux refs must point at live nodes");
        assert!(matches!(err, ValidateError::UndefinedFlopNode { .. }));
    }

    #[test]
    fn rejects_undefined_encoded_flop_mux_references() {
        let mut m = flop_module();
        let (sel, _) = m.intern_constant(1, 0);
        let d = m.flops[0].d.expect("the flop fixture has a D node");
        m.flops[0].mux = FlopMux::Encoded {
            sel,
            data: vec![d, d],
        };
        validate(&m).expect("defined encoded mux operands must pass");
        let missing = m.nodes.len() as NodeId;

        m.flops[0].mux = FlopMux::Encoded {
            sel: missing,
            data: vec![d, d],
        };
        assert!(matches!(
            validate(&m),
            Err(ValidateError::UndefinedFlopNode { flop: 0, field: "mux.sel", node })
                if node == missing
        ));

        m.flops[0].mux = FlopMux::Encoded {
            sel,
            data: vec![d, missing],
        };
        assert!(matches!(
            validate(&m),
            Err(ValidateError::UndefinedFlopNode { flop: 0, field: "mux.data", node })
                if node == missing
        ));
    }

    #[test]
    fn rejects_and_operand_width_mismatch() {
        let mut m = empty_module();
        let (p_a, n_a) = add_input(&mut m, "a", 4);
        let (p_b, n_b) = add_input(&mut m, "b", 8); // wrong width
        let deps = DepSet::union(&[&DepSet::from_port(p_a), &DepSet::from_port(p_b)]);
        let n_and = add_and(&mut m, n_a, n_b, 4, deps);
        add_output(&mut m, "o", 4, n_and);
        let err = validate(&m).expect_err("width mismatch must be rejected");
        assert!(matches!(err, ValidateError::GateOperandWidth { .. }));
    }

    fn gate_operands_mut(m: &mut Module, gate: NodeId) -> &mut Vec<NodeId> {
        let Node::Gate { operands, .. } = &mut m.nodes[gate as usize] else {
            panic!("the fixture node must be a gate");
        };
        operands
    }

    fn assert_gate_arity_error(
        m: &Module,
        gate: NodeId,
        expected_op: GateOp,
        expected: &str,
        count: usize,
    ) {
        let error = validate(m).expect_err("invalid operand count must be rejected");
        assert!(
            matches!(
                error,
                ValidateError::GateArity { node, op, expected: ref requirement, got }
                    if node == gate && op == expected_op && requirement == expected && got == count
            ),
            "unexpected operand-count error for {expected_op:?}: {error:?}"
        );
    }

    fn assert_gate_operand_width_error(
        m: &Module,
        gate: NodeId,
        expected_op: GateOp,
        index: usize,
        expected_width: u32,
        actual_width: u32,
    ) {
        let error = validate(m).expect_err("invalid operand width must be rejected");
        assert!(
            matches!(
                error,
                ValidateError::GateOperandWidth { node, op, operand_idx, expected, got }
                    if node == gate && op == expected_op && operand_idx == index
                        && expected == expected_width && got == actual_width
            ),
            "unexpected width error for {expected_op:?} operand {index}: {error:?}"
        );
    }

    fn assert_gate_output_width_error(
        m: &Module,
        gate: NodeId,
        expected_op: GateOp,
        expected_width: u32,
        actual_width: u32,
    ) {
        let error = validate(m).expect_err("invalid gate result width must be rejected");
        assert!(
            matches!(
                error,
                ValidateError::GateOutputWidth { node, op, expected, got }
                    if node == gate && op == expected_op
                        && expected == expected_width && got == actual_width
            ),
            "unexpected result width error for {expected_op:?}: {error:?}"
        );
    }

    #[test]
    fn rejects_for_fold_operand_count_and_dimensions() {
        let op = GateOp::ForFold {
            kind: ForFoldKind::Add,
            trip_count: 2,
            chunk_width: 4,
        };
        let (mut m, gate) = gate_shape_fixture(op, &[8], 4);
        validate(&m).expect("packed source with two four-bit chunks must pass");
        gate_operands_mut(&mut m, gate).clear();
        assert_gate_arity_error(&m, gate, op, "1", 0);

        let single_chunk = GateOp::ForFold {
            kind: ForFoldKind::Add,
            trip_count: 1,
            chunk_width: 4,
        };
        let (m, gate) = gate_shape_fixture(single_chunk, &[4], 4);
        assert_gate_arity_error(&m, gate, single_chunk, "trip_count >= 2", 1);

        let (m, gate) = gate_shape_fixture(op, &[8], 3);
        assert_gate_output_width_error(&m, gate, op, 4, 3);

        let (m, gate) = gate_shape_fixture(op, &[7], 4);
        assert_gate_operand_width_error(&m, gate, op, 0, 8, 7);
    }

    #[test]
    fn rejects_reduction_result_width_and_empty_bit_query_input() {
        let reduction = GateOp::RedAnd;
        let (m, _) = gate_shape_fixture(reduction, &[8], 1);
        validate(&m).expect("one-bit reduction result must pass");
        let (m, gate) = gate_shape_fixture(reduction, &[8], 2);
        assert_gate_output_width_error(&m, gate, reduction, 1, 2);

        let query = GateOp::BitQuery(BitQueryOp::CountOnes);
        let (m, _) = gate_shape_fixture(query, &[1], 1);
        validate(&m).expect("one-bit population count input and result must pass");
        let (m, gate) = gate_shape_fixture(query, &[0], 1);
        assert_gate_operand_width_error(&m, gate, query, 0, 1, 0);
    }

    #[test]
    fn rejects_shift_and_signed_resize_operand_counts() {
        let shift = GateOp::Shl;
        let (mut m, gate) = gate_shape_fixture(shift, &[8, 3], 8);
        validate(&m).expect("shift with a value and amount must pass");
        gate_operands_mut(&mut m, gate).truncate(1);
        assert_gate_arity_error(&m, gate, shift, "2", 1);

        let resize = GateOp::Signed(SignedOp::Resize);
        let (mut m, gate) = gate_shape_fixture(resize, &[4], 8);
        validate(&m).expect("signed resize with one source must pass");
        gate_operands_mut(&mut m, gate).clear();
        assert_gate_arity_error(&m, gate, resize, "1", 0);
    }

    #[test]
    fn rejects_slice_operand_count_bounds_and_result_width() {
        let slice = GateOp::Slice { hi: 3, lo: 2 };
        let (mut m, gate) = gate_shape_fixture(slice, &[8], 2);
        validate(&m).expect("two-bit slice of an eight-bit source must pass");
        gate_operands_mut(&mut m, gate).clear();
        assert_gate_arity_error(&m, gate, slice, "1", 0);

        let reversed = GateOp::Slice { hi: 2, lo: 3 };
        let (m, gate) = gate_shape_fixture(reversed, &[8], 2);
        assert_gate_output_width_error(&m, gate, reversed, 0, 2);

        let (m, gate) = gate_shape_fixture(slice, &[8], 3);
        assert_gate_output_width_error(&m, gate, slice, 2, 3);
    }

    #[test]
    fn rejects_concat_with_no_operands() {
        let (mut m, gate) = gate_shape_fixture(GateOp::Concat, &[4, 4], 8);
        validate(&m).expect("two four-bit operands must make an eight-bit concat");
        gate_operands_mut(&mut m, gate).clear();
        assert_gate_arity_error(&m, gate, GateOp::Concat, ">= 1", 0);
    }

    fn mux_fixture(selector_width: u32) -> (Module, NodeId, NodeId) {
        let mut m = empty_module();
        let (p_a, n_a) = add_input(&mut m, "a", 4);
        let (p_b, n_b) = add_input(&mut m, "b", 4);
        let (p_s, n_s) = add_input(&mut m, "s", selector_width);
        let deps = DepSet::union(&[
            &DepSet::from_port(p_a),
            &DepSet::from_port(p_b),
            &DepSet::from_port(p_s),
        ]);
        let mux_id = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::Mux,
            operands: vec![n_s, n_a, n_b],
            width: 4,
            deps,
        });
        add_output(&mut m, "o", 4, mux_id);
        (m, mux_id, n_s)
    }

    #[test]
    fn rejects_mux_non_1bit_selector() {
        let (m, _, _) = mux_fixture(4);
        let err = validate(&m).expect_err("non-1-bit mux selector must be rejected");
        assert!(matches!(err, ValidateError::GateOperandWidth { .. }));
    }

    #[test]
    fn rejects_mux_operand_count_and_data_width() {
        let (mut m, mux, selector) = mux_fixture(1);
        validate(&m).expect("valid plain mux must pass");
        gate_operands_mut(&mut m, mux).truncate(2);
        assert_gate_arity_error(&m, mux, GateOp::Mux, "3", 2);

        gate_operands_mut(&mut m, mux).push(selector);
        assert_gate_operand_width_error(&m, mux, GateOp::Mux, 2, 4, 1);
    }

    fn case_mux_fixture() -> (Module, NodeId, NodeId) {
        let mut m = empty_module();
        let (_p_sel, n_sel) = add_input(&mut m, "sel", 2);
        let (_p_a, n_a) = add_input(&mut m, "a", 8);
        let (_p_b, n_b) = add_input(&mut m, "b", 8);
        let (_p_c, n_c) = add_input(&mut m, "c", 8);
        let case = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::CaseMux,
            operands: vec![n_sel, n_a, n_b, n_c],
            width: 8,
            deps: DepSet::from_port(0),
        });
        add_output(&mut m, "o", 8, case);
        (m, case, n_sel)
    }

    #[test]
    fn accepts_case_mux_with_explicit_default_domain() {
        let (m, _, _) = case_mux_fixture();
        validate(&m).expect("valid case mux must pass");
    }

    #[test]
    fn rejects_case_mux_operand_counts_and_widths() {
        let (mut m, case, selector) = case_mux_fixture();
        validate(&m).expect("valid case mux must pass");
        let valid = gate_operands_mut(&mut m, case).clone();
        gate_operands_mut(&mut m, case).truncate(2);
        assert_gate_arity_error(&m, case, GateOp::CaseMux, "sel + >= 2 data arms", 2);

        *gate_operands_mut(&mut m, case) = valid.clone();
        gate_operands_mut(&mut m, case).extend_from_slice(&valid[1..3]);
        assert_gate_arity_error(&m, case, GateOp::CaseMux, "sel + 2..=4 data arms", 6);

        let (_, zero_width) = add_input(&mut m, "empty", 0);
        *gate_operands_mut(&mut m, case) = valid;
        gate_operands_mut(&mut m, case)[0] = zero_width;
        assert_gate_operand_width_error(&m, case, GateOp::CaseMux, 0, 1, 0);

        let operands = gate_operands_mut(&mut m, case);
        operands[0] = selector;
        operands[2] = selector;
        assert_gate_operand_width_error(&m, case, GateOp::CaseMux, 2, 8, 2);
    }

    fn casez_mux_fixture() -> (Module, NodeId, NodeId) {
        let mut m = empty_module();
        let (_p_sel, n_sel) = add_input(&mut m, "sel", 3);
        let (_p_a, n_a) = add_input(&mut m, "a", 8);
        let (_p_b, n_b) = add_input(&mut m, "b", 8);
        let pat0 = m.nodes.len() as NodeId;
        m.nodes.push(Node::Constant {
            width: 3,
            value: 0b000,
        });
        let wild0 = m.nodes.len() as NodeId;
        m.nodes.push(Node::Constant {
            width: 3,
            value: 0b001,
        });
        let pat1 = m.nodes.len() as NodeId;
        m.nodes.push(Node::Constant {
            width: 3,
            value: 0b010,
        });
        let wild1 = m.nodes.len() as NodeId;
        m.nodes.push(Node::Constant {
            width: 3,
            value: 0b001,
        });
        let casez = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::CasezMux,
            operands: vec![n_sel, pat0, wild0, n_a, pat1, wild1, n_b],
            width: 8,
            deps: DepSet::from_port(0),
        });
        add_output(&mut m, "o", 8, casez);
        (m, casez, n_sel)
    }

    #[test]
    fn accepts_casez_mux_with_constant_patterns() {
        let (m, _, _) = casez_mux_fixture();
        validate(&m).expect("valid casez mux must pass");
    }

    #[test]
    fn rejects_casez_mux_operand_counts_and_widths() {
        let (mut m, casez, selector) = casez_mux_fixture();
        validate(&m).expect("valid casez mux must pass");
        let valid = gate_operands_mut(&mut m, casez).clone();
        let requirement = "sel + >= 2 (value, wild, data) arms";
        gate_operands_mut(&mut m, casez).truncate(4);
        assert_gate_arity_error(&m, casez, GateOp::CasezMux, requirement, 4);

        *gate_operands_mut(&mut m, casez) = valid.clone();
        gate_operands_mut(&mut m, casez).push(selector);
        assert_gate_arity_error(&m, casez, GateOp::CasezMux, requirement, 8);

        let (_, zero_width) = add_input(&mut m, "empty", 0);
        *gate_operands_mut(&mut m, casez) = valid.clone();
        gate_operands_mut(&mut m, casez)[0] = zero_width;
        assert_gate_operand_width_error(&m, casez, GateOp::CasezMux, 0, 1, 0);
        gate_operands_mut(&mut m, casez)[0] = selector;

        let (narrow, _) = m.intern_constant(2, 0);
        for index in [1, 2] {
            gate_operands_mut(&mut m, casez)[index] = narrow;
            assert_gate_operand_width_error(&m, casez, GateOp::CasezMux, index, 3, 2);
            gate_operands_mut(&mut m, casez)[index] = valid[index];
        }

        gate_operands_mut(&mut m, casez)[3] = selector;
        assert_gate_operand_width_error(&m, casez, GateOp::CasezMux, 3, 8, 3);
    }

    fn assert_casez_requires_constant_operand(index: usize) {
        let (mut m, casez, selector) = casez_mux_fixture();
        validate(&m).expect("casez fixture with constant operands must pass");
        let Node::Gate { operands, .. } = &mut m.nodes[casez as usize] else {
            panic!("casez fixture must contain a gate");
        };
        // The selector has the same width as the pattern and wildcard.
        operands[index] = selector;

        let err = validate(&m).expect_err("casez pattern and wildcard operands must be constant");
        assert!(
            matches!(
                err,
                ValidateError::GateArity {
                    node,
                    op: GateOp::CasezMux,
                    ref expected,
                    got: 7,
                } if node == casez && expected == "constant pattern and wildcard operands"
            ),
            "unexpected error for casez operand {index}: {err:?}"
        );
    }

    #[test]
    fn rejects_casez_mux_with_nonconstant_pattern() {
        assert_casez_requires_constant_operand(1);
    }

    #[test]
    fn rejects_casez_mux_with_nonconstant_wildcard() {
        assert_casez_requires_constant_operand(2);
    }

    #[test]
    fn accepts_for_fold_with_packed_source() {
        let mut m = empty_module();
        let (_p_src, n_src) = add_input(&mut m, "src", 8);
        let for_fold = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::ForFold {
                kind: ForFoldKind::Xor,
                trip_count: 4,
                chunk_width: 2,
            },
            operands: vec![n_src],
            width: 2,
            deps: DepSet::from_port(0),
        });
        add_output(&mut m, "o", 2, for_fold);
        validate(&m).expect("valid for-fold block must pass");
    }

    #[test]
    fn rejects_eq_output_not_1bit() {
        let mut m = empty_module();
        let (p_a, n_a) = add_input(&mut m, "a", 4);
        let (p_b, n_b) = add_input(&mut m, "b", 4);
        let deps = DepSet::union(&[&DepSet::from_port(p_a), &DepSet::from_port(p_b)]);
        let eq_id = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::Eq,
            operands: vec![n_a, n_b],
            width: 4, // wrong: must be 1
            deps,
        });
        add_output(&mut m, "o", 4, eq_id);
        let err = validate(&m).expect_err("non-1-bit Eq output must be rejected");
        assert!(matches!(err, ValidateError::GateOutputWidth { .. }));
    }

    #[test]
    fn rejects_concat_sum_mismatch() {
        let mut m = empty_module();
        let (p_a, n_a) = add_input(&mut m, "a", 4);
        let (p_b, n_b) = add_input(&mut m, "b", 4);
        let deps = DepSet::union(&[&DepSet::from_port(p_a), &DepSet::from_port(p_b)]);
        let concat_id = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::Concat,
            operands: vec![n_a, n_b],
            width: 16, // wrong: sum is 8
            deps,
        });
        add_output(&mut m, "o", 16, concat_id);
        let err = validate(&m).expect_err("concat sum mismatch must be rejected");
        assert!(matches!(err, ValidateError::GateOutputWidth { .. }));
    }

    #[test]
    fn rejects_slice_out_of_bounds() {
        let mut m = empty_module();
        let (p_a, n_a) = add_input(&mut m, "a", 4);
        let slice_id = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::Slice { hi: 7, lo: 0 }, // source is only 4 bits wide
            operands: vec![n_a],
            width: 8,
            deps: DepSet::from_port(p_a),
        });
        add_output(&mut m, "o", 8, slice_id);
        let err = validate(&m).expect_err("out-of-bounds slice must be rejected");
        assert!(matches!(err, ValidateError::GateOperandWidth { .. }));
    }

    #[test]
    fn rejects_not_wrong_arity() {
        let mut m = empty_module();
        let (p_a, n_a) = add_input(&mut m, "a", 4);
        let (p_b, n_b) = add_input(&mut m, "b", 4);
        let deps = DepSet::union(&[&DepSet::from_port(p_a), &DepSet::from_port(p_b)]);
        let not_id = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::Not,
            operands: vec![n_a, n_b], // wrong: Not takes 1 operand
            width: 4,
            deps,
        });
        add_output(&mut m, "o", 4, not_id);
        let err = validate(&m).expect_err("wrong-arity Not must be rejected");
        assert!(matches!(err, ValidateError::GateArity { .. }));
    }

    #[test]
    fn accepts_nary_and_with_three_operands() {
        // N-arity associative op: 3-way And with all operands at width 4.
        let mut m = empty_module();
        let (pa, na) = add_input(&mut m, "a", 4);
        let (pb, nb) = add_input(&mut m, "b", 4);
        let (pc, nc) = add_input(&mut m, "c", 4);
        let deps = DepSet::union(&[
            &DepSet::from_port(pa),
            &DepSet::from_port(pb),
            &DepSet::from_port(pc),
        ]);
        let and_id = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::And,
            operands: vec![na, nb, nc],
            width: 4,
            deps,
        });
        add_output(&mut m, "o", 4, and_id);
        validate(&m).expect("3-way And must validate");
    }

    #[test]
    fn rejects_and_with_fewer_than_two_operands() {
        // And with a single operand is below the N >= 2 floor.
        let mut m = empty_module();
        let (pa, na) = add_input(&mut m, "a", 4);
        let and_id = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::And,
            operands: vec![na],
            width: 4,
            deps: DepSet::from_port(pa),
        });
        add_output(&mut m, "o", 4, and_id);
        let err = validate(&m).expect_err("1-op And must be rejected");
        assert!(matches!(err, ValidateError::GateArity { .. }));
    }

    #[test]
    fn rejects_nary_add_operand_width_mismatch() {
        // 4-way Add where one operand has wrong width.
        let mut m = empty_module();
        let (pa, na) = add_input(&mut m, "a", 8);
        let (pb, nb) = add_input(&mut m, "b", 8);
        let (pc, nc) = add_input(&mut m, "c", 4); // wrong
        let (pd, nd) = add_input(&mut m, "d", 8);
        let deps = DepSet::union(&[
            &DepSet::from_port(pa),
            &DepSet::from_port(pb),
            &DepSet::from_port(pc),
            &DepSet::from_port(pd),
        ]);
        let add_id = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::Add,
            operands: vec![na, nb, nc, nd],
            width: 8,
            deps,
        });
        add_output(&mut m, "o", 8, add_id);
        let err = validate(&m).expect_err("4-way Add with width mismatch must be rejected");
        assert!(matches!(
            err,
            ValidateError::GateOperandWidth { operand_idx: 2, .. }
        ));
    }

    #[test]
    fn accepts_concat_variadic_replicate() {
        // The adapter and flop-mux code builds N-copy Concats.
        let mut m = empty_module();
        let (p_a, n_a) = add_input(&mut m, "a", 1);
        let concat_id = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op: GateOp::Concat,
            operands: vec![n_a; 8],
            width: 8,
            deps: DepSet::from_port(p_a),
        });
        add_output(&mut m, "o", 8, concat_id);
        validate(&m).expect("N-copy Concat must validate");
    }

    fn depth1_design(child_width: u32, bound_width: u32) -> Design {
        let mut child = empty_module();
        let (_child_port, child_input_node) = add_input(&mut child, "a", child_width);
        add_output(&mut child, "o", child_width, child_input_node);
        child.name = "child".into();

        let mut top = empty_module();
        top.name = "top".into();
        let (top_input_port, top_input_node) = add_input(&mut top, "u_0__a", bound_width);
        top.instances.push(Instance {
            id: 0,
            name: "u_0".into(),
            module: child.name.clone(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(0, top_input_node)],
            param_bindings: Vec::new(),
        });
        let instout = top.nodes.len() as NodeId;
        top.nodes.push(Node::InstanceOutput {
            instance: 0,
            port: 1,
            width: bound_width,
        });
        debug_assert_eq!(top_input_port, 0);
        add_output(&mut top, "u_0__o", bound_width, instout);

        Design {
            top: top.name.clone(),
            modules: vec![child, top],
        }
    }

    #[test]
    fn accepts_valid_depth1_design() {
        validate_design(&depth1_design(8, 8)).expect("valid wrapper design must validate");
    }

    #[test]
    fn rejects_design_with_missing_top_or_duplicate_module_name() {
        let mut design = depth1_design(8, 8);
        validate_design(&design).expect("valid wrapper design must pass");
        let top = std::mem::replace(&mut design.top, "missing_top".into());
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::MissingTop(name)) if name == "missing_top"
        ));

        design.top = top;
        design.modules[0].name = design.top.clone();
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::DuplicateModuleName(name)) if name == design.top
        ));
    }

    #[test]
    fn rejects_design_with_mismatched_planned_widths() {
        let mut design = depth1_design(8, 8);
        let profile = ModuleInterfaceProfile {
            data_input_widths: vec![8],
            output_widths: vec![8],
        };
        design.modules[0].planned_interface_profile = Some(profile.clone());
        validate_design(&design).expect("profile matching the child interface must pass");

        design.modules[0].planned_interface_profile = Some(ModuleInterfaceProfile {
            data_input_widths: vec![4],
            ..profile.clone()
        });
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::PlannedDataInputProfileMismatch { module, expected, got })
                if module == "child" && expected == [4] && got == [8]
        ));

        design.modules[0].planned_interface_profile = Some(ModuleInterfaceProfile {
            output_widths: vec![4],
            ..profile
        });
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::PlannedOutputProfileMismatch { module, expected, got })
                if module == "child" && expected == [4] && got == [8]
        ));
    }

    #[test]
    fn rejects_design_portless_instance_with_visible_child_ports() {
        let mut design = depth1_design(8, 8);
        validate_design(&design).expect("ordinary binding to a child with ports must pass");
        design.modules[1].instances[0].role = InstanceRole::NoPortChild;
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::NoPortChildInterface { module, instance })
                if module == "top" && instance == "u_0"
        ));
    }

    #[test]
    fn rejects_design_with_duplicate_or_missing_child_input() {
        let mut design = depth1_design(8, 8);
        validate_design(&design).expect("one binding for the child input must pass");
        let binding = design.modules[1].instances[0].inputs[0];
        design.modules[1].instances[0].inputs.push(binding);
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::DuplicateChildInputBinding { module, instance, port })
                if module == "top" && instance == "u_0" && port == binding.0
        ));

        design.modules[1].instances[0].inputs.clear();
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::MissingChildInputBinding { module, instance, port })
                if module == "top" && instance == "u_0" && port == binding.0
        ));
    }

    #[test]
    fn rejects_design_with_mismatched_child_connection_widths() {
        let mut design = depth1_design(8, 8);
        let (_, narrow) = add_input(&mut design.modules[1], "narrow_i", 4);
        validate_design(&design).expect("eight-bit child bindings and exposures must pass");
        let binding = design.modules[1].instances[0].inputs[0];
        design.modules[1].instances[0].inputs[0].1 = narrow;
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::ChildInputWidthMismatch {
                module, instance, port, expected: 8, got: 4,
            }) if module == "top" && instance == "u_0" && port == binding.0
        ));

        let parent = &mut design.modules[1];
        parent.instances[0].inputs[0] = binding;
        let (_, output) = parent.drives[0];
        let Node::InstanceOutput { width, port, .. } = &mut parent.nodes[output as usize] else {
            panic!("the parent output must be driven by an instance output");
        };
        *width = 4;
        let child_port = *port;
        parent.outputs[0].width = 4;
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::ChildOutputWidthMismatch {
                module, instance, port, expected: 8, got: 4,
            }) if module == "top" && instance == "u_0" && port == child_port
        ));
    }

    #[test]
    fn rejects_design_with_duplicate_child_output_exposure() {
        let mut design = depth1_design(8, 8);
        validate_design(&design).expect("one exposure of the child output must pass");
        let parent = &mut design.modules[1];
        let (_, output) = parent.drives[0];
        parent.nodes.push(parent.nodes[output as usize].clone());
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::DuplicateChildOutputExposure { module, instance, port: 1 })
                if module == "top" && instance == "u_0"
        ));
    }

    #[test]
    fn rejects_design_with_unknown_child_or_ports() {
        let mut design = depth1_design(8, 8);
        validate_design(&design).expect("known child and ports must pass");
        let instance = &mut design.modules[1].instances[0];
        let child = std::mem::replace(&mut instance.module, "missing_child".into());
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::UnknownChildModule { module, instance, child })
                if module == "top" && instance == "u_0" && child == "missing_child"
        ));

        let instance = &mut design.modules[1].instances[0];
        instance.module = child;
        instance.inputs[0].0 = 1;
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::UnknownChildInputPort { module, instance, port: 1 })
                if module == "top" && instance == "u_0"
        ));

        let parent = &mut design.modules[1];
        parent.instances[0].inputs[0].0 = 0;
        let (_, output) = parent.drives[0];
        let Node::InstanceOutput { port, .. } = &mut parent.nodes[output as usize] else {
            panic!("the parent output must be driven by an instance output");
        };
        *port = 0;
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::UnknownChildOutputPort { module, instance, port: 0 })
                if module == "top" && instance == "u_0"
        ));
    }

    #[test]
    fn rejects_design_with_an_instance_cycle() {
        let instance = Instance {
            id: 0,
            name: "u_0".into(),
            module: "b".into(),
            role: InstanceRole::PlannedChild,
            inputs: Vec::new(),
            param_bindings: Vec::new(),
        };
        let mut design = Design {
            top: "a".into(),
            modules: vec![
                Module {
                    name: "a".into(),
                    instances: vec![instance.clone()],
                    ..Module::default()
                },
                Module {
                    name: "b".into(),
                    ..Module::default()
                },
            ],
        };
        validate_design(&design).expect("the one-way instance graph must pass");
        design.modules[1].instances.push(Instance {
            module: "a".into(),
            ..instance
        });
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::CyclicHierarchy(module)) if module == "a"
        ));
    }

    #[test]
    fn rejects_invalid_local_instance_references() {
        let mut design = depth1_design(8, 8);
        validate_design(&design).expect("valid wrapper design must pass");
        let parent = &mut design.modules[1];
        let missing_instance = parent.instances.len() as InstanceId;
        parent.instances[0].id = missing_instance;
        assert!(matches!(
            validate(parent),
            Err(ValidateError::InstanceIdMismatch { index: 0, id, expected: 0 })
                if id == missing_instance
        ));

        parent.instances[0].id = 0;
        let binding = parent.instances[0].inputs[0];
        let missing_node = parent.nodes.len() as NodeId;
        parent.instances[0].inputs[0].1 = missing_node;
        assert!(matches!(
            validate(parent),
            Err(ValidateError::UndefinedInstanceInput { instance: 0, port, node })
                if port == binding.0 && node == missing_node
        ));

        parent.instances[0].inputs[0] = binding;
        let (_, output) = parent.drives[0];
        let Node::InstanceOutput { instance, .. } = &mut parent.nodes[output as usize] else {
            panic!("the parent output must be driven by an instance output");
        };
        *instance = missing_instance;
        assert!(matches!(
            validate(parent),
            Err(ValidateError::DanglingInstanceOutput { node, instance })
                if node == output && instance == missing_instance
        ));
    }

    #[test]
    fn validates_instance_width_parameter_bindings() {
        let mut design = depth1_design(5, 8);
        let child = &mut design.modules[0];
        child.param_env = Some(ParamEnv {
            name: "W".into(),
            min: 4,
            max: 8,
            design_value: 5,
        });
        child.parameterized_input_ports.push(0);
        child.parameterized_output_ports.push(1);
        design.modules[1].instances[0]
            .param_bindings
            .push(("W".into(), 8));
        validate_design(&design).expect("the override resolves both connected widths to eight");

        design.modules[1].instances[0]
            .param_bindings
            .push(("OTHER".into(), 8));
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::UnknownChildParameter { parameter, .. }) if parameter == "OTHER"
        ));
        design.modules[1].instances[0].param_bindings[1].0 = "W".into();
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::DuplicateChildParameterBinding { parameter, .. }) if parameter == "W"
        ));
        design.modules[1].instances[0].param_bindings.pop();
        design.modules[0].param_env.as_mut().unwrap().max = 5;
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::ChildParameterOutOfRange {
                min: 4,
                max: 5,
                value: 8,
                ..
            })
        ));
        let child = &mut design.modules[0];
        child.param_env = None;
        child.parameterized_input_ports.clear();
        child.parameterized_output_ports.clear();
        assert!(matches!(
            validate_design(&design),
            Err(DesignValidateError::UnknownChildParameter { parameter, .. }) if parameter == "W"
        ));
    }

    #[test]
    fn accepts_design_with_unreferenced_child_output() {
        let mut child = empty_module();
        let (_child_port, child_input_node) = add_input(&mut child, "a", 8);
        add_output(&mut child, "o", 8, child_input_node);
        child.name = "child".into();

        let mut top = empty_module();
        top.name = "top".into();
        let (_top_input_port, top_input_node) = add_input(&mut top, "u_0__a", 8);
        top.instances.push(Instance {
            id: 0,
            name: "u_0".into(),
            module: child.name.clone(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(0, top_input_node)],
            param_bindings: Vec::new(),
        });

        let design = Design {
            top: top.name.clone(),
            modules: vec![child, top],
        };
        validate_design(&design)
            .expect("unused child outputs are legal once parent composition can ignore them");
    }
}
