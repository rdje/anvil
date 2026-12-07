//! Post-construction IR finalization passes.
//!
//! Rule 18 says zero orphan gates at the end of construction — every
//! gate must have at least one consumer (another gate's operand, a
//! flop field, or an output drive). Today's generator enforces this
//! by construction via `build_cone`'s snapshot/rollback and
//! `process_signal_frame`'s existing-operand fallback. That keeps
//! the IR Rule-18-clean without any post-pass.
//!
//! This module houses post-construction finalization passes:
//!
//! - `merge_equivalent_gates(&mut m)`: a bounded semantic-sharing pass
//!   for combinational nodes. Under `identity_mode = node-id` with
//!   effective factorization level `EGraph`, gates with the same
//!   endpoint-preserving proof collapse to one earlier canonical node,
//!   including an existing endpoint or constant when the proof matches.
//! - `merge_equivalent_flops(&mut m)`: a conservative stateful
//!   sharing pass that runs only once flop D-cones exist. Under
//!   `identity_mode = node-id` with effective factorization level
//!   at least `Cse`, flops with the same emitted state semantics
//!   (`width`, reset, clock domain, same canonical leaf endpoints, and a
//!   D-cone functionality proven either by the current normalized proof
//!   form or by a bounded small-support semantic check) are collapsed to
//!   one state element. The one coinductive exception is exact
//!   reset-defined self-hold (`D == own Q`): equal reset/domain/width
//!   self-hold flops may share one state element because reset
//!   establishes equality and the transition preserves it.
//! - `merge_equivalent_fsms(&mut m)`: a deterministic FSM-sharing pass
//!   that uses the same endpoint-preserving proof discipline for the
//!   selector cone, plus the reset-defined FSM transition/output tables,
//!   to collapse duplicate generated FSM blocks.
//! - `fold_proven_gates(&mut m)`: a downstream-cleanliness pass that
//!   revisits already-built gates using the final graph. It folds any
//!   gate whose current cone is provably exact and rewires muxes whose
//!   selector is now provably constant.
//! - `flatten_posthoc_associative_gates(&mut m)`: a normalisation pass
//!   that restores associative flattening after later remap passes have
//!   changed which already-built node an operand points at.
//! - `fold_mixed_associative_constants(&mut m)`: a late constant-fold
//!   cleanup that aggregates multiple constant operands inside settled
//!   associative gates after remap passes expose opportunities that did
//!   not exist at original intern time.
//! - `compact_node_ids(&mut m)`: a reachability pass, removing 15 % to
//!   19 % of gates at default knobs (decision `0129`), that
//!   walks from roots, identifies any node that became orphaned by a
//!   construction-time rewrite (e.g. the `Not(Not(x)) → x`
//!   peephole, which leaves the inner `Not` referenced only by the
//!   outer `Not` call), drops dead flops whose `Q` is never reached
//!   by the live graph, and compacts the `m.nodes` / `m.flops` arenas
//!   to only the reachable set.
//!
//! The merge is intentionally conservative, not a general
//! sequential-equivalence engine: it compares endpoint-preserving proof
//! forms over the already-normalized IR, and adds only a bounded
//! small-support semantic check on top. It does not try to prove wider
//! coinductive equalities that the current factorization ladder has not
//! already canonicalized. The compaction pass is idempotent and a no-op
//! when there are no orphans. It exists primarily to unblock rewrites
//! that would otherwise orphan intermediate gates. Without it those
//! rewrites would have to be suppressed to stay Rule-18-clean (as they
//! were before this module).
//!
//! ## Guarantees
//!
//! After `compact_node_ids(&mut m)`:
//!
//! - `m.nodes` contains only nodes reachable from output drives,
//!   instance inputs, memory inputs or FSM selectors.
//! - Every node reference in a retained gate, drive, instance, flop,
//!   memory or FSM points to its remapped index in `m.nodes`.
//! - `m.flops` contains only state elements whose `Q` is observed by
//!   the retained graph, and virtual flop deps are remapped to the
//!   compacted `FlopId` space.
//! - The dedup tables (`gate_instances`, `const_instances`) are
//!   rebuilt against the new `NodeId` space. Entries whose target
//!   was unreachable are dropped; surviving entries reference the
//!   new indices.
//! - Relative order is preserved: two surviving nodes keep their
//!   order. The pass does not establish topological order, because a
//!   gate's `Node::Constant` operand can outrank it before and after
//!   the pass (decision `0127`). What `Metrics::compute`'s forward walk
//!   needs is the weaker property that a gate's non-constant operands
//!   precede it.
//!
//! ## Non-goals
//!
//! `merge_equivalent_gates` and `merge_equivalent_flops` are not
//! general equivalence provers, and `compact_node_ids` is not a
//! semantic merge at all. Wider semantic equivalence across arbitrary
//! gate trees, larger supports, and richer stateful motifs remains the
//! e-graph aspiration (Rule 21c). Memories are deliberately not merged
//! by the current state passes: the inferrable-memory template has no
//! reset-defined array contents, so equal write/read cones are not proof
//! that two independent memory instances store equal state.

use super::intern::fold_associative_literal;
use super::types::{
    Flop, FlopId, FlopMux, FsmEncoding, FsmId, GateOp, Module, MuxArm, Node, NodeId, PortId,
    ResetKind, SignedOp,
};
use crate::config::FactorizationLevel;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

const BASELINE_SEMANTIC_SUPPORT_BITS: u32 = 10;
const MAX_SEMANTIC_SUPPORT_BITS: u32 = 12;
const MAX_SEMANTIC_EXACT_ENDPOINTS: usize = 3;
const MAX_MERGE_SEMANTIC_CONE_NODES: usize = 128;
const MAX_CLEANUP_SEMANTIC_CONE_NODES: usize = 64;
const MAX_MERGE_SEMANTIC_WORK_UNITS: usize =
    (1usize << BASELINE_SEMANTIC_SUPPORT_BITS) * MAX_MERGE_SEMANTIC_CONE_NODES;
const MAX_CLEANUP_SEMANTIC_WORK_UNITS: usize =
    (1usize << BASELINE_SEMANTIC_SUPPORT_BITS) * MAX_CLEANUP_SEMANTIC_CONE_NODES;

#[derive(Debug, Clone, Copy)]
struct SemanticProofLimits {
    max_support_bits: u32,
    max_cone_nodes: usize,
    max_work_units: usize,
}

const MERGE_SEMANTIC_LIMITS: SemanticProofLimits = SemanticProofLimits {
    max_support_bits: MAX_SEMANTIC_SUPPORT_BITS,
    max_cone_nodes: MAX_MERGE_SEMANTIC_CONE_NODES,
    max_work_units: MAX_MERGE_SEMANTIC_WORK_UNITS,
};

const CLEANUP_SEMANTIC_LIMITS: SemanticProofLimits = SemanticProofLimits {
    max_support_bits: MAX_SEMANTIC_SUPPORT_BITS,
    max_cone_nodes: MAX_CLEANUP_SEMANTIC_CONE_NODES,
    max_work_units: MAX_CLEANUP_SEMANTIC_WORK_UNITS,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct FlopSignature {
    width: u32,
    clock_domain: u32,
    d: FlopDSignature,
    enable: Option<StructuralSigId>,
    reset_val: u128,
    reset_kind: ResetKind,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum FlopDSignature {
    Cone(ConeProof),
    ResetDefinedSelfHold,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct FsmSignature {
    num_states: u32,
    encoding: FsmEncoding,
    sel: ConeProof,
    sel_width: u32,
    transitions: Vec<Vec<u32>>,
    outputs: Vec<u128>,
    out_width: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum ConeProof {
    Structural(StructuralSigId),
    Semantic(SemanticConeProof),
}

type StructuralSigId = u32;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum StructuralNodeShape {
    PrimaryInput {
        port: PortId,
        width: u32,
    },
    InstanceOutput {
        instance: crate::ir::InstanceId,
        port: PortId,
        width: u32,
    },
    Constant {
        width: u32,
        value: u128,
    },
    FlopQ {
        flop: FlopId,
        width: u32,
    },
    MemRead {
        mem: crate::ir::MemId,
        read_port: crate::ir::MemReadPortId,
        width: u32,
    },
    FsmOut {
        fsm: crate::ir::FsmId,
        width: u32,
    },
    Gate {
        op: GateOp,
        width: u32,
        operands: Vec<StructuralSigId>,
    },
}

#[derive(Debug, Default)]
struct StructuralSignatureCtx {
    shapes: Vec<StructuralNodeShape>,
    interner: HashMap<StructuralNodeShape, StructuralSigId>,
}

impl StructuralSignatureCtx {
    fn intern(&mut self, shape: StructuralNodeShape) -> StructuralSigId {
        if let Some(&sig_id) = self.interner.get(&shape) {
            return sig_id;
        }
        let sig_id = self.shapes.len() as StructuralSigId;
        self.shapes.push(shape.clone());
        self.interner.insert(shape, sig_id);
        sig_id
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum LeafEndpoint {
    PrimaryInput {
        port: PortId,
        width: u32,
    },
    InstanceOutput {
        instance: crate::ir::InstanceId,
        port: PortId,
        width: u32,
    },
    FlopQ {
        flop: FlopId,
        width: u32,
    },
    MemRead {
        mem: crate::ir::MemId,
        read_port: crate::ir::MemReadPortId,
        width: u32,
    },
    FsmOut {
        fsm: crate::ir::FsmId,
        width: u32,
    },
}

impl LeafEndpoint {
    fn width(self) -> u32 {
        match self {
            LeafEndpoint::PrimaryInput { width, .. }
            | LeafEndpoint::InstanceOutput { width, .. }
            | LeafEndpoint::FlopQ { width, .. }
            | LeafEndpoint::MemRead { width, .. }
            | LeafEndpoint::FsmOut { width, .. } => width,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct SemanticConeProof {
    endpoints: Vec<LeafEndpoint>,
    outputs: Vec<u128>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct GateSignature {
    width: u32,
    proof: ConeProof,
}

fn structural_node_sig_id(
    m: &Module,
    node_id: NodeId,
    memo: &mut HashMap<NodeId, StructuralSigId>,
    ctx: &mut StructuralSignatureCtx,
    quotient: Option<&HashMap<FlopId, FlopId>>,
) -> StructuralSigId {
    if let Some(&sig_id) = memo.get(&node_id) {
        return sig_id;
    }

    let sig_id = match &m.nodes[node_id as usize] {
        Node::PrimaryInput { port, width } => ctx.intern(StructuralNodeShape::PrimaryInput {
            port: *port,
            width: *width,
        }),
        Node::InstanceOutput {
            instance,
            port,
            width,
        } => ctx.intern(StructuralNodeShape::InstanceOutput {
            instance: *instance,
            port: *port,
            width: *width,
        }),
        Node::Constant { width, value } => ctx.intern(StructuralNodeShape::Constant {
            width: *width,
            value: *value,
        }),
        Node::FlopQ { flop, width } => ctx.intern(StructuralNodeShape::FlopQ {
            flop: canonical_flop_endpoint(*flop, quotient),
            width: *width,
        }),
        Node::MemRead {
            mem,
            read_port,
            width,
        } => ctx.intern(StructuralNodeShape::MemRead {
            mem: *mem,
            read_port: *read_port,
            width: *width,
        }),
        Node::FsmOut { fsm, width } => ctx.intern(StructuralNodeShape::FsmOut {
            fsm: *fsm,
            width: *width,
        }),
        Node::Gate {
            op,
            operands,
            width,
            ..
        } => {
            let operand_sigs = operands
                .iter()
                .map(|&operand| structural_node_sig_id(m, operand, memo, ctx, quotient))
                .collect();
            ctx.intern(StructuralNodeShape::Gate {
                op: *op,
                width: *width,
                operands: operand_sigs,
            })
        }
    };

    memo.insert(node_id, sig_id);
    sig_id
}

fn bitmask(width: u32) -> u128 {
    if width >= 128 {
        u128::MAX
    } else {
        (1u128 << width) - 1
    }
}

/// Canonicalize a `FlopQ` leaf id under an optional bisimulation quotient.
///
/// The exact flop/gate/FSM identity passes — and the cleanup prover — call
/// every proof function with `quotient = None`, which returns the id
/// unchanged, so their proofs stay byte-identical. Only
/// [`merge_bisimilar_flops`] supplies `Some(class_rep_map)`, rewriting each
/// `FlopQ` endpoint to its current partition-class representative so two
/// flops' D-cones are compared *up to the current state correspondence*
/// (`IDENTITY-DEEPENING`, decision `0007`).
fn canonical_flop_endpoint(flop: FlopId, quotient: Option<&HashMap<FlopId, FlopId>>) -> FlopId {
    match quotient {
        Some(map) => map.get(&flop).copied().unwrap_or(flop),
        None => flop,
    }
}

fn collect_leaf_endpoints(
    m: &Module,
    node_id: NodeId,
    memo: &mut HashMap<NodeId, BTreeSet<LeafEndpoint>>,
    quotient: Option<&HashMap<FlopId, FlopId>>,
) -> BTreeSet<LeafEndpoint> {
    if let Some(endpoints) = memo.get(&node_id) {
        return endpoints.clone();
    }

    let endpoints = match &m.nodes[node_id as usize] {
        Node::PrimaryInput { port, width } => BTreeSet::from([LeafEndpoint::PrimaryInput {
            port: *port,
            width: *width,
        }]),
        Node::InstanceOutput {
            instance,
            port,
            width,
        } => BTreeSet::from([LeafEndpoint::InstanceOutput {
            instance: *instance,
            port: *port,
            width: *width,
        }]),
        Node::FlopQ { flop, width } => BTreeSet::from([LeafEndpoint::FlopQ {
            flop: canonical_flop_endpoint(*flop, quotient),
            width: *width,
        }]),
        Node::MemRead {
            mem,
            read_port,
            width,
        } => BTreeSet::from([LeafEndpoint::MemRead {
            mem: *mem,
            read_port: *read_port,
            width: *width,
        }]),
        Node::FsmOut { fsm, width } => BTreeSet::from([LeafEndpoint::FsmOut {
            fsm: *fsm,
            width: *width,
        }]),
        Node::Constant { .. } => BTreeSet::new(),
        Node::Gate { operands, .. } => {
            let mut out = BTreeSet::new();
            for &operand in operands {
                out.extend(collect_leaf_endpoints(m, operand, memo, quotient));
            }
            out
        }
    };

    memo.insert(node_id, endpoints.clone());
    endpoints
}

fn cone_within_node_budget(
    m: &Module,
    node_id: NodeId,
    budget: usize,
    seen: &mut HashSet<NodeId>,
) -> bool {
    if !seen.insert(node_id) {
        return true;
    }
    let node = &m.nodes[node_id as usize];
    if seen.len() > budget || node.width() > u128::BITS {
        return false;
    }
    let Node::Gate { operands, .. } = node else {
        return true;
    };
    for &operand in operands {
        if !cone_within_node_budget(m, operand, budget, seen) {
            return false;
        }
    }
    true
}

fn assignment_count_for_support(support_bits: u32) -> Option<usize> {
    if support_bits >= usize::BITS {
        None
    } else {
        Some(1usize << support_bits)
    }
}

fn semantic_work_within_budget(
    assignment_count: usize,
    cone_nodes: usize,
    max_work_units: usize,
) -> bool {
    assignment_count.saturating_mul(cone_nodes) <= max_work_units
}

fn semantic_proof_eligibility(
    m: &Module,
    node_id: NodeId,
    endpoint_memo: &mut HashMap<NodeId, BTreeSet<LeafEndpoint>>,
    limits: SemanticProofLimits,
    quotient: Option<&HashMap<FlopId, FlopId>>,
) -> Option<(Vec<LeafEndpoint>, usize)> {
    if m.nodes[node_id as usize].width() > 128 {
        return None;
    }

    let endpoints: Vec<LeafEndpoint> = collect_leaf_endpoints(m, node_id, endpoint_memo, quotient)
        .into_iter()
        .collect();
    let support_bits: u32 = endpoints.iter().map(|endpoint| endpoint.width()).sum();
    if support_bits > limits.max_support_bits {
        return None;
    }

    let assignment_count = assignment_count_for_support(support_bits)?;

    // Semantic proofs stay intentionally bounded: large settled cones
    // with tiny endpoint support can still explode runtime if every
    // assignment walks the whole cone. The work budget preserves the
    // old 10-bit worst-case envelope while allowing slightly wider
    // support only for shallow cones.
    let mut seen = HashSet::new();
    if !cone_within_node_budget(m, node_id, limits.max_cone_nodes, &mut seen) {
        return None;
    }
    if !semantic_work_within_budget(assignment_count, seen.len(), limits.max_work_units) {
        return None;
    }

    Some((endpoints, assignment_count))
}

fn evaluate_node_under_assignment(
    m: &Module,
    node_id: NodeId,
    assignment: u128,
    endpoint_offsets: &HashMap<LeafEndpoint, u32>,
    memo: &mut HashMap<NodeId, u128>,
    quotient: Option<&HashMap<FlopId, FlopId>>,
) -> u128 {
    if let Some(&value) = memo.get(&node_id) {
        return value;
    }

    let value = match &m.nodes[node_id as usize] {
        Node::PrimaryInput { port, width } => {
            let endpoint = LeafEndpoint::PrimaryInput {
                port: *port,
                width: *width,
            };
            let offset = endpoint_offsets[&endpoint];
            (assignment >> offset) & bitmask(*width)
        }
        Node::InstanceOutput {
            instance,
            port,
            width,
        } => {
            let endpoint = LeafEndpoint::InstanceOutput {
                instance: *instance,
                port: *port,
                width: *width,
            };
            let offset = endpoint_offsets[&endpoint];
            (assignment >> offset) & bitmask(*width)
        }
        Node::FlopQ { flop, width } => {
            let endpoint = LeafEndpoint::FlopQ {
                flop: canonical_flop_endpoint(*flop, quotient),
                width: *width,
            };
            let offset = endpoint_offsets[&endpoint];
            (assignment >> offset) & bitmask(*width)
        }
        Node::MemRead {
            mem,
            read_port,
            width,
        } => {
            let endpoint = LeafEndpoint::MemRead {
                mem: *mem,
                read_port: *read_port,
                width: *width,
            };
            let offset = endpoint_offsets[&endpoint];
            (assignment >> offset) & bitmask(*width)
        }
        Node::FsmOut { fsm, width } => {
            let endpoint = LeafEndpoint::FsmOut {
                fsm: *fsm,
                width: *width,
            };
            let offset = endpoint_offsets[&endpoint];
            (assignment >> offset) & bitmask(*width)
        }
        Node::Constant { width, value } => *value & bitmask(*width),
        Node::Gate {
            op,
            operands,
            width,
            ..
        } => {
            let width_mask = bitmask(*width);
            let operand_values: Vec<u128> = operands
                .iter()
                .map(|&operand| {
                    evaluate_node_under_assignment(
                        m,
                        operand,
                        assignment,
                        endpoint_offsets,
                        memo,
                        quotient,
                    )
                })
                .collect();
            match op {
                GateOp::And => operand_values
                    .iter()
                    .copied()
                    .fold(width_mask, |acc, v| acc & v),
                GateOp::Or => operand_values.iter().copied().fold(0u128, |acc, v| acc | v),
                GateOp::Xor => operand_values.iter().copied().fold(0u128, |acc, v| acc ^ v),
                GateOp::Not => (!operand_values[0]) & width_mask,
                GateOp::Add => operand_values
                    .iter()
                    .copied()
                    .fold(0u128, |acc, v| acc.wrapping_add(v) & width_mask),
                GateOp::Sub => operand_values[0].wrapping_sub(operand_values[1]) & width_mask,
                GateOp::Mul => operand_values
                    .iter()
                    .copied()
                    .fold(1u128, |acc, v| acc.wrapping_mul(v) & width_mask),
                GateOp::Guarded(op) => op.evaluate(&operand_values),
                GateOp::Power(exponent) => exponent.evaluate(operand_values[0], width_mask),
                GateOp::BitQuery(query) => query.evaluate(operand_values[0]),
                GateOp::Signed(signed) => signed.evaluate(
                    &operand_values,
                    m.nodes[operands[0] as usize].width(),
                    *width,
                ),
                GateOp::Logic(logic) => logic.evaluate(
                    &operand_values,
                    m.nodes[operands[0] as usize].width(),
                    width_mask,
                ),
                GateOp::Eq => (operand_values[0] == operand_values[1]) as u128,
                GateOp::Neq => (operand_values[0] != operand_values[1]) as u128,
                GateOp::Lt => (operand_values[0] < operand_values[1]) as u128,
                GateOp::Gt => (operand_values[0] > operand_values[1]) as u128,
                GateOp::Le => (operand_values[0] <= operand_values[1]) as u128,
                GateOp::Ge => (operand_values[0] >= operand_values[1]) as u128,
                GateOp::Mux => {
                    if operand_values[0] == 0 {
                        operand_values[2] & width_mask
                    } else {
                        operand_values[1] & width_mask
                    }
                }
                GateOp::CaseMux => {
                    crate::ir::case_mux_arm(operand_values[0], &operand_values[1..])
                        .copied()
                        .unwrap_or(0)
                        & width_mask
                }
                GateOp::CasezMux => {
                    let sel_width = m.nodes[operands[0] as usize].width();
                    let sel_mask = bitmask(sel_width);
                    let sel = operand_values[0] & sel_mask;
                    let mut matched = None;
                    for arm in operand_values[1..].as_chunks::<3>().0 {
                        let pattern = arm[0] & sel_mask;
                        let wildcard_mask = arm[1] & sel_mask;
                        let care_mask = (!wildcard_mask) & sel_mask;
                        if (sel & care_mask) == (pattern & care_mask) {
                            matched = Some(arm[2] & width_mask);
                            break;
                        }
                    }
                    matched.unwrap_or(0)
                }
                GateOp::ForFold {
                    kind,
                    trip_count,
                    chunk_width,
                } => {
                    let mut acc = match kind {
                        crate::ir::ForFoldKind::And => bitmask(*chunk_width),
                        crate::ir::ForFoldKind::Xor
                        | crate::ir::ForFoldKind::Or
                        | crate::ir::ForFoldKind::Add => 0,
                    };
                    for idx in 0..*trip_count {
                        let shift = idx.saturating_mul(*chunk_width);
                        let chunk = if shift >= 128 {
                            0
                        } else {
                            (operand_values[0] >> shift) & bitmask(*chunk_width)
                        };
                        acc = match kind {
                            crate::ir::ForFoldKind::Xor => (acc ^ chunk) & width_mask,
                            crate::ir::ForFoldKind::Or => (acc | chunk) & width_mask,
                            crate::ir::ForFoldKind::And => (acc & chunk) & width_mask,
                            crate::ir::ForFoldKind::Add => acc.wrapping_add(chunk) & width_mask,
                        };
                    }
                    acc & width_mask
                }
                GateOp::Slice { hi, lo } => {
                    let slice_width = hi - lo + 1;
                    (operand_values[0] >> lo) & bitmask(slice_width)
                }
                GateOp::Concat => {
                    let mut out = 0u128;
                    for (&operand, operand_value) in operands.iter().zip(operand_values.iter()) {
                        let operand_width = m.nodes[operand as usize].width();
                        out = if operand_width >= 128 {
                            operand_value & bitmask(operand_width)
                        } else {
                            (out << operand_width) | (operand_value & bitmask(operand_width))
                        };
                    }
                    out & width_mask
                }
                GateOp::RedAnd => {
                    let src_width = m.nodes[operands[0] as usize].width();
                    (operand_values[0] == bitmask(src_width)) as u128
                }
                GateOp::RedOr => (operand_values[0] != 0) as u128,
                GateOp::RedXor => (operand_values[0].count_ones() & 1) as u128,
                GateOp::Shl => {
                    let amt = operand_values[1];
                    if amt >= u128::from(*width) {
                        0
                    } else {
                        operand_values[0].wrapping_shl(amt as u32) & width_mask
                    }
                }
                GateOp::Shr => {
                    let amt = operand_values[1];
                    if amt >= u128::from(*width) {
                        0
                    } else {
                        (operand_values[0] >> amt) & width_mask
                    }
                }
            }
        }
    };

    memo.insert(node_id, value);
    value
}

/// Sample binary activity from reset, including the cone's flop updates.
/// `Some(false)` means the sampled values agree. `None` means the cone is
/// outside the evaluator's supported scope or node budget.
pub(crate) fn sampled_output_changes(m: &Module, root: NodeId) -> Option<bool> {
    use rand::{Rng, SeedableRng};

    const NODE_BUDGET: usize = 4_096;
    const CAPTURES: usize = 8;
    if m.param_env.is_some() || m.clock_domains.len() > 1 {
        return None;
    }

    let flops: HashMap<_, _> = m.flops.iter().map(|flop| (flop.id, flop)).collect();
    let mut pending = vec![root];
    let mut visited = HashSet::new();
    let mut inputs = Vec::new();
    let mut state_reads = Vec::new();
    let mut active_flops = BTreeSet::new();
    while let Some(id) = pending.pop() {
        if !visited.insert(id) {
            continue;
        }
        let node = m.nodes.get(id as usize)?;
        if visited.len() > NODE_BUDGET || node.width() > u128::BITS {
            return None;
        }
        match node {
            Node::Gate { operands, .. } => pending.extend(operands.iter().copied()),
            Node::PrimaryInput { port, width } => inputs.push((id, *port, *width)),
            Node::FlopQ { flop, .. } => {
                let entry = flops.get(flop)?;
                if entry.reset_kind == super::types::ResetKind::None || m.flop_domain(*flop) != 0 {
                    return None;
                }
                state_reads.push((id, *flop));
                if active_flops.insert(*flop) {
                    pending.push(entry.d?);
                    pending.extend(entry.enable);
                }
            }
            Node::Constant { .. } => {}
            Node::InstanceOutput { .. } | Node::MemRead { .. } | Node::FsmOut { .. } => {
                return None
            }
        }
    }

    let reset_values: HashMap<_, _> = active_flops
        .iter()
        .map(|&id| {
            let flop = flops[&id];
            (id, flop.reset_val & bitmask(flop.width))
        })
        .collect();
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(0);
    let offsets = HashMap::new();
    let mut first = None;
    for filled in [Some(0), Some(u128::MAX), None] {
        let mut state = reset_values.clone();
        let mut memo = HashMap::with_capacity(visited.len());
        for _ in 0..=CAPTURES {
            memo.clear();
            for &(id, port, width) in &inputs {
                let value = if m.is_declared_clock_port(port) {
                    u128::from(!m.clock_uses_falling_edge(port))
                } else if m.declared_reset_ports().any(|reset| reset == port) {
                    u128::from(!m.reset_is_active_high(port))
                } else {
                    filled.unwrap_or_else(|| rng.gen::<u128>()) & bitmask(width)
                };
                memo.insert(id, value);
            }
            memo.extend(state_reads.iter().map(|&(id, flop)| (id, state[&flop])));
            let value = evaluate_node_under_assignment(m, root, 0, &offsets, &mut memo, None);
            if value != *first.get_or_insert(value) {
                return Some(true);
            }

            for &id in &active_flops {
                let flop = flops[&id];
                if flop.enable.is_none_or(|enable| {
                    evaluate_node_under_assignment(m, enable, 0, &offsets, &mut memo, None) != 0
                }) {
                    state.insert(
                        id,
                        evaluate_node_under_assignment(m, flop.d?, 0, &offsets, &mut memo, None)
                            & bitmask(flop.width),
                    );
                }
            }
        }
    }
    Some(false)
}

/// Test-only convenience wrapper: the MERGE-limit semantic proof over the
/// concrete (non-quotient) endpoint identity. Production `cone_proof`
/// inlines `semantic_cone_proof_with_limits` so it can thread the
/// bisimulation quotient; the budget regression tests use this short form.
#[cfg(test)]
fn semantic_cone_proof(
    m: &Module,
    node_id: NodeId,
    endpoint_memo: &mut HashMap<NodeId, BTreeSet<LeafEndpoint>>,
) -> Option<SemanticConeProof> {
    semantic_cone_proof_with_limits(m, node_id, endpoint_memo, MERGE_SEMANTIC_LIMITS, None)
}

fn semantic_cone_proof_with_limits(
    m: &Module,
    node_id: NodeId,
    endpoint_memo: &mut HashMap<NodeId, BTreeSet<LeafEndpoint>>,
    limits: SemanticProofLimits,
    quotient: Option<&HashMap<FlopId, FlopId>>,
) -> Option<SemanticConeProof> {
    let (endpoints, assignment_count) =
        semantic_proof_eligibility(m, node_id, endpoint_memo, limits, quotient)?;
    let mut endpoint_offsets: HashMap<LeafEndpoint, u32> = HashMap::new();
    let mut next_offset = 0u32;
    for endpoint in &endpoints {
        endpoint_offsets.insert(*endpoint, next_offset);
        next_offset += endpoint.width();
    }

    let mut outputs = Vec::with_capacity(assignment_count);
    for assignment in 0..assignment_count {
        let mut memo: HashMap<NodeId, u128> = HashMap::new();
        outputs.push(evaluate_node_under_assignment(
            m,
            node_id,
            assignment as u128,
            &endpoint_offsets,
            &mut memo,
            quotient,
        ));
    }

    let mut kept_endpoints = Vec::new();
    let mut kept_offsets = Vec::new();
    for endpoint in &endpoints {
        let offset = endpoint_offsets[endpoint];
        let endpoint_mask = bitmask(endpoint.width()) << offset;
        let independent = outputs.iter().enumerate().all(|(assignment, value)| {
            let canonical_assignment = (assignment as u128) & !endpoint_mask;
            *value == outputs[canonical_assignment as usize]
        });
        if !independent {
            kept_offsets.push(offset);
            kept_endpoints.push(*endpoint);
        }
    }

    if kept_endpoints.len() != endpoints.len() {
        let kept_support_bits: u32 = kept_endpoints.iter().map(|endpoint| endpoint.width()).sum();
        let kept_assignment_count = 1usize << kept_support_bits;
        let mut reduced_outputs = Vec::with_capacity(kept_assignment_count);
        for reduced_assignment in 0..kept_assignment_count {
            let mut reduced_offset = 0u32;
            let mut original_assignment = 0u128;
            for (endpoint, original_offset) in kept_endpoints.iter().zip(kept_offsets.iter()) {
                let value =
                    ((reduced_assignment as u128) >> reduced_offset) & bitmask(endpoint.width());
                original_assignment |= value << original_offset;
                reduced_offset += endpoint.width();
            }
            reduced_outputs.push(outputs[original_assignment as usize]);
        }
        return Some(SemanticConeProof {
            endpoints: kept_endpoints,
            outputs: reduced_outputs,
        });
    }

    Some(SemanticConeProof { endpoints, outputs })
}

struct CleanupAssignments {
    offsets: HashMap<LeafEndpoint, u32>,
    projected_inputs: Vec<(NodeId, u32, u32)>,
    count: usize,
}

fn cleanup_exact_assignments(
    m: &Module,
    node_id: NodeId,
    endpoint_memo: &mut HashMap<NodeId, BTreeSet<LeafEndpoint>>,
) -> Option<CleanupAssignments> {
    // Keep exhaustive cleanup smaller than the semantic merge pass.
    if m.nodes[node_id as usize].width() > 8 {
        return None;
    }

    let endpoints = collect_leaf_endpoints(m, node_id, endpoint_memo, None);
    if endpoints.len() > MAX_SEMANTIC_EXACT_ENDPOINTS {
        return None;
    }

    let support_bits: u32 = endpoints.iter().map(|endpoint| endpoint.width()).sum();
    let needs_projection = support_bits > CLEANUP_SEMANTIC_LIMITS.max_support_bits;
    if needs_projection
        && !endpoints
            .iter()
            .any(|endpoint| matches!(endpoint, LeafEndpoint::PrimaryInput { .. }))
    {
        return None;
    }

    let mut seen = HashSet::new();
    if !cone_within_node_budget(
        m,
        node_id,
        CLEANUP_SEMANTIC_LIMITS.max_cone_nodes,
        &mut seen,
    ) {
        return None;
    }

    // A wide primary input can fit the budget when this cone reads only
    // low slices of it. Account for all reads before fixing any upper bits.
    let mut used_widths = HashMap::<PortId, u32>::new();
    if needs_projection {
        for &id in &seen {
            if let Node::Gate { op, operands, .. } = &m.nodes[id as usize] {
                for (index, &operand) in operands.iter().enumerate() {
                    if let Node::PrimaryInput { port, width } = m.nodes[operand as usize] {
                        let needed = op.primary_input_bits_used(index, width);
                        used_widths
                            .entry(port)
                            .and_modify(|used| *used = (*used).max(needed))
                            .or_insert(needed);
                    }
                }
            }
        }
    }

    let mut offsets = HashMap::new();
    let mut support_bits = 0;
    for endpoint in endpoints {
        let width = match endpoint {
            LeafEndpoint::PrimaryInput { port, width } => {
                used_widths.get(&port).copied().unwrap_or(width)
            }
            _ => endpoint.width(),
        };
        offsets.insert(endpoint, support_bits);
        support_bits += width;
    }
    if support_bits > CLEANUP_SEMANTIC_LIMITS.max_support_bits {
        return None;
    }
    let count = assignment_count_for_support(support_bits)?;
    if !semantic_work_within_budget(count, seen.len(), CLEANUP_SEMANTIC_LIMITS.max_work_units) {
        return None;
    }

    let projected_inputs = seen
        .into_iter()
        .filter_map(|id| {
            let Node::PrimaryInput { port, width } = m.nodes[id as usize] else {
                return None;
            };
            let used = *used_widths.get(&port)?;
            (used < width).then(|| {
                (
                    id,
                    offsets[&LeafEndpoint::PrimaryInput { port, width }],
                    used,
                )
            })
        })
        .collect();
    Some(CleanupAssignments {
        offsets,
        projected_inputs,
        count,
    })
}

fn cleanup_exact_value(
    m: &Module,
    node_id: NodeId,
    endpoint_memo: &mut HashMap<NodeId, BTreeSet<LeafEndpoint>>,
    exact_memo: &mut HashMap<NodeId, Option<u128>>,
) -> Option<u128> {
    if let Some(value) = exact_memo.get(&node_id) {
        return *value;
    }
    let exact = match &m.nodes[node_id as usize] {
        Node::Gate {
            op,
            operands,
            width: 1,
            ..
        } if matches!(
            op,
            GateOp::Eq | GateOp::Neq | GateOp::Lt | GateOp::Gt | GateOp::Le | GateOp::Ge
        ) && operands.len() == 2 =>
        {
            crate::gen::cone::obvious_unsigned_compare_result(m, *op, operands[0], operands[1])
        }
        Node::Gate {
            op: GateOp::Shl | GateOp::Shr,
            ..
        } => crate::gen::cone::prove_node_exact_value_from_bounds(m, node_id),
        _ => None,
    }
    .or_else(|| semantic_exact_value(m, node_id, endpoint_memo));
    exact_memo.insert(node_id, exact);
    exact
}

fn semantic_exact_value(
    m: &Module,
    node_id: NodeId,
    endpoint_memo: &mut HashMap<NodeId, BTreeSet<LeafEndpoint>>,
) -> Option<u128> {
    let plan = cleanup_exact_assignments(m, node_id, endpoint_memo)?;
    let mut memo = HashMap::new();
    let mut value_at = |assignment: usize| {
        let assignment = assignment as u128;
        memo.clear();
        for &(id, offset, width) in &plan.projected_inputs {
            // Seed only the bits this input can contribute to the cone.
            memo.insert(id, (assignment >> offset) & bitmask(width));
        }
        evaluate_node_under_assignment(m, node_id, assignment, &plan.offsets, &mut memo, None)
    };
    let first = value_at(0);
    (1..plan.count)
        .all(|assignment| value_at(assignment) == first)
        .then_some(first)
}

fn cone_proof(
    m: &Module,
    node_id: NodeId,
    structural_memo: &mut HashMap<NodeId, StructuralSigId>,
    structural_ctx: &mut StructuralSignatureCtx,
    endpoint_memo: &mut HashMap<NodeId, BTreeSet<LeafEndpoint>>,
    semantic_memo: &mut HashMap<NodeId, Option<SemanticConeProof>>,
    quotient: Option<&HashMap<FlopId, FlopId>>,
) -> ConeProof {
    if let Some(proof) = semantic_memo.get(&node_id) {
        if let Some(proof) = proof {
            return ConeProof::Semantic(proof.clone());
        }
    } else {
        let proof = semantic_cone_proof_with_limits(
            m,
            node_id,
            endpoint_memo,
            MERGE_SEMANTIC_LIMITS,
            quotient,
        );
        semantic_memo.insert(node_id, proof);
        if let Some(Some(proof)) = semantic_memo.get(&node_id) {
            return ConeProof::Semantic(proof.clone());
        }
    }

    ConeProof::Structural(structural_node_sig_id(
        m,
        node_id,
        structural_memo,
        structural_ctx,
        quotient,
    ))
}

/// Merge duplicate combinational gates after every cone is known.
///
/// This is the first bounded semantic fragment of the `EGraph` intent:
/// under `identity_mode = node-id` with requested/effective `EGraph`,
/// two gates can collapse even when their literal subgraph shapes
/// differ, and a gate can fold to an existing endpoint or constant,
/// provided ANVIL can prove they implement the same function over the
/// same canonical leaf endpoints.
///
/// The proof is intentionally bounded:
///
/// - first try the same endpoint-aware proof machinery used by state;
/// - use bounded small-support semantic truth tables when available;
/// - otherwise fall back to the already-normalized structural proof.
///
/// Returns the number of gates rewired to an earlier canonical node.
pub fn merge_equivalent_gates(m: &mut Module) -> u32 {
    use crate::config::{FactorizationLevel, IdentityMode};

    if m.identity_mode != IdentityMode::NodeId
        || m.effective_factorization_level() < FactorizationLevel::EGraph
    {
        return 0;
    }

    let mut canonical_by_sig: HashMap<GateSignature, NodeId> = HashMap::new();
    let mut structural_memo: HashMap<NodeId, StructuralSigId> = HashMap::new();
    let mut structural_ctx = StructuralSignatureCtx::default();
    let mut endpoint_memo: HashMap<NodeId, BTreeSet<LeafEndpoint>> = HashMap::new();
    let mut semantic_memo: HashMap<NodeId, Option<SemanticConeProof>> = HashMap::new();
    let mut node_remap: HashMap<NodeId, NodeId> = HashMap::new();
    let mut removed = 0u32;

    for node_id in 0..m.nodes.len() as NodeId {
        let width = m.nodes[node_id as usize].width();
        let is_gate = matches!(&m.nodes[node_id as usize], Node::Gate { .. });
        let sig = GateSignature {
            width,
            proof: cone_proof(
                m,
                node_id,
                &mut structural_memo,
                &mut structural_ctx,
                &mut endpoint_memo,
                &mut semantic_memo,
                None,
            ),
        };
        if is_gate {
            if let Some(&canonical) = canonical_by_sig.get(&sig) {
                node_remap.insert(node_id, canonical);
                removed += 1;
            } else {
                canonical_by_sig.insert(sig, node_id);
            }
        } else {
            canonical_by_sig.entry(sig).or_insert(node_id);
        }
    }

    if removed == 0 {
        return 0;
    }

    removed -= prune_duplicate_operand_remaps(m, &mut node_remap);
    if removed == 0 {
        return 0;
    }

    for node in &mut m.nodes {
        if let Node::Gate { operands, .. } = node {
            for operand in operands.iter_mut() {
                rewrite_node_id_if_mapped(operand, &node_remap);
            }
        }
    }
    for (_, root) in &mut m.drives {
        rewrite_node_id_if_mapped(root, &node_remap);
    }
    rewrite_instance_inputs_from_partial_map(m, &node_remap);
    for flop in &mut m.flops {
        rewrite_flop_from_partial_map(flop, &node_remap);
    }

    rebuild_instance_tables(m);
    removed
}

/// Merge duplicate flops after every D-cone is known.
///
/// This is the first conservative stateful extension of the
/// NodeId-as-identity doctrine: a flop's identity cannot be decided
/// at birth because its semantics are not known until the worklist
/// finishes building `d`. After that point, if two reset-defined flops have the
/// same emitted state signature (`width`, reset, and a D-cone with the
/// same canonical leaf endpoints plus the same currently-proven
/// functionality), every consumer of the duplicate Q can safely be
/// redirected to the canonical Q. Clock domain is part of that emitted
/// state signature: two equal-looking flops in different domains are
/// distinct state elements.
///
/// The pass is gated by the effective identity mode:
///
/// - `identity_mode = relaxed` or effective level `None` => no merge.
/// - `identity_mode = node-id` and effective level `>= Cse` => the
///   endpoint-preserving state-identity pass is enabled.
///
/// The merge is intentionally conservative:
///
/// - keeps resetless flops independent, since matching D-cones need
///   a clock transition before they establish equal state;
/// - compares D-cones by a leaf-aware proof form: bounded small-support
///   semantic signature when available, otherwise a structural
///   signature over the already-normalized IR;
/// - treats exact reset-defined self-hold (`D == own Q` with a reset)
///   as a coinductive proof class whose own-Q endpoint is intentionally
///   alpha-renamed away;
/// - treats "same functionality" as the doctrine, while only claiming
///   the proof subset the current normalization ladder can actually
///   establish today;
/// - ignores construction-only provenance (`FlopKind`, cleared
///   `FlopMux` operands) once `d` exists;
/// - preserves first occurrence as canonical.
///
/// Returns the number of removed duplicate flops.
pub fn merge_equivalent_flops(m: &mut Module) -> u32 {
    use crate::config::{FactorizationLevel, IdentityMode};

    if m.flops.len() < 2 {
        return 0;
    }
    if m.identity_mode != IdentityMode::NodeId
        || m.effective_factorization_level() < FactorizationLevel::Cse
    {
        return 0;
    }

    let mut canonical_by_sig: HashMap<FlopSignature, FlopId> = HashMap::new();
    let mut structural_memo: HashMap<NodeId, StructuralSigId> = HashMap::new();
    let mut structural_ctx = StructuralSignatureCtx::default();
    let mut endpoint_memo: HashMap<NodeId, BTreeSet<LeafEndpoint>> = HashMap::new();
    let mut semantic_memo: HashMap<NodeId, Option<SemanticConeProof>> = HashMap::new();
    let mut old_to_canonical_old: Vec<FlopId> = (0..m.flops.len() as FlopId).collect();
    let mut removed = 0u32;

    for flop in &m.flops {
        let Some(d) = flop.d else {
            return 0;
        };
        if flop.reset_kind == ResetKind::None {
            continue;
        }
        let sig = FlopSignature {
            width: flop.width,
            clock_domain: m.flop_domain(flop.id),
            d: flop_d_signature(
                m,
                flop,
                d,
                &mut structural_memo,
                &mut structural_ctx,
                &mut endpoint_memo,
                &mut semantic_memo,
            ),
            enable: flop.enable.map(|enable| {
                structural_node_sig_id(m, enable, &mut structural_memo, &mut structural_ctx, None)
            }),
            reset_val: flop.reset_val,
            reset_kind: flop.reset_kind,
        };
        if let Some(&canonical_old) = canonical_by_sig.get(&sig) {
            old_to_canonical_old[flop.id as usize] = canonical_old;
            removed += 1;
        } else {
            canonical_by_sig.insert(sig, flop.id);
        }
    }

    finalize_flop_merge(m, old_to_canonical_old, removed)
}

/// Shared tail of every flop-merge pass.
///
/// Given `old_to_canonical_old` — each old `FlopId` mapped to the
/// canonical old `FlopId` it collapses into, with every canonical (and
/// every un-merged) flop mapping to itself — and the `removed` duplicate
/// count, this keeps flop endpoints required by distinct mux branches,
/// renumbers the surviving flops densely, rewires every remaining Q
/// consumer / virtual flop dep / explicit clock-domain entry to the
/// canonical state element, and rebuilds the instance dedup tables.
///
/// The tail is partition-agnostic: it does not care *why* two flops were
/// proven equal, only which one survives. Both
/// [`merge_equivalent_flops`] (exact signature partition) and
/// [`merge_bisimilar_flops`] (bisimulation partition) build an
/// `old_to_canonical_old` map and hand it here.
fn finalize_flop_merge(m: &mut Module, mut old_to_canonical_old: Vec<FlopId>, removed: u32) -> u32 {
    if removed == 0 {
        return 0;
    }

    let removed = removed
        - retain_mux_branch_states(m, &mut old_to_canonical_old, |node| match node {
            Node::FlopQ { flop, .. } => Some(*flop),
            _ => None,
        });
    if removed == 0 {
        return 0;
    }
    let old_to_new = dense_state_ids(&old_to_canonical_old);

    let mut q_node_remap: HashMap<NodeId, NodeId> = HashMap::new();
    for old in 0..m.flops.len() as FlopId {
        let canonical_old = old_to_canonical_old[old as usize];
        if canonical_old != old {
            q_node_remap.insert(m.flops[old as usize].q, m.flops[canonical_old as usize].q);
        }
    }

    let old_flops = std::mem::take(&mut m.flops);
    let mut new_flops: Vec<Flop> = Vec::with_capacity(old_flops.len() - removed as usize);
    for mut flop in old_flops {
        let old = flop.id as usize;
        if old_to_canonical_old[old] != flop.id {
            continue;
        }
        flop.id = old_to_new[old];
        rewrite_flop_from_partial_map(&mut flop, &q_node_remap);
        new_flops.push(flop);
    }
    m.flops = new_flops;

    for node in &mut m.nodes {
        match node {
            Node::PrimaryInput { .. }
            | Node::Constant { .. }
            | Node::InstanceOutput { .. }
            | Node::MemRead { .. }
            | Node::FsmOut { .. } => {}
            Node::FlopQ { flop, .. } => {
                *flop = old_to_new[*flop as usize];
            }
            Node::Gate { operands, deps, .. } => {
                for operand in operands.iter_mut() {
                    rewrite_node_id_if_mapped(operand, &q_node_remap);
                }
                deps.remap_flop_virtuals(&old_to_new);
            }
        }
    }

    for (_, root) in &mut m.drives {
        rewrite_node_id_if_mapped(root, &q_node_remap);
    }
    rewrite_instance_inputs_from_partial_map(m, &q_node_remap);
    for flop in &mut m.flops {
        rewrite_flop_from_partial_map(flop, &q_node_remap);
    }

    remap_explicit_flop_domains_after_merge(m, &old_to_canonical_old, &old_to_new);
    rebuild_instance_tables(m);
    removed
}

fn remap_explicit_flop_domains_after_merge(
    m: &mut Module,
    old_to_canonical_old: &[FlopId],
    old_to_new: &[FlopId],
) {
    if m.flop_domains.is_empty() {
        return;
    }

    let old_domains = std::mem::take(&mut m.flop_domains);
    let mut new_domains = BTreeMap::new();
    for old in 0..old_to_canonical_old.len() {
        let old_id = old as FlopId;
        if old_to_canonical_old[old] != old_id {
            continue;
        }
        if let Some(domain) = old_domains.get(&old_id).copied() {
            new_domains.insert(old_to_new[old], domain);
        }
    }
    m.flop_domains = new_domains;
}

fn flop_d_signature(
    m: &Module,
    flop: &Flop,
    d: NodeId,
    structural_memo: &mut HashMap<NodeId, StructuralSigId>,
    structural_ctx: &mut StructuralSignatureCtx,
    endpoint_memo: &mut HashMap<NodeId, BTreeSet<LeafEndpoint>>,
    semantic_memo: &mut HashMap<NodeId, Option<SemanticConeProof>>,
) -> FlopDSignature {
    if d == flop.q {
        return FlopDSignature::ResetDefinedSelfHold;
    }

    FlopDSignature::Cone(cone_proof(
        m,
        d,
        structural_memo,
        structural_ctx,
        endpoint_memo,
        semantic_memo,
        None,
    ))
}

/// Bucket-size cap for the bisimulation partition refinement.
///
/// Only `(width, reset_kind, reset_val, clock_domain)` buckets with at most
/// this many flops are refined; larger buckets fall back to the exact
/// [`merge_equivalent_flops`] pass only. This bounds the `O(k² · iters)`
/// refinement (`iters ≤ k`) on pathological modules without ever silently
/// dropping a candidate — the over-cap bucket simply keeps the conservative
/// (exact-only) result. The cap is deliberately generous: a generated leaf
/// rarely holds this many flops sharing one exact `(width, reset, domain)`
/// shape, so it almost never triggers
/// (`docs/decisions/0007-identity-deepening-first-extension.md`).
const N_BISIM_FLOPS: usize = 64;

/// Stable, total discriminant for `ResetKind` so it can key the bisimulation
/// bucket map deterministically (`ResetKind` is `Hash`/`Eq` but not `Ord`).
fn reset_kind_discriminant(kind: ResetKind) -> u8 {
    match kind {
        ResetKind::None => 0,
        ResetKind::Sync => 1,
        ResetKind::Async => 2,
    }
}

/// Merge flops proven sequentially equivalent by bounded bisimulation.
///
/// This is the first `IDENTITY-DEEPENING` extension (decision `0007`): a
/// **default-off, opt-in** greatest-fixpoint partition refinement that lifts
/// the recorded mutually-recursive-register / non-exact-feedback no-merge
/// boundary (`reset-defined-self-hold-flop-identity`) at the flop level. It
/// strictly generalizes — and never retires — the exact self-hold and
/// same-endpoint D-cone classes already merged by
/// [`merge_equivalent_flops`].
///
/// Gating (all required):
///
/// - the opt-in `Module::bisimulation_flop_merge` knob (default `false`, so
///   emitted RTL stays byte-identical unless explicitly requested);
/// - `identity_mode = node-id` with effective `factorization_level`
///   `e-graph` (the same rung that already gates semantic gate merge);
/// - at least two flops, all with a settled D-cone.
///
/// Algorithm (Kanellakis–Smolka coarsest stable partition):
///
/// 1. **Base case.** Bucket flops by `(width, reset_kind, reset_val,
///    clock_domain)`. Different buckets are never identified — a reset-value
///    mismatch fails the `t = 0` base case and a domain mismatch is unsound.
///    **Resetless flops (`reset_kind = None`) are pinned as singletons**:
///    with no reset there is no provable equal initial state, so a
///    state correspondence has no base case and bisimulation cannot soundly
///    fire. The exact pass also leaves resetless flops independent.
/// 2. **Refinement step.** Within a refinable bucket, keep two flops in one
///    class iff their D-cones — with every `FlopQ` endpoint rewritten to its
///    *current class representative* (the quotient signature) — are proven
///    equal by the existing bounded endpoint-preserving proof over the
///    quotient endpoint set. Split classes whose members disagree; repeat
///    until no class splits.
/// 3. **Soundness (coinduction).** At the fixpoint the partition is a
///    bisimulation: reset makes every class's members equal at `t = 0`, and
///    the stable quotient transition preserves equality, so corresponding
///    `Q`s are equal for all time. Merging them is observationally sound.
///
/// Over-budget D-cones (beyond the 12-bit / 128-node / 131072-work
/// `MERGE_SEMANTIC_LIMITS`) take the structural fallback inside `cone_proof`;
/// a candidate that cannot be discharged simply stays split (never a guess).
///
/// Returns the number of removed duplicate flops; the surviving rewrite is
/// the shared [`finalize_flop_merge`].
pub fn merge_bisimilar_flops(m: &mut Module) -> u32 {
    use crate::config::{FactorizationLevel, IdentityMode};

    if !m.bisimulation_flop_merge {
        return 0;
    }
    if m.flops.len() < 2 {
        return 0;
    }
    if m.identity_mode != IdentityMode::NodeId
        || m.effective_factorization_level() < FactorizationLevel::EGraph
    {
        return 0;
    }
    // Every flop must have a settled D-cone (mirrors `merge_equivalent_flops`).
    if m.flops.iter().any(|flop| flop.d.is_none()) {
        return 0;
    }

    // The coarsest stable bisimulation partition of `m`'s flops. `None` when
    // no bucket is refinable (the exact pass already settled everything ⇒ no
    // bisimulation merge). Factored into `bisimulation_partition` so the
    // cross-module whole-module sequential-equivalence proof
    // (`IDENTITY-DEEPENING.3b`) can reuse the identical refinement on a
    // combined module without duplicating it.
    let classes = match bisimulation_partition(m) {
        Some(classes) => classes,
        None => return 0,
    };

    // Collapse each converged class onto its representative (min `FlopId`).
    let mut old_to_canonical_old: Vec<FlopId> = (0..m.flops.len() as FlopId).collect();
    let mut removed = 0u32;
    for class in &classes {
        let rep = *class.iter().min().expect("partition class is non-empty");
        for &flop in class {
            if flop != rep {
                old_to_canonical_old[flop as usize] = rep;
                removed += 1;
            }
        }
    }

    finalize_flop_merge(m, old_to_canonical_old, removed)
}

/// Compute the coarsest stable bisimulation partition of `m`'s flops by
/// greatest-fixpoint refinement (the core of [`merge_bisimilar_flops`],
/// factored out so the cross-module whole-leaf-module sequential-equivalence
/// proof can reuse the *identical* refinement on a combined module —
/// `IDENTITY-DEEPENING.3b`).
///
/// Returns each equivalence class as an ascending-`FlopId` `Vec`, the classes
/// in deterministic order. Returns `None` when no `(width, reset_kind,
/// reset_val, domain)` bucket is reset-defined with at least two flops inside
/// the `N_BISIM_FLOPS` cap — i.e. nothing the exact pass has not already
/// settled, so [`merge_bisimilar_flops`] returns `0` without touching the
/// module (preserving its byte-identical behaviour).
///
/// **Non-mutating.** Callers must ensure every flop has a settled D-cone.
/// Resetless flops are pinned to singleton classes: with no reset there is no
/// provable equal initial state, so a state correspondence has no base case.
fn bisimulation_partition(m: &Module) -> Option<Vec<Vec<FlopId>>> {
    // Base case: bucket by (width, reset_kind, reset_val, clock_domain).
    let mut buckets: BTreeMap<(u32, u8, u128, u32), Vec<FlopId>> = BTreeMap::new();
    for flop in &m.flops {
        let key = (
            flop.width,
            reset_kind_discriminant(flop.reset_kind),
            flop.reset_val,
            m.flop_domain(flop.id),
        );
        buckets.entry(key).or_default().push(flop.id);
    }

    // Initial partition. A bucket is refinable only when it is reset-defined
    // (discriminant != 0), has at least two flops, and is within the cap;
    // every other flop is pinned to its own singleton class (never merged
    // here). `classes` is built in BTreeMap key order, each class in
    // ascending `FlopId` order, so the whole pass is deterministic.
    let mut classes: Vec<Vec<FlopId>> = Vec::new();
    let mut has_refinable = false;
    for ((_, reset_disc, _, _), bucket) in &buckets {
        let reset_defined = *reset_disc != reset_kind_discriminant(ResetKind::None);
        if reset_defined && bucket.len() >= 2 && bucket.len() <= N_BISIM_FLOPS {
            has_refinable = true;
            classes.push(bucket.clone());
        } else {
            for &flop in bucket {
                classes.push(vec![flop]);
            }
        }
    }
    if !has_refinable {
        return None;
    }

    // Greatest-fixpoint refinement: split until no class splits.
    loop {
        // `rep_map` covers ALL flops: each flop -> the min `FlopId` in its
        // class (its quotient class representative).
        let mut rep_map: HashMap<FlopId, FlopId> = HashMap::new();
        for class in &classes {
            let rep = *class.iter().min().expect("partition class is non-empty");
            for &flop in class {
                rep_map.insert(flop, rep);
            }
        }

        // GOTCHA (decision 0007 / `.2a`): the structural / endpoint /
        // semantic memos are `NodeId`-keyed and assume a FIXED endpoint
        // identity. The class map changes between iterations, so a stale
        // memo would be unsound — rebuild all four fresh each iteration.
        let mut structural_memo: HashMap<NodeId, StructuralSigId> = HashMap::new();
        let mut structural_ctx = StructuralSignatureCtx::default();
        let mut endpoint_memo: HashMap<NodeId, BTreeSet<LeafEndpoint>> = HashMap::new();
        let mut semantic_memo: HashMap<NodeId, Option<SemanticConeProof>> = HashMap::new();

        let mut next_classes: Vec<Vec<FlopId>> = Vec::with_capacity(classes.len());
        let mut any_split = false;

        for class in &classes {
            if class.len() < 2 {
                next_classes.push(class.clone());
                continue;
            }

            // Quotient update signature per member (every `FlopQ` -> class rep).
            type UpdateProof = (ConeProof, Option<StructuralSigId>);
            let signed: Vec<(FlopId, UpdateProof)> = class
                .iter()
                .map(|&flop_id| {
                    let flop = &m.flops[flop_id as usize];
                    let d = flop.d.expect("d present (caller checks settled D-cones)");
                    let proof = cone_proof(
                        m,
                        d,
                        &mut structural_memo,
                        &mut structural_ctx,
                        &mut endpoint_memo,
                        &mut semantic_memo,
                        Some(&rep_map),
                    );
                    let enable = flop.enable.map(|enable| {
                        structural_node_sig_id(
                            m,
                            enable,
                            &mut structural_memo,
                            &mut structural_ctx,
                            Some(&rep_map),
                        )
                    });
                    (flop_id, (proof, enable))
                })
                .collect();

            // Deterministic, order-stable grouping by signature equality:
            // members keep their ascending-`FlopId` order; each joins the
            // first existing group with an equal signature, else opens a new
            // one. (No `HashMap` over signatures — that would leak iteration
            // order into the emitted RTL.)
            let mut groups: Vec<(UpdateProof, Vec<FlopId>)> = Vec::new();
            for (flop_id, proof) in signed {
                if let Some(slot) = groups.iter_mut().find(|(sig, _)| *sig == proof) {
                    slot.1.push(flop_id);
                } else {
                    groups.push((proof, vec![flop_id]));
                }
            }

            if groups.len() > 1 {
                any_split = true;
            }
            for (_, members) in groups {
                next_classes.push(members);
            }
        }

        classes = next_classes;
        if !any_split {
            break;
        }
    }

    Some(classes)
}

/// Union flop-count cap for the cross-module sequential-equivalence proof.
///
/// `modules_sequentially_equivalent` materializes a combined module holding both
/// candidates' flops, so the bisimulation refinement on that union is bounded by
/// `O(k² · iters)` with `k = a.flops + b.flops`. Pairs whose combined flop count
/// exceeds this cap are skipped (the pair conservatively fails to merge, never a
/// guess). Mirrors [`N_BISIM_FLOPS`]; chosen so every combined `(width, reset,
/// domain)` bucket also stays within the per-bucket [`N_BISIM_FLOPS`] refinement
/// cap (`IDENTITY-DEEPENING.3b`, decision `0008`).
const N_BISIM_MODULE_FLOPS: usize = 64;

/// Whether `m` is inside the first-cut scope of the whole-leaf-module
/// sequential-equivalence proof (`IDENTITY-DEEPENING.3b`, decision `0008`).
///
/// Eligible: a **stateful flops-only leaf module** — it has local flops, every
/// flop has a settled D-cone and a real reset (resetless flops have no `t = 0`
/// base case, so a cross-module state correspondence is unprovable and the
/// module is conservatively skipped, carrying the `0007`/`.2b` resetless
/// boundary forward), and it has no memories, FSMs, child instances, width
/// parameter, packed-aggregate projection, or explicit multi-clock domains.
/// Each exclusion is a separately-recorded boundary / named future leaf, none
/// retired.
pub(crate) fn sequential_leaf_eligible(m: &Module) -> bool {
    m.has_local_flops()
        && !m.has_local_memories()
        && !m.has_local_fsms()
        && m.instances.is_empty()
        && m.param_env.is_none()
        && m.aggregate_layout.is_none()
        && m.clock_domains.is_empty()
        && m.flops
            .iter()
            .all(|flop| flop.reset_kind != ResetKind::None)
        && m.flops.iter().all(|flop| flop.d.is_some())
}

/// A sorted `(PortId, width)` port shape (one side of a module interface).
type PortShape = Vec<(PortId, u32)>;

/// `(sorted inputs, sorted outputs)` keyed by `(PortId, width)`. Two modules
/// with equal keys have identical public interfaces, so rewriting instances of
/// one to the other preserves every parent-side port-id binding (the same
/// interface base case `dedup_semantic_modules` enforces).
fn module_port_key(m: &Module) -> (PortShape, PortShape) {
    let mut inputs: PortShape = m.inputs.iter().map(|p| (p.id, p.width)).collect();
    let mut outputs: PortShape = m.outputs.iter().map(|p| (p.id, p.width)).collect();
    inputs.sort_unstable();
    outputs.sort_unstable();
    (inputs, outputs)
}

/// Shift every `NodeId` inside a `FlopMux` by `node_offset` (used when copying
/// module `b`'s flops into the combined proof module). The proof itself never
/// reads `FlopMux`, but keeping the combined module internally consistent avoids
/// dangling ids if any future reader does.
fn shift_flop_mux(mux: &FlopMux, node_offset: NodeId) -> FlopMux {
    match mux {
        FlopMux::None => FlopMux::None,
        FlopMux::OneHot(arms) => FlopMux::OneHot(
            arms.iter()
                .map(|arm| MuxArm {
                    data: arm.data + node_offset,
                    sel: arm.sel + node_offset,
                })
                .collect(),
        ),
        FlopMux::Encoded { sel, data } => FlopMux::Encoded {
            sel: sel + node_offset,
            data: data.iter().map(|d| d + node_offset).collect(),
        },
    }
}

/// Materialize the temporary **combined module** `a.nodes ++ b.nodes` /
/// `a.flops ++ b.flops` used by the cross-module proof.
///
/// `b`'s `NodeId`s are offset by `a.nodes.len()` and its `FlopId`s by
/// `a.flops.len()`; every operand / `FlopQ` / flop `d`/`q`/`mux` reference is
/// remapped accordingly. Crucially, `b`'s `PrimaryInput { port, width }` nodes
/// keep their `port`, so A's and B's primary inputs **unify for free** in the
/// shared `LeafEndpoint::PrimaryInput { port, width }` vocabulary — that is what
/// makes a single bisimulation class span flops from *both* modules
/// (`IDENTITY-DEEPENING.3b.1`). Only the fields the proof reads (`nodes`,
/// `flops`) are populated; everything else is `Module::default()`.
fn build_combined_module(a: &Module, b: &Module) -> Module {
    let node_offset = a.nodes.len() as NodeId;
    let flop_offset = a.flops.len() as FlopId;

    let mut nodes: Vec<Node> = a.nodes.clone();
    for node in &b.nodes {
        nodes.push(match node {
            Node::PrimaryInput { port, width } => Node::PrimaryInput {
                port: *port,
                width: *width,
            },
            Node::Constant { width, value } => Node::Constant {
                width: *width,
                value: *value,
            },
            Node::FlopQ { flop, width } => Node::FlopQ {
                flop: flop + flop_offset,
                width: *width,
            },
            Node::InstanceOutput {
                instance,
                port,
                width,
            } => Node::InstanceOutput {
                instance: *instance,
                port: *port,
                width: *width,
            },
            Node::MemRead {
                mem,
                read_port,
                width,
            } => Node::MemRead {
                mem: *mem,
                read_port: *read_port,
                width: *width,
            },
            Node::FsmOut { fsm, width } => Node::FsmOut {
                fsm: *fsm,
                width: *width,
            },
            Node::Gate {
                op,
                operands,
                width,
                deps,
            } => Node::Gate {
                op: *op,
                operands: operands.iter().map(|o| o + node_offset).collect(),
                width: *width,
                deps: deps.clone(),
            },
        });
    }

    let mut flops: Vec<Flop> = a.flops.clone();
    for flop in &b.flops {
        flops.push(Flop {
            id: flop.id + flop_offset,
            width: flop.width,
            d: flop.d.map(|d| d + node_offset),
            q: flop.q + node_offset,
            reset_val: flop.reset_val,
            reset_kind: flop.reset_kind,
            enable: flop.enable.map(|enable| enable + node_offset),
            kind: flop.kind,
            mux: shift_flop_mux(&flop.mux, node_offset),
        });
    }

    Module {
        nodes,
        flops,
        ..Module::default()
    }
}

/// Prove two stateful flops-only leaf modules observationally (sequentially)
/// equivalent by a **bounded cross-module bisimulation**
/// (`IDENTITY-DEEPENING.3b`, decision `0008`).
///
/// This is the sequential generalization of the combinational
/// `dedup_semantic_modules` truth-table proof: it lifts the flop-level
/// greatest-fixpoint partition refinement ([`bisimulation_partition`]) to the
/// disjoint union of both modules' flops, then proves every output cone equal
/// under the resulting state quotient.
///
/// Steps (decision `0008`):
///
/// 1. **Interface base case.** Identical input & output ports by
///    `(PortId, width)` (so an instance rewrite preserves every parent-side
///    binding), matching clock and reset bindings, the same clock edge,
///    and the same reset polarity. Both modules must be [`sequential_leaf_eligible`], and the
///    combined flop count within [`N_BISIM_MODULE_FLOPS`].
/// 2. **State correspondence.** Materialize the combined module (A's and B's
///    primary inputs unified by `(PortId, width)`) and run the coarsest stable
///    bisimulation partition on its union state. Same-class flops (possibly from
///    both modules) provably hold equal values for all time (reset base case +
///    stable quotient transition — the `.2b` coinduction, now across two
///    machines).
/// 3. **Output equality.** For every output port, A's drive cone equals B's
///    drive cone under the *final* quotient (one shared structural interner makes
///    the proof ids mutually comparable; the fixed quotient keeps the
///    `NodeId`-keyed memos sound across all ports).
///
/// Returns `true` only when all three hold. Any over-budget cone, interface
/// mismatch, resetless flop, or unprovable correspondence ⇒ `false` (never a
/// guess). Pure / non-mutating.
pub(crate) fn modules_sequentially_equivalent(a: &Module, b: &Module) -> bool {
    if !sequential_leaf_eligible(a) || !sequential_leaf_eligible(b) {
        return false;
    }
    if a.flops.len() + b.flops.len() > N_BISIM_MODULE_FLOPS {
        return false;
    }
    if module_port_key(a) != module_port_key(b) || a.clock != b.clock || a.reset != b.reset {
        return false;
    }
    if a.clock
        .is_some_and(|port| a.clock_uses_falling_edge(port) != b.clock_uses_falling_edge(port))
        || a.reset
            .is_some_and(|port| a.reset_is_active_high(port) != b.reset_is_active_high(port))
    {
        return false;
    }

    // 2-3. Combined module + coarsest stable bisimulation on the union state.
    let combined = build_combined_module(a, b);
    let classes = match bisimulation_partition(&combined) {
        Some(classes) => classes,
        None => return false,
    };
    let mut rep_map: HashMap<FlopId, FlopId> = HashMap::new();
    for class in &classes {
        let rep = *class.iter().min().expect("partition class is non-empty");
        for &flop in class {
            rep_map.insert(flop, rep);
        }
    }

    // 4. Per-output-port drive-cone equality under the final quotient.
    let node_offset = a.nodes.len() as NodeId;
    let a_drives: BTreeMap<PortId, NodeId> = a.drives.iter().copied().collect();
    let b_drives: BTreeMap<PortId, NodeId> = b.drives.iter().copied().collect();

    let mut structural_memo: HashMap<NodeId, StructuralSigId> = HashMap::new();
    let mut structural_ctx = StructuralSignatureCtx::default();
    let mut endpoint_memo: HashMap<NodeId, BTreeSet<LeafEndpoint>> = HashMap::new();
    let mut semantic_memo: HashMap<NodeId, Option<SemanticConeProof>> = HashMap::new();

    for port in &a.outputs {
        let (Some(&a_node), Some(&b_node)) = (a_drives.get(&port.id), b_drives.get(&port.id))
        else {
            return false;
        };
        let proof_a = cone_proof(
            &combined,
            a_node,
            &mut structural_memo,
            &mut structural_ctx,
            &mut endpoint_memo,
            &mut semantic_memo,
            Some(&rep_map),
        );
        let proof_b = cone_proof(
            &combined,
            b_node + node_offset,
            &mut structural_memo,
            &mut structural_ctx,
            &mut endpoint_memo,
            &mut semantic_memo,
            Some(&rep_map),
        );
        if proof_a != proof_b {
            return false;
        }
    }

    true
}

/// Merge duplicate generated FSM blocks after their selector cones are known.
///
/// This is a deterministic-block extension of the same state-identity
/// discipline as [`merge_equivalent_flops`]. A generated FSM has a
/// reset-defined initial state, an explicit transition table, and an
/// explicit Moore-output table. Under `identity_mode = node-id`, two
/// FSMs with the same table/encoding/output signature and the same
/// selector proof represent the same state machine, so consumers of the
/// duplicate `FsmOut` can be redirected to the canonical block.
///
/// Memories deliberately do not use this pass: their contents are not
/// reset-defined in ANVIL's current inferrable-memory template.
pub fn merge_equivalent_fsms(m: &mut Module) -> u32 {
    use crate::config::{FactorizationLevel, IdentityMode};

    if m.fsms.len() < 2 {
        return 0;
    }
    if m.identity_mode != IdentityMode::NodeId
        || m.effective_factorization_level() < FactorizationLevel::Cse
    {
        return 0;
    }

    let mut canonical_by_sig: HashMap<FsmSignature, FsmId> = HashMap::new();
    let mut structural_memo: HashMap<NodeId, StructuralSigId> = HashMap::new();
    let mut structural_ctx = StructuralSignatureCtx::default();
    let mut endpoint_memo: HashMap<NodeId, BTreeSet<LeafEndpoint>> = HashMap::new();
    let mut semantic_memo: HashMap<NodeId, Option<SemanticConeProof>> = HashMap::new();
    let mut old_to_canonical_old: Vec<FsmId> = (0..m.fsms.len() as FsmId).collect();
    let mut removed = 0u32;

    for fsm in &m.fsms {
        // CAPABILITY-BREADTH-EXPANSION.2b (decision 0024): a Mealy FSM's
        // output depends on `sel`, so its identity would also have to key on
        // the full `mealy_outputs` table. Until that keying lands, Mealy FSMs
        // are conservatively excluded from the merge (each stays its own
        // canonical block) — sound, nothing retired (the memories-stay-
        // state-by-instance precedent). Moore FSMs are unaffected.
        if fsm.is_mealy() {
            continue;
        }
        let sig = FsmSignature {
            num_states: fsm.num_states,
            encoding: fsm.encoding,
            sel: cone_proof(
                m,
                fsm.sel,
                &mut structural_memo,
                &mut structural_ctx,
                &mut endpoint_memo,
                &mut semantic_memo,
                None,
            ),
            sel_width: fsm.sel_width,
            transitions: fsm.transitions.clone(),
            outputs: fsm.outputs.clone(),
            out_width: fsm.out_width,
        };
        if let Some(&canonical_old) = canonical_by_sig.get(&sig) {
            old_to_canonical_old[fsm.id as usize] = canonical_old;
            removed += 1;
        } else {
            canonical_by_sig.insert(sig, fsm.id);
        }
    }

    if removed == 0 {
        return 0;
    }

    let removed = removed
        - retain_mux_branch_states(m, &mut old_to_canonical_old, |node| match node {
            Node::FsmOut { fsm, .. } => Some(*fsm),
            _ => None,
        });
    if removed == 0 {
        return 0;
    }
    let old_to_new = dense_state_ids(&old_to_canonical_old);

    let mut first_fsm_out_by_old_fsm: Vec<Option<NodeId>> = vec![None; m.fsms.len()];
    for (node_id, node) in m.nodes.iter().enumerate() {
        if let Node::FsmOut { fsm, .. } = node {
            let slot = *fsm as usize;
            if slot < first_fsm_out_by_old_fsm.len() && first_fsm_out_by_old_fsm[slot].is_none() {
                first_fsm_out_by_old_fsm[slot] = Some(node_id as NodeId);
            }
        }
    }

    let mut fsm_out_node_remap: HashMap<NodeId, NodeId> = HashMap::new();
    for (node_id, node) in m.nodes.iter().enumerate() {
        let Node::FsmOut { fsm, .. } = node else {
            continue;
        };
        let old = *fsm;
        let canonical_old = old_to_canonical_old[old as usize];
        // A surviving FSM can have several output NodeIds. Keep those IDs
        // distinct at the default rate even when other FSMs are merged.
        if m.mux_arm_duplication_rate <= 0.0 && old == canonical_old {
            continue;
        }
        let Some(canonical_node) = first_fsm_out_by_old_fsm
            .get(canonical_old as usize)
            .and_then(|node| *node)
        else {
            continue;
        };
        let node_id = node_id as NodeId;
        if canonical_node != node_id {
            fsm_out_node_remap.insert(node_id, canonical_node);
        }
    }

    let old_fsms = std::mem::take(&mut m.fsms);
    let mut new_fsms = Vec::with_capacity(old_fsms.len() - removed as usize);
    for mut fsm in old_fsms {
        let old = fsm.id as usize;
        if old_to_canonical_old[old] != fsm.id {
            continue;
        }
        fsm.id = old_to_new[old];
        rewrite_node_id_if_mapped(&mut fsm.sel, &fsm_out_node_remap);
        new_fsms.push(fsm);
    }
    m.fsms = new_fsms;

    for node in &mut m.nodes {
        match node {
            Node::FsmOut { fsm, .. } => {
                *fsm = old_to_new[*fsm as usize];
            }
            Node::Gate { operands, deps, .. } => {
                for operand in operands.iter_mut() {
                    rewrite_node_id_if_mapped(operand, &fsm_out_node_remap);
                }
                deps.remap_fsm_virtuals(&old_to_new);
            }
            Node::PrimaryInput { .. }
            | Node::Constant { .. }
            | Node::InstanceOutput { .. }
            | Node::FlopQ { .. }
            | Node::MemRead { .. } => {}
        }
    }

    for (_, root) in &mut m.drives {
        rewrite_node_id_if_mapped(root, &fsm_out_node_remap);
    }
    rewrite_instance_inputs_from_partial_map(m, &fsm_out_node_remap);
    for flop in &mut m.flops {
        rewrite_flop_from_partial_map(flop, &fsm_out_node_remap);
    }
    for mem in &mut m.memories {
        for source in mem.sources_mut() {
            rewrite_node_id_if_mapped(source, &fsm_out_node_remap);
        }
    }

    rebuild_instance_tables(m);
    removed
}

/// Revisit built gates using the final graph and fold any gate whose
/// current value is provably exact.
///
/// Some exact proofs only become visible once later sharing/remap steps
/// settle the subgraph a gate sees. This pass intentionally runs after
/// construction for downstream-tool cleanliness: exact constants and
/// constant-selector muxes are not useful stress by themselves, and
/// leaving them behind turns clean-tool output into a warning problem.
///
/// Returns the number of gates simplified in place or rewired away.
pub fn fold_proven_gates(m: &mut Module) -> u32 {
    let mut node_remap: HashMap<NodeId, NodeId> = HashMap::new();
    let strict_arithmetic = m.operand_duplication_rate < 1.0;
    let strict_mux = m.mux_arm_duplication_rate <= 0.0;
    let mut endpoint_memo: HashMap<NodeId, BTreeSet<LeafEndpoint>> = HashMap::new();
    let mut exact_memo: HashMap<NodeId, Option<u128>> = HashMap::new();
    let mut simplified = 0u32;

    for node_id in 0..m.nodes.len() as NodeId {
        let snapshot = match &mut m.nodes[node_id as usize] {
            Node::Gate {
                op,
                operands,
                width,
                ..
            } => {
                rewrite_gate_operands_during_cleanup(
                    *op,
                    operands,
                    &node_remap,
                    strict_arithmetic,
                    strict_mux,
                );
                Some((*op, operands.len(), *width))
            }
            _ => None,
        };
        let Some((op, operand_count, width)) = snapshot else {
            continue;
        };

        let exact_value = cleanup_exact_value(m, node_id, &mut endpoint_memo, &mut exact_memo);

        if let Some(value) = exact_value {
            let value = value & bitmask(width);
            if !matches!(
                &m.nodes[node_id as usize],
                Node::Constant {
                    width: existing_width,
                    value: existing_value
                } if *existing_width == width && *existing_value == value
            ) {
                m.nodes[node_id as usize] = Node::Constant { width, value };
                simplified += 1;
            }
            continue;
        }

        if op == GateOp::Mux && operand_count == 3 {
            let (sel, on_true, on_false) = match &m.nodes[node_id as usize] {
                Node::Gate { operands, .. } => (operands[0], operands[1], operands[2]),
                _ => continue,
            };
            if let Some(sel_value) =
                cleanup_exact_value(m, sel, &mut endpoint_memo, &mut exact_memo)
            {
                let chosen = match sel_value {
                    0 => on_false,
                    1 => on_true,
                    _ => continue,
                };
                node_remap.insert(node_id, chosen);
                simplified += 1;
            }
        }
    }

    if !node_remap.is_empty() {
        simplified -= prune_duplicate_operand_remaps(m, &mut node_remap);
        for node in &mut m.nodes {
            if let Node::Gate { operands, .. } = node {
                for operand in operands.iter_mut() {
                    rewrite_node_id_if_mapped(operand, &node_remap);
                }
            }
        }
        for (_, root) in &mut m.drives {
            rewrite_node_id_if_mapped(root, &node_remap);
        }
        rewrite_instance_inputs_from_partial_map(m, &node_remap);
        for flop in &mut m.flops {
            rewrite_flop_from_partial_map(flop, &node_remap);
        }
    }

    if simplified > 0 || !node_remap.is_empty() {
        rebuild_instance_tables(m);
    }
    simplified
}

/// Fold generated unsigned right shifts whose amount always exceeds the operand
/// after reset. The caller supplies inductive facts from the completed register
/// logic. Free-state cleanup continues to use its own unconstrained proof.
pub(crate) fn fold_post_reset_overshifts(
    m: &mut Module,
    facts: &super::known_bits::FlopFacts,
) -> u32 {
    let mut bounds: HashMap<_, _> = m
        .flops
        .iter()
        .filter_map(|flop| {
            let bits = facts.get(&flop.id)?;
            (bits.zero | bits.one != 0)
                .then_some((flop.q, (bits.one, bitmask(flop.width) & !bits.zero)))
        })
        .collect();
    if bounds.is_empty() {
        return 0;
    }

    let mut folded = 0;
    for id in 0..m.nodes.len() {
        let Node::Gate {
            op: GateOp::Shr,
            operands,
            width,
            ..
        } = &m.nodes[id]
        else {
            continue;
        };
        let [_, amount] = operands.as_slice() else {
            continue;
        };
        if m.nodes[*amount as usize].width() <= u128::BITS
            && crate::gen::cone::shift_amount_lower_bound(m, *amount, &mut bounds)
                >= u128::from(*width)
        {
            m.nodes[id] = Node::Constant {
                width: *width,
                value: 0,
            };
            folded += 1;
        }
    }
    if folded > 0 {
        rebuild_instance_tables(m);
    }
    folded
}

/// Fold a settled mux with equal known literal branches at the default rate.
/// An unknown selector also produces the common value bit for bit.
pub(crate) fn fold_equal_literal_muxes(m: &mut Module) -> u32 {
    let distinct_mux_branches = m.mux_arm_duplication_rate <= 0.0;
    if !distinct_mux_branches {
        return 0;
    }

    let mut folded = 0;
    for node in 0..m.nodes.len() {
        let Node::Gate {
            op: GateOp::Mux,
            operands,
            width,
            ..
        } = &m.nodes[node]
        else {
            continue;
        };
        let [_, on_true, on_false] = operands.as_slice() else {
            continue;
        };
        let width = *width;
        let mask = bitmask(width);
        let literal = |id: NodeId| match m.nodes[id as usize] {
            Node::Constant {
                width: branch_width,
                value,
            } if branch_width == width => Some(value & mask),
            _ => None,
        };
        let Some(value) = literal(*on_true) else {
            continue;
        };
        if literal(*on_false) == Some(value) {
            m.nodes[node] = Node::Constant { width, value };
            folded += 1;
        }
    }

    if folded > 0 {
        rebuild_instance_tables(m);
    }
    folded
}

/// Late mixed-constant aggregation for settled associative gates.
///
/// Intern-time constant folding already combines mixed constants when a
/// gate is first created, but later remap passes can expose new
/// opportunities (`1 + x + inner`, where `inner` later collapses to
/// `1`). This pass revisits the settled graph and aggregates the
/// constant side again without relying on reconstruction.
pub fn fold_mixed_associative_constants(m: &mut Module) -> u32 {
    if m.effective_factorization_level() < FactorizationLevel::ConstantFold {
        return 0;
    }

    let mut node_remap: HashMap<NodeId, NodeId> = HashMap::new();
    let strict_arithmetic = m.operand_duplication_rate < 1.0;
    let mut simplified = 0u32;

    'gates: for node_id in 0..m.nodes.len() as NodeId {
        let snapshot = match &mut m.nodes[node_id as usize] {
            Node::Gate {
                op,
                operands,
                width,
                ..
            } if matches!(
                op,
                GateOp::And | GateOp::Or | GateOp::Xor | GateOp::Add | GateOp::Mul
            ) =>
            {
                rewrite_gate_operands_during_cleanup(
                    *op,
                    operands,
                    &node_remap,
                    strict_arithmetic,
                    false,
                );
                Some((*op, operands.clone(), *width))
            }
            _ => None,
        };
        let Some((op, operands, width)) = snapshot else {
            continue;
        };

        let identity = match op {
            GateOp::Add | GateOp::Xor | GateOp::Or => 0,
            GateOp::Mul => 1,
            GateOp::And => bitmask(width),
            _ => unreachable!(),
        };

        let mut const_count = 0usize;
        let mut const_acc = identity;
        let mut dynamic: Vec<NodeId> = Vec::with_capacity(operands.len());
        for operand in operands {
            match &m.nodes[operand as usize] {
                Node::Constant {
                    width: const_width,
                    value,
                } if *const_width == width => {
                    const_count += 1;
                    let Some(combined) = fold_associative_literal(op, width, const_acc, *value)
                    else {
                        continue 'gates;
                    };
                    const_acc = combined;
                }
                _ => dynamic.push(operand),
            }
        }

        if const_count < 2 {
            continue;
        }

        let has_literal_identity = op != GateOp::And || width <= u128::BITS;
        let keep_aggregate = !has_literal_identity || const_acc != identity || dynamic.is_empty();
        if keep_aggregate {
            let (cid, _is_new) = m.intern_constant(width, const_acc);
            dynamic.push(cid);
        }
        if m.effective_factorization_level() >= FactorizationLevel::Commutative {
            dynamic.sort_unstable();
        }

        match dynamic.len() {
            0 => unreachable!("all-constant associative gate should have kept an aggregate"),
            1 => {
                node_remap.insert(node_id, dynamic[0]);
                simplified += 1;
            }
            _ => {
                if let Node::Gate {
                    operands: current_operands,
                    ..
                } = &mut m.nodes[node_id as usize]
                {
                    if *current_operands != dynamic {
                        *current_operands = dynamic;
                        simplified += 1;
                    }
                }
            }
        }
    }

    if !node_remap.is_empty() {
        simplified -= prune_duplicate_operand_remaps(m, &mut node_remap);
        for node in &mut m.nodes {
            if let Node::Gate { operands, .. } = node {
                for operand in operands.iter_mut() {
                    rewrite_node_id_if_mapped(operand, &node_remap);
                }
            }
        }
        for (_, root) in &mut m.drives {
            rewrite_node_id_if_mapped(root, &node_remap);
        }
        rewrite_instance_inputs_from_partial_map(m, &node_remap);
        for flop in &mut m.flops {
            rewrite_flop_from_partial_map(flop, &node_remap);
        }
    }

    if simplified > 0 || !node_remap.is_empty() {
        rebuild_instance_tables(m);
    }
    simplified
}

/// Re-run the associative layer after post-construction remap passes.
///
/// Intern-time flattening keeps the live IR free of legal nested
/// associative shapes, but later remap passes (for example semantic
/// gate merging or constant-selector mux rewrites) can reintroduce
/// `Add(x, Add(y, z))`-style forms by changing which already-built
/// node an operand points at. This pass restores the same
/// same-op/same-width normal form in-place on the settled graph,
/// respecting the current duplicate policy for `Add` / `Mul`.
pub fn flatten_posthoc_associative_gates(m: &mut Module) -> u32 {
    if m.effective_factorization_level() < FactorizationLevel::Associative {
        return 0;
    }

    let mut node_remap: HashMap<NodeId, NodeId> = HashMap::new();
    let strict_arithmetic = m.operand_duplication_rate < 1.0;
    let mut flattened = 0u32;

    for node_id in 0..m.nodes.len() as NodeId {
        let snapshot = match &mut m.nodes[node_id as usize] {
            Node::Gate {
                op,
                operands,
                width,
                ..
            } if matches!(
                op,
                GateOp::And | GateOp::Or | GateOp::Xor | GateOp::Add | GateOp::Mul
            ) =>
            {
                rewrite_gate_operands_during_cleanup(
                    *op,
                    operands,
                    &node_remap,
                    strict_arithmetic,
                    false,
                );
                Some((*op, operands.clone(), *width))
            }
            _ => None,
        };
        let Some((op, operands, width)) = snapshot else {
            continue;
        };

        let mut flat = Vec::with_capacity(operands.len());
        let mut any_spliced = false;
        for operand_id in operands {
            match &m.nodes[operand_id as usize] {
                Node::Gate {
                    op: inner_op,
                    operands: inner_ops,
                    width: inner_w,
                    ..
                } if *inner_op == op && *inner_w == width => {
                    flat.extend(inner_ops.iter().copied());
                    any_spliced = true;
                }
                _ => flat.push(operand_id),
            }
        }

        let pre_normalize = flat.clone();
        match op {
            GateOp::And | GateOp::Or => {
                use std::collections::HashSet;
                let mut seen = HashSet::new();
                flat.retain(|id| seen.insert(*id));
            }
            GateOp::Xor => {
                use std::collections::{HashMap, HashSet};
                let mut counts: HashMap<NodeId, u32> = HashMap::new();
                for id in &flat {
                    *counts.entry(*id).or_insert(0) += 1;
                }
                flat.retain(|id| counts[id] % 2 == 1);
                let mut seen = HashSet::new();
                flat.retain(|id| seen.insert(*id));
            }
            GateOp::Add | GateOp::Mul => {
                if strict_arithmetic {
                    use std::collections::HashMap;
                    let mut counts: HashMap<NodeId, u32> = HashMap::new();
                    for id in &flat {
                        *counts.entry(*id).or_insert(0) += 1;
                    }
                    if counts.values().any(|count| *count > 1) {
                        continue;
                    }
                }
            }
            _ => unreachable!(),
        }

        if !any_spliced && flat == pre_normalize {
            continue;
        }

        match flat.len() {
            0 => {
                debug_assert!(matches!(op, GateOp::Xor));
                m.nodes[node_id as usize] = Node::Constant { width, value: 0 };
                flattened += 1;
            }
            1 => {
                node_remap.insert(node_id, flat[0]);
                flattened += 1;
            }
            _ => {
                if let Node::Gate {
                    operands: current_operands,
                    ..
                } = &mut m.nodes[node_id as usize]
                {
                    *current_operands = flat;
                    flattened += 1;
                }
            }
        }
    }

    if !node_remap.is_empty() {
        flattened -= prune_duplicate_operand_remaps(m, &mut node_remap);
        for node in &mut m.nodes {
            if let Node::Gate { operands, .. } = node {
                for operand in operands.iter_mut() {
                    rewrite_node_id_if_mapped(operand, &node_remap);
                }
            }
        }
        for (_, root) in &mut m.drives {
            rewrite_node_id_if_mapped(root, &node_remap);
        }
        rewrite_instance_inputs_from_partial_map(m, &node_remap);
        for flop in &mut m.flops {
            rewrite_flop_from_partial_map(flop, &node_remap);
        }
    }

    if flattened > 0 || !node_remap.is_empty() {
        rebuild_instance_tables(m);
    }
    flattened
}

/// Compact `m.nodes` to only the nodes reachable from some root.
/// Returns the number of nodes removed (useful for the
/// `Metrics::nodes_compacted` counter).
///
/// See module docs for guarantees and non-goals.
pub fn compact_node_ids(m: &mut Module) -> u32 {
    let n = m.nodes.len();
    if n == 0 {
        return 0;
    }

    // 1. Mark reachable nodes from every surviving holder.
    //    Today that means:
    //    - every output drive-root
    //    - every instance input binding
    //    - every retained memory input and FSM selector
    //
    //    Gates recurse through operands. A `FlopQ` leaf is the bridge
    //    into sequential state: once some live consumer reaches Q, the
    //    owning flop becomes live and its D / mux metadata join the walk.
    let mut reachable = vec![false; n];
    let mut reachable_flops = vec![false; m.flops.len()];
    let mut stack: Vec<NodeId> = Vec::new();
    let mark_node = |id: NodeId, reachable: &mut [bool], stack: &mut Vec<NodeId>| {
        if !reachable[id as usize] {
            reachable[id as usize] = true;
            stack.push(id);
        }
    };

    for (_, root) in &m.drives {
        mark_node(*root, &mut reachable, &mut stack);
    }
    for instance in &m.instances {
        for (_, node_id) in &instance.inputs {
            mark_node(*node_id, &mut reachable, &mut stack);
        }
    }
    // Memories and FSMs are retained even without a live read or output.
    for source in m.memory_and_fsm_inputs() {
        mark_node(source, &mut reachable, &mut stack);
    }

    while let Some(nid) = stack.pop() {
        match &m.nodes[nid as usize] {
            Node::Gate { operands, .. } => {
                // Operands are u32 — copy to avoid borrow issues.
                let ops: Vec<NodeId> = operands.clone();
                for op in ops {
                    mark_node(op, &mut reachable, &mut stack);
                }
            }
            Node::FlopQ { flop, .. } => {
                let flop_idx = *flop as usize;
                if reachable_flops[flop_idx] {
                    continue;
                }
                reachable_flops[flop_idx] = true;
                let flop = &m.flops[flop_idx];
                for input in flop.update_inputs() {
                    mark_node(input, &mut reachable, &mut stack);
                }
                match &flop.mux {
                    FlopMux::None => {}
                    FlopMux::OneHot(arms) => {
                        for arm in arms {
                            mark_node(arm.data, &mut reachable, &mut stack);
                            mark_node(arm.sel, &mut reachable, &mut stack);
                        }
                    }
                    FlopMux::Encoded { sel, data } => {
                        mark_node(*sel, &mut reachable, &mut stack);
                        for d in data {
                            mark_node(*d, &mut reachable, &mut stack);
                        }
                    }
                }
            }
            Node::MemRead { .. }
            | Node::FsmOut { .. }
            | Node::PrimaryInput { .. }
            | Node::Constant { .. }
            | Node::InstanceOutput { .. } => {}
        }
    }

    // 2. Early exit if nothing to remove.
    let removed = reachable.iter().filter(|b| !**b).count() as u32;
    if removed == 0 {
        return 0;
    }

    // 3. Build old-id → new-id mapping. The mapping is **monotone**:
    //    surviving nodes are visited in ascending old index and take
    //    the next available new index, so `old_i < old_j` implies
    //    `new_i < new_j` for any two survivors. That is the whole
    //    guarantee, and it is enough — this pass PRESERVES whatever
    //    relative order it is given and never needs to know what that
    //    order is.
    //
    //    It used to say operands keep `new_id < parent_new_id`
    //    "because they had `old_id < parent_old_id` (IR invariant)".
    //    THAT PREMISE IS FALSE and was measured so
    //    (`IR-NODE-ORDER-CLAIM`, decision `0127`): 0.41–0.52 % of gates
    //    read an operand whose id is at or above their own, in 32–36 of
    //    40 default-knob modules. Monotonicity does not depend on it —
    //    it maps a violation forward unchanged, exactly as it maps a
    //    well-ordered pair forward unchanged.
    //
    //    The invariant that IS true, and that
    //    `ir_node_order_outranking_operands_are_constants` gates:
    //    **a gate's operands precede it, unless the operand is a
    //    `Node::Constant`.** That is what `emit`'s projections and
    //    `metrics`' depth pass actually rely on, because a constant
    //    renders as an inline literal and never needs a statement, a
    //    wire, or a depth entry.
    let mut old_to_new: HashMap<NodeId, NodeId> = HashMap::with_capacity(n);
    let mut next_new_id: NodeId = 0;
    for old_id in 0..n as NodeId {
        if reachable[old_id as usize] {
            old_to_new.insert(old_id, next_new_id);
            next_new_id += 1;
        }
    }
    let mut old_flop_to_new: Vec<FlopId> = (0..m.flops.len() as FlopId).collect();
    let mut next_new_flop: FlopId = 0;
    for old_flop in 0..m.flops.len() {
        if reachable_flops[old_flop] {
            old_flop_to_new[old_flop] = next_new_flop;
            next_new_flop += 1;
        }
    }

    // Helper to remap a NodeId. Panics if the id isn't in the map —
    // that would be a bookkeeping bug (caller held a reference to an
    // unreachable node, which means we failed to mark it reachable).
    let remap = |id: NodeId, map: &HashMap<NodeId, NodeId>| -> NodeId {
        *map.get(&id).unwrap_or_else(|| {
            panic!(
                "compact_node_ids: NodeId {} is referenced by a surviving holder \
                 but wasn't marked reachable — reachability or holder enumeration bug",
                id
            )
        })
    };

    // 4. Rewrite `m.nodes` in place: keep only reachable nodes, in
    //    order, remapping their inner NodeId references.
    let mut new_nodes: Vec<Node> = Vec::with_capacity(next_new_id as usize);
    for (old_id, node) in m.nodes.drain(..).enumerate() {
        if !reachable[old_id] {
            continue;
        }
        let remapped = match node {
            Node::PrimaryInput { port, width } => Node::PrimaryInput { port, width },
            Node::Constant { width, value } => Node::Constant { width, value },
            Node::FlopQ { flop, width } => Node::FlopQ {
                flop: old_flop_to_new[flop as usize],
                width,
            },
            node @ Node::MemRead { .. } => node,
            Node::FsmOut { fsm, width } => Node::FsmOut { fsm, width },
            Node::InstanceOutput {
                instance,
                port,
                width,
            } => Node::InstanceOutput {
                instance,
                port,
                width,
            },
            Node::Gate {
                op,
                operands,
                width,
                mut deps,
            } => {
                let new_operands: Vec<NodeId> = operands
                    .into_iter()
                    .map(|o| remap(o, &old_to_new))
                    .collect();
                deps.remap_flop_virtuals(&old_flop_to_new);
                Node::Gate {
                    op,
                    operands: new_operands,
                    width,
                    deps,
                }
            }
        };
        new_nodes.push(remapped);
    }
    m.nodes = new_nodes;

    // 5. Rewrite output drives, instance bindings and retained motif inputs.
    for (_, root) in m.drives.iter_mut() {
        *root = remap(*root, &old_to_new);
    }
    for instance in &mut m.instances {
        for (_, node_id) in &mut instance.inputs {
            *node_id = remap(*node_id, &old_to_new);
        }
    }
    for mem in &mut m.memories {
        for source in mem.sources_mut() {
            *source = remap(*source, &old_to_new);
        }
    }
    for fsm in &mut m.fsms {
        fsm.sel = remap(fsm.sel, &old_to_new);
    }

    // 6. Rewrite flops, dropping any state element whose `Q` is not
    //    reachable from a surviving output cone.
    let old_flops = std::mem::take(&mut m.flops);
    let mut new_flops: Vec<Flop> = Vec::with_capacity(next_new_flop as usize);
    for (old_flop, mut flop) in old_flops.into_iter().enumerate() {
        if !reachable_flops[old_flop] {
            continue;
        }
        flop.id = old_flop_to_new[old_flop];
        rewrite_flop(&mut flop, &old_to_new, &remap);
        new_flops.push(flop);
    }
    m.flops = new_flops;
    remap_explicit_flop_domains_after_compaction(m, &reachable_flops, &old_flop_to_new);

    // 7. Rebuild dedup tables against the new NodeId space. Drop
    //    entries whose target was unreachable; remap surviving ones.
    let old_gate_instances = std::mem::take(&mut m.gate_instances);
    let mut new_gate_instances: HashMap<(GateOp, Vec<NodeId>, u32), Vec<NodeId>> =
        HashMap::with_capacity(old_gate_instances.len());
    for ((op, key_operands, width), ids) in old_gate_instances {
        // A key-operand being unreachable means this cache entry
        // points at a dead AST; skip the whole entry.
        if key_operands.iter().any(|id| !old_to_new.contains_key(id)) {
            continue;
        }
        let remapped_key_operands: Vec<NodeId> = key_operands
            .into_iter()
            .map(|id| remap(id, &old_to_new))
            .collect();
        let remapped_ids: Vec<NodeId> = ids
            .into_iter()
            .filter_map(|id| old_to_new.get(&id).copied())
            .collect();
        if remapped_ids.is_empty() {
            continue;
        }
        new_gate_instances.insert((op, remapped_key_operands, width), remapped_ids);
    }
    m.gate_instances = new_gate_instances;

    let old_const_instances = std::mem::take(&mut m.const_instances);
    let mut new_const_instances: HashMap<(u32, u128), Vec<NodeId>> =
        HashMap::with_capacity(old_const_instances.len());
    for (key, ids) in old_const_instances {
        let remapped_ids: Vec<NodeId> = ids
            .into_iter()
            .filter_map(|id| old_to_new.get(&id).copied())
            .collect();
        if remapped_ids.is_empty() {
            continue;
        }
        new_const_instances.insert(key, remapped_ids);
    }
    m.const_instances = new_const_instances;

    removed
}

fn remap_explicit_flop_domains_after_compaction(
    m: &mut Module,
    reachable_flops: &[bool],
    old_flop_to_new: &[FlopId],
) {
    if m.flop_domains.is_empty() {
        return;
    }

    let old_domains = std::mem::take(&mut m.flop_domains);
    let mut new_domains = BTreeMap::new();
    for (old, reachable) in reachable_flops.iter().copied().enumerate() {
        if !reachable {
            continue;
        }
        let old_id = old as FlopId;
        if let Some(domain) = old_domains.get(&old_id).copied() {
            new_domains.insert(old_flop_to_new[old], domain);
        }
    }
    m.flop_domains = new_domains;
}

fn rewrite_flop(
    flop: &mut Flop,
    map: &HashMap<NodeId, NodeId>,
    remap: &impl Fn(NodeId, &HashMap<NodeId, NodeId>) -> NodeId,
) {
    flop.d = flop.d.map(|d| remap(d, map));
    flop.enable = flop.enable.map(|enable| remap(enable, map));
    flop.q = remap(flop.q, map);
    match &mut flop.mux {
        FlopMux::None => {}
        FlopMux::OneHot(arms) => {
            for arm in arms {
                arm.data = remap(arm.data, map);
                arm.sel = remap(arm.sel, map);
            }
        }
        FlopMux::Encoded { sel, data } => {
            *sel = remap(*sel, map);
            for d in data.iter_mut() {
                *d = remap(*d, map);
            }
        }
    }
}

fn rewrite_flop_from_partial_map(flop: &mut Flop, map: &HashMap<NodeId, NodeId>) {
    if let Some(d) = flop.d.as_mut() {
        rewrite_node_id_if_mapped(d, map);
    }
    if let Some(enable) = flop.enable.as_mut() {
        rewrite_node_id_if_mapped(enable, map);
    }
    rewrite_node_id_if_mapped(&mut flop.q, map);
    match &mut flop.mux {
        FlopMux::None => {}
        FlopMux::OneHot(arms) => {
            for arm in arms {
                rewrite_node_id_if_mapped(&mut arm.data, map);
                rewrite_node_id_if_mapped(&mut arm.sel, map);
            }
        }
        FlopMux::Encoded { sel, data } => {
            rewrite_node_id_if_mapped(sel, map);
            for d in data.iter_mut() {
                rewrite_node_id_if_mapped(d, map);
            }
        }
    }
}

fn rewrite_node_id_if_mapped(id: &mut NodeId, map: &HashMap<NodeId, NodeId>) {
    if let Some(&new_id) = map.get(id) {
        *id = new_id;
    }
}

fn distinct_operands(
    op: GateOp,
    operands: &[NodeId],
    strict_arithmetic: bool,
    strict_mux: bool,
) -> &[NodeId] {
    match op {
        GateOp::Add | GateOp::Mul | GateOp::Signed(SignedOp::Add | SignedOp::Multiply)
            if strict_arithmetic =>
        {
            operands
        }
        GateOp::Mux if strict_mux && operands.len() == 3 => &operands[1..],
        _ => &[],
    }
}

// Some cleanup proofs read the graph as it is rewritten. Keep distinct
// operands through this step so pruning can still see their original IDs.
fn rewrite_gate_operands_during_cleanup(
    op: GateOp,
    operands: &mut [NodeId],
    map: &HashMap<NodeId, NodeId>,
    strict_arithmetic: bool,
    strict_mux: bool,
) {
    if map.is_empty() {
        return;
    }
    let protected = distinct_operands(op, operands, strict_arithmetic, strict_mux);
    if protected.iter().any(|operand| map.contains_key(operand)) {
        let mut original_by_target = HashMap::new();
        for &original in protected {
            let target = map.get(&original).copied().unwrap_or(original);
            if original_by_target
                .insert(target, original)
                .is_some_and(|earlier| earlier != original)
            {
                return;
            }
        }
    }
    for operand in operands {
        rewrite_node_id_if_mapped(operand, map);
    }
}

fn rewrite_instance_inputs_from_partial_map(m: &mut Module, map: &HashMap<NodeId, NodeId>) {
    for instance in &mut m.instances {
        for (_, node_id) in &mut instance.inputs {
            rewrite_node_id_if_mapped(node_id, map);
        }
    }
}

fn retain_mux_branch_states(
    m: &Module,
    old_to_canonical_old: &mut [u32],
    state_slot: impl Fn(&Node) -> Option<u32>,
) -> u32 {
    let distinct_mux_branches = m.mux_arm_duplication_rate <= 0.0;
    if !distinct_mux_branches {
        return 0;
    }

    let mut retained = 0;
    for node in &m.nodes {
        let Node::Gate {
            op: GateOp::Mux,
            operands,
            ..
        } = node
        else {
            continue;
        };
        let [_, first, second] = operands.as_slice() else {
            continue;
        };
        if first == second {
            continue;
        }
        let (Some(first), Some(second)) = (
            state_slot(&m.nodes[*first as usize]),
            state_slot(&m.nodes[*second as usize]),
        ) else {
            continue;
        };
        let canonical = old_to_canonical_old[first as usize];
        if canonical != old_to_canonical_old[second as usize] {
            continue;
        }

        // Keep one of the proposed duplicate states. When both branch IDs
        // belong to that same FSM, retaining it also preserves both IDs.
        let keep = if second == canonical { first } else { second };
        if keep != canonical {
            old_to_canonical_old[keep as usize] = keep;
            retained += 1;
        }
    }
    retained
}

fn dense_state_ids(old_to_canonical_old: &[u32]) -> Vec<u32> {
    let mut old_to_new = vec![0; old_to_canonical_old.len()];
    let mut next_new = 0;
    for (old, &canonical) in old_to_canonical_old.iter().enumerate() {
        if old == canonical as usize {
            old_to_new[old] = next_new;
            next_new += 1;
        }
    }
    for (old, &canonical) in old_to_canonical_old.iter().enumerate() {
        old_to_new[old] = old_to_new[canonical as usize];
    }
    old_to_new
}

fn prune_duplicate_operand_remaps(m: &Module, node_remap: &mut HashMap<NodeId, NodeId>) -> u32 {
    let distinct_arithmetic_operands = m.operand_duplication_rate < 1.0;
    let distinct_mux_branches = m.mux_arm_duplication_rate <= 0.0;
    if node_remap.is_empty() || !(distinct_arithmetic_operands || distinct_mux_branches) {
        return 0;
    }

    let mut pruned = 0u32;
    loop {
        let mut offenders = BTreeSet::new();

        for node in &m.nodes {
            let Node::Gate { op, operands, .. } = node else {
                continue;
            };
            let protected_operands = distinct_operands(
                *op,
                operands,
                distinct_arithmetic_operands,
                distinct_mux_branches,
            );
            if protected_operands.is_empty() {
                continue;
            }

            let mut originals_by_target: HashMap<NodeId, Vec<NodeId>> = HashMap::new();
            for &operand in protected_operands {
                let target = node_remap.get(&operand).copied().unwrap_or(operand);
                originals_by_target.entry(target).or_default().push(operand);
            }

            for (target, originals) in originals_by_target {
                if originals.len() < 2 {
                    continue;
                }
                let keep = if originals.contains(&target) {
                    target
                } else {
                    originals[0]
                };
                offenders.extend(originals.into_iter().filter(|&original| original != keep));
            }
        }

        if offenders.is_empty() {
            break;
        }

        for offender in offenders {
            if node_remap.remove(&offender).is_some() {
                pruned += 1;
            }
        }
    }

    pruned
}

fn rebuild_instance_tables(m: &mut Module) {
    m.gate_instances.clear();
    m.const_instances.clear();

    let nodes = &m.nodes;
    let gate_instances = &mut m.gate_instances;
    let const_instances = &mut m.const_instances;

    for (id, node) in nodes.iter().enumerate() {
        let node_id = id as NodeId;
        match node {
            Node::PrimaryInput { .. }
            | Node::FlopQ { .. }
            | Node::MemRead { .. }
            | Node::FsmOut { .. }
            | Node::InstanceOutput { .. } => {}
            Node::Constant { width, value } => {
                const_instances
                    .entry((*width, *value))
                    .or_default()
                    .push(node_id);
            }
            Node::Gate {
                op,
                operands,
                width,
                ..
            } => {
                gate_instances
                    .entry((*op, operands.clone(), *width))
                    .or_default()
                    .push(node_id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{FactorizationLevel, IdentityMode};
    use crate::ir::validate::validate;
    use crate::ir::{
        ClockDomain, DepSet, Direction, Flop, FlopKind, FlopMux, Instance, Port, ResetKind,
    };

    /// No-op on a clean IR: all nodes reachable, nothing compacted.
    /// Built at `FactorizationLevel::Cse` so fold rules don't
    /// collapse the constant operand out of the Add gate.
    #[test]
    fn compact_is_noop_when_all_reachable() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: crate::config::FactorizationLevel::Cse,
            ..Module::default()
        };
        m.inputs.push(Port {
            id: 0,
            name: "a".into(),
            width: 8,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 1,
            name: "y".into(),
            width: 8,
            dir: Direction::Out,
        });
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        let x: NodeId = 0;
        let (c7, _) = m.intern_constant(8, 7);
        let (add, _) = m.intern_gate(GateOp::Add, vec![x, c7], 8, DepSet::from_port(0));
        m.drives.push((1, add));

        let before = m.nodes.len();
        let removed = compact_node_ids(&mut m);
        assert_eq!(removed, 0, "clean IR should not compact anything");
        assert_eq!(m.nodes.len(), before);
    }

    /// Injecting an orphan gate (no drive, no consumer) and
    /// compacting should remove it and leave the reachable set
    /// intact.
    #[test]
    fn compact_removes_injected_orphan() {
        // Build at FactorizationLevel::None so intern creates real
        // Add nodes without dedup collapsing them.
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: crate::config::FactorizationLevel::None,
            ..Module::default()
        };
        m.inputs.push(Port {
            id: 0,
            name: "a".into(),
            width: 8,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 1,
            name: "y".into(),
            width: 8,
            dir: Direction::Out,
        });
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        let x: NodeId = 0;
        let (c7, _) = m.intern_constant(8, 7);
        // Reachable gate: driven to output.
        let (live_add, _) = m.intern_gate(GateOp::Add, vec![x, c7], 8, DepSet::from_port(0));
        m.drives.push((1, live_add));

        // Orphan gate: built, never referenced.
        let (c3, _) = m.intern_constant(8, 3);
        let (_orphan, _) = m.intern_gate(GateOp::Sub, vec![x, c3], 8, DepSet::from_port(0));

        let orphan_count_before = count_orphan_gates(&m);
        assert!(orphan_count_before > 0, "test should inject an orphan");

        let n_before = m.nodes.len();
        let removed = compact_node_ids(&mut m);
        assert!(
            removed >= 1,
            "expected at least the Sub orphan to be removed"
        );
        assert!(m.nodes.len() < n_before);

        // Drive root still valid and pointing at a live Add.
        let (_, drive_root) = m.drives[0];
        match &m.nodes[drive_root as usize] {
            Node::Gate {
                op: GateOp::Add, ..
            } => {}
            other => panic!("drive root should still be the Add gate, got {other:?}"),
        }

        // Post-compaction: zero orphan gates.
        assert_eq!(count_orphan_gates(&m), 0);
    }

    /// Compaction preserves relative order: on this well-ordered input,
    /// every gate's operands still have a smaller NodeId afterwards. The
    /// pass does not establish that order on an input that lacks it
    /// (decision `0127`).
    #[test]
    fn compact_preserves_topological_order() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: crate::config::FactorizationLevel::None,
            ..Module::default()
        };
        m.inputs.push(Port {
            id: 0,
            name: "a".into(),
            width: 8,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 1,
            name: "y".into(),
            width: 8,
            dir: Direction::Out,
        });
        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 });
        let x: NodeId = 0;
        let (c1, _) = m.intern_constant(8, 1);
        let (c2, _) = m.intern_constant(8, 2);
        // Live chain: x + 1, then that + 2.
        let (a1, _) = m.intern_gate(GateOp::Add, vec![x, c1], 8, DepSet::from_port(0));
        let (a2, _) = m.intern_gate(GateOp::Add, vec![a1, c2], 8, DepSet::from_port(0));
        m.drives.push((1, a2));
        // Orphan between them.
        let (c99, _) = m.intern_constant(8, 99);
        let (_orphan, _) = m.intern_gate(GateOp::Sub, vec![a1, c99], 8, DepSet::from_port(0));

        compact_node_ids(&mut m);

        for (idx, node) in m.nodes.iter().enumerate() {
            if let Node::Gate { operands, .. } = node {
                for &op in operands {
                    assert!(
                        (op as usize) < idx,
                        "topological order broken: gate at {idx} references operand {op}"
                    );
                }
            }
        }
    }

    #[test]
    fn compact_drops_flops_whose_q_is_never_observed() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: crate::config::FactorizationLevel::None,
            ..Module::default()
        };
        m.outputs.push(Port {
            id: 0,
            name: "y".into(),
            width: 1,
            dir: Direction::Out,
        });
        m.nodes.push(Node::FlopQ { flop: 0, width: 1 });
        m.nodes.push(Node::FlopQ { flop: 1, width: 1 });
        let zero = push_constant(&mut m, 1, 0);
        m.flops.push(Flop {
            id: 0,
            width: 1,
            d: Some(zero),
            q: 0,
            reset_val: 0,
            reset_kind: ResetKind::None,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.flops.push(Flop {
            id: 1,
            width: 1,
            d: Some(zero),
            q: 1,
            reset_val: 0,
            reset_kind: ResetKind::None,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.drives.push((0, 0));
        attach_implicit_clock_domain(&mut m);

        let compacted = compact_node_ids(&mut m);
        assert_eq!(compacted, 1, "only the dead flop Q node should be removed");
        assert_eq!(m.flops.len(), 1, "unused state element should be pruned");
        assert_eq!(m.flops[0].id, 0);
        assert_eq!(m.flops[0].q, 0);
        assert!(matches!(&m.nodes[0], Node::FlopQ { flop: 0, width: 1 }));
        validate(&m).expect("compacting away dead flops must preserve IR validity");
    }

    #[test]
    fn compact_remaps_explicit_flop_domains() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: crate::config::FactorizationLevel::None,
            ..Module::default()
        };
        m.outputs.push(Port {
            id: 0,
            name: "y".into(),
            width: 1,
            dir: Direction::Out,
        });
        m.nodes.push(Node::FlopQ { flop: 0, width: 1 });
        m.nodes.push(Node::FlopQ { flop: 1, width: 1 });
        let zero = push_constant(&mut m, 1, 0);
        m.flops.push(Flop {
            id: 0,
            width: 1,
            d: Some(zero),
            q: 0,
            reset_val: 0,
            reset_kind: ResetKind::None,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.flops.push(Flop {
            id: 1,
            width: 1,
            d: Some(zero),
            q: 1,
            reset_val: 0,
            reset_kind: ResetKind::None,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        attach_two_clock_domains(&mut m);
        m.flop_domains.insert(0, 0);
        m.flop_domains.insert(1, 1);
        m.drives.push((0, 1));

        let compacted = compact_node_ids(&mut m);
        assert_eq!(compacted, 1, "only the dead flop Q node should be removed");
        assert_eq!(m.flops.len(), 1);
        assert_eq!(m.flops[0].id, 0);
        assert_eq!(m.flops[0].q, 0);
        assert_eq!(
            m.flop_domain(0),
            1,
            "the surviving old flop-1 domain must follow the new FlopId"
        );
        validate(&m).expect("compacting explicit-domain flops must preserve IR validity");
    }

    #[test]
    fn merge_equivalent_flops_rewrites_consumers_and_deps() {
        let mut m =
            exact_signature_flop_fixture(IdentityMode::NodeId, FactorizationLevel::Cse, 0, 0);
        m.instances.push(Instance {
            id: 0,
            name: "u_0".into(),
            module: "child".into(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(0, 2)],
            param_bindings: Vec::new(),
        });

        let removed = merge_equivalent_flops(&mut m);
        assert_eq!(removed, 1);
        assert_eq!(m.flops.len(), 1);
        assert_eq!(m.flops_merged, 0, "pass returns count; caller records it");
        assert_eq!(
            m.instances[0].inputs,
            vec![(0, 1)],
            "instance inputs must be remapped away from stale duplicate Q nodes"
        );

        let Node::Gate { operands, deps, .. } = &m.nodes[3] else {
            panic!("drive root should still be the add gate");
        };
        assert_eq!(operands, &vec![1, 1]);
        assert_eq!(deps.len(), 1, "virtual flop deps should coalesce");
        assert!(deps.contains_flop_virtual(0));

        let compacted = compact_node_ids(&mut m);
        assert_eq!(compacted, 1, "duplicate FlopQ should become unreachable");
        validate(&m).expect("merged module should still validate");
        assert_eq!(m.flops[0].id, 0);
        assert_eq!(m.flops[0].q, 1);
        match &m.nodes[1] {
            Node::FlopQ { flop, width } => {
                assert_eq!((*flop, *width), (0, 8));
            }
            other => panic!("expected surviving canonical FlopQ, got {other:?}"),
        }
    }

    #[test]
    fn exact_flop_merge_preserves_distinct_mux_branches() {
        let m = exact_signature_flop_fixture(IdentityMode::NodeId, FactorizationLevel::Cse, 0, 0);
        check_flop_merge_mux_branches(m, merge_equivalent_flops);
    }

    #[test]
    fn bisimulation_flop_merge_preserves_distinct_mux_branches() {
        let m = mutual_swap_flop_fixture(ResetKind::Async, 0);
        check_flop_merge_mux_branches(m, merge_bisimilar_flops);
    }

    fn check_flop_merge_mux_branches(mut fixture: Module, merge: fn(&mut Module) -> u32) {
        let canonical_q = fixture.flops[0].q;
        let duplicate_q = fixture.nodes.len() as NodeId;
        let mut duplicate = fixture.flops[0].clone();
        duplicate.id = 2;
        duplicate.q = duplicate_q;
        fixture.nodes.push(Node::FlopQ { flop: 2, width: 8 });
        fixture.flops.push(duplicate);
        let selector = push_primary(&mut fixture, 10, 1);
        let mux = push_raw_gate(
            &mut fixture,
            GateOp::Mux,
            vec![selector, canonical_q, duplicate_q],
            8,
        );
        push_output(&mut fixture, 11, "mux_out", mux);
        validate(&fixture).expect("state mux fixture should validate");

        for rate in [0.0, 0.5, 1.0] {
            let mut m = fixture.clone();
            m.mux_arm_duplication_rate = rate;
            let merge_both = rate > 0.0;
            assert_eq!(merge(&mut m), if merge_both { 2 } else { 1 }, "rate {rate}");
            compact_node_ids(&mut m);
            validate(&m).expect("merged flop mux should validate");
            let Node::Gate { operands, deps, .. } = &m.nodes[m.drives.last().unwrap().1 as usize]
            else {
                panic!("expected a mux at the new output");
            };
            assert_eq!(operands[1], m.flops[0].q);
            assert_eq!(operands[2], m.flops[usize::from(!merge_both)].q);
            assert!(deps.contains_flop_virtual(0));
            assert_eq!(deps.contains_flop_virtual(1), !merge_both);
            assert_eq!(merge(&mut m), 0);
        }
    }

    #[test]
    fn compact_remaps_instance_input_bindings() {
        let mut m = Module {
            name: "parent".into(),
            ..Module::default()
        };
        m.nodes.push(Node::PrimaryInput { port: 0, width: 1 });
        m.nodes.push(Node::PrimaryInput { port: 1, width: 1 });
        m.instances.push(Instance {
            id: 0,
            name: "u_0".into(),
            module: "child".into(),
            role: crate::ir::InstanceRole::PlannedChild,
            inputs: vec![(0, 1)],
            param_bindings: Vec::new(),
        });

        let compacted = compact_node_ids(&mut m);
        assert_eq!(compacted, 1, "dead primary input should be removed");
        assert_eq!(m.nodes.len(), 1, "only the bound input should remain");
        assert_eq!(m.instances[0].inputs, vec![(0, 0)]);
    }

    #[test]
    fn merge_equivalent_flops_respects_relaxed_identity() {
        let mut m =
            exact_signature_flop_fixture(IdentityMode::Relaxed, FactorizationLevel::EGraph, 0, 0);
        let removed = merge_equivalent_flops(&mut m);
        assert_eq!(removed, 0);
        assert_eq!(m.flops.len(), 2);
        let Node::Gate { operands, deps, .. } = &m.nodes[3] else {
            panic!("fixture root should be an add gate");
        };
        assert_eq!(operands, &vec![1, 2]);
        assert_eq!(deps.len(), 2);
    }

    #[test]
    fn merge_equivalent_flops_keeps_distinct_reset_signatures() {
        let mut m =
            exact_signature_flop_fixture(IdentityMode::NodeId, FactorizationLevel::Cse, 0, 1);
        let removed = merge_equivalent_flops(&mut m);
        assert_eq!(removed, 0);
        assert_eq!(m.flops.len(), 2);
    }

    #[test]
    fn flop_enable_survives_compaction_and_distinguishes_updates() {
        use crate::introspect::analyze::{
            module_flop_provenance, module_longest_path, module_support_cones,
        };

        let mut m =
            exact_signature_flop_fixture(IdentityMode::NodeId, FactorizationLevel::EGraph, 0, 0);
        m.bisimulation_flop_merge = true;
        push_constant(&mut m, 8, 39);
        let a = push_primary(&mut m, 4, 1);
        let b = push_primary(&mut m, 5, 1);
        let enable_a = push_raw_gate(&mut m, GateOp::Not, vec![a], 1);
        m.flops[0].enable = Some(enable_a);
        m.flops[1].enable = Some(b);

        assert_eq!(merge_equivalent_flops(&mut m), 0);
        assert_eq!(merge_bisimilar_flops(&mut m), 0);
        let mut same_enable = m.clone();
        same_enable.flops[1].enable = Some(enable_a);
        assert!(modules_sequentially_equivalent(&m, &m));
        assert!(!modules_sequentially_equivalent(&m, &same_enable));
        assert_ne!(
            crate::metrics::canonical_module_signature(&m),
            crate::metrics::canonical_module_signature(&same_enable)
        );
        assert_eq!(merge_equivalent_flops(&mut same_enable), 1);

        assert_eq!(compact_node_ids(&mut m), 1);
        validate(&m).unwrap();
        let enable = m.flops[0].enable.unwrap();
        assert_eq!(enable, enable_a - 1);
        assert!(matches!(
            &m.nodes[enable as usize],
            Node::Gate {
                op: GateOp::Not,
                ..
            }
        ));
        let cone = module_support_cones(&m, Some("flop:0"));
        assert_eq!(cone.results[0].support_inputs, ["a", "i_4"]);
        assert_eq!(cone.results[0].cone_depth, 1);
        assert_eq!(
            module_longest_path(&m, Some("flop:0")).longest_path[0].path[0].node,
            enable
        );
        assert_eq!(
            module_flop_provenance(&m, Some("flop:0")).flop_provenance[0].enable_node,
            Some(enable)
        );
    }

    #[test]
    fn merge_equivalent_flops_preserves_resetless_startup_state() {
        let mut m =
            exact_signature_flop_fixture(IdentityMode::NodeId, FactorizationLevel::Cse, 0, 0);
        let reset = m.reset.take().unwrap();
        m.inputs.retain(|port| port.id != reset);
        for flop in &mut m.flops {
            flop.reset_kind = ResetKind::None;
        }
        validate(&m).unwrap();

        assert_eq!(merge_equivalent_flops(&mut m), 0);
        compact_node_ids(&mut m);
        assert_eq!(m.flops.len(), 2);
        assert_ne!(m.flops[0].q, m.flops[1].q);
        validate(&m).unwrap();
    }

    #[test]
    fn merge_equivalent_flops_keeps_distinct_clock_domains() {
        let mut m =
            exact_signature_flop_fixture(IdentityMode::NodeId, FactorizationLevel::Cse, 0, 0);
        attach_two_clock_domains(&mut m);
        m.flop_domains.insert(0, 0);
        m.flop_domains.insert(1, 1);

        let removed = merge_equivalent_flops(&mut m);
        assert_eq!(removed, 0, "cross-domain state must not merge");
        assert_eq!(m.flops.len(), 2);
        assert_eq!(m.flop_domain(0), 0);
        assert_eq!(m.flop_domain(1), 1);
        validate(&m).expect("cross-domain no-merge fixture should remain valid");
    }

    #[test]
    fn merge_equivalent_flops_merges_same_explicit_clock_domain() {
        let mut m =
            exact_signature_flop_fixture(IdentityMode::NodeId, FactorizationLevel::Cse, 0, 0);
        attach_two_clock_domains(&mut m);
        m.flop_domains.insert(0, 1);
        m.flop_domains.insert(1, 1);

        let removed = merge_equivalent_flops(&mut m);
        assert_eq!(removed, 1);
        assert_eq!(m.flops.len(), 1);
        assert_eq!(
            m.flop_domain(0),
            1,
            "explicit surviving domain must be remapped to the dense FlopId"
        );

        let compacted = compact_node_ids(&mut m);
        assert_eq!(compacted, 1, "duplicate Q should become unreachable");
        assert_eq!(m.flop_domain(0), 1);
        validate(&m).expect("same-domain merged fixture should validate after compaction");
    }

    #[test]
    fn merge_equivalent_flops_keeps_self_feedback_cones_distinct_when_q_endpoints_differ() {
        let mut m = self_feedback_flop_fixture();

        let removed = merge_equivalent_flops(&mut m);
        assert_eq!(removed, 0, "different q endpoints must stay distinct");
        assert_eq!(m.flops.len(), 2);
    }

    #[test]
    fn merge_equivalent_flops_merges_reset_defined_self_hold_flops() {
        let mut m = self_hold_flop_fixture(8, 8, 0, 0, ResetKind::Async);

        let removed = merge_equivalent_flops(&mut m);
        assert_eq!(removed, 1);
        assert_eq!(m.flops.len(), 1);
        assert_eq!(
            m.drives,
            vec![(0, 0), (1, 0)],
            "duplicate self-hold Q consumers should use the canonical Q"
        );

        let compacted = compact_node_ids(&mut m);
        assert_eq!(compacted, 1, "duplicate self-hold Q should compact");
        validate(&m).expect("merged self-hold flops should still validate");
    }

    #[test]
    fn merge_equivalent_flops_keeps_resetless_self_hold_flops_distinct() {
        let mut m = self_hold_flop_fixture(8, 8, 0, 0, ResetKind::None);

        let removed = merge_equivalent_flops(&mut m);
        assert_eq!(
            removed, 0,
            "without reset there is no reset-defined equality point"
        );
        assert_eq!(m.flops.len(), 2);
    }

    // ----- IDENTITY-DEEPENING.2b: bounded bisimulation flop merge -----

    #[test]
    fn merge_bisimilar_flops_merges_mutual_swap_registers() {
        // The mutual swap (D_f = Q_g, D_g = Q_f, equal reset) is exactly
        // the recorded mutually-recursive-register no-merge boundary that
        // the exact pass provably cannot prove: each flop's D-cone keys a
        // *different* concrete FlopQ endpoint.
        let mut exact = mutual_swap_flop_fixture(ResetKind::Async, 0);
        assert_eq!(
            merge_equivalent_flops(&mut exact),
            0,
            "exact pass cannot prove mutually-recursive registers equivalent"
        );
        assert_eq!(exact.flops.len(), 2);

        // Bisimulation (knob on) identifies them: reset gives the t=0 base
        // case, and the quotient transition (FlopQ -> class rep) is stable.
        let mut m = mutual_swap_flop_fixture(ResetKind::Async, 0);
        assert_eq!(
            merge_bisimilar_flops(&mut m),
            1,
            "bisimulation should merge the mutually-recursive register pair"
        );
        assert_eq!(m.flops.len(), 1);

        compact_node_ids(&mut m);
        validate(&m).expect("merged mutual-swap registers should validate");

        // Downstream-bank reproduction hook (IDENTITY-DEEPENING.2b): the
        // mutual swap of two equal-reset registers collapses to one
        // self-holding register, which is downstream-clean across Verilator,
        // both Yosys modes, and Icarus. Default no-op; re-bank with
        //   ANVIL_DUMP_BISIM_SV=1 cargo test --lib \
        //     merge_bisimilar_flops_merges_mutual_swap_registers
        // then lint the printed path with the three tools. The dump lands on
        // the project's own volume via `crate::paths` — never `/tmp`, which is
        // a different volume for a checkout on an external disk and is purged
        // behind your back (`VOLUME-DATA-LOCALITY.2`).
        if std::env::var("ANVIL_DUMP_BISIM_SV").is_ok() {
            // Per-process, so two concurrent banking runs on one clone
            // write two files rather than racing one (`CI-GATE-HEALTH.10`);
            // the path to lint is the one printed below.
            let dir = crate::paths::process_scratch("anvil-bisim-dump");
            std::fs::create_dir_all(&dir).unwrap();
            let path = dir.join("anvil-bisim-merged.sv");
            std::fs::write(&path, crate::emit::to_sv(&m)).unwrap();
            eprintln!("ANVIL_DUMP_BISIM_SV: wrote {}", path.display());
        }
    }

    #[test]
    fn merge_bisimilar_flops_is_default_off() {
        let mut m = mutual_swap_flop_fixture(ResetKind::Async, 0);
        m.bisimulation_flop_merge = false; // the default
        assert_eq!(
            merge_bisimilar_flops(&mut m),
            0,
            "default-off knob must not merge (byte-identical contract)"
        );
        assert_eq!(m.flops.len(), 2);
    }

    #[test]
    fn merge_bisimilar_flops_keeps_resetless_mutual_swap_distinct() {
        // No reset => no provable equal initial state => the bisimulation
        // base case fails, so the mutual swap must NOT merge. This
        // preserves the reset-defined-self-hold-flop-identity boundary.
        let mut m = mutual_swap_flop_fixture(ResetKind::None, 0);
        assert_eq!(
            merge_bisimilar_flops(&mut m),
            0,
            "resetless mutually-recursive state has no base case"
        );
        assert_eq!(m.flops.len(), 2);
    }

    #[test]
    fn merge_bisimilar_flops_respects_relaxed_identity() {
        let mut m = mutual_swap_flop_fixture(ResetKind::Async, 0);
        m.identity_mode = IdentityMode::Relaxed;
        assert_eq!(
            merge_bisimilar_flops(&mut m),
            0,
            "relaxed identity is the real off-switch"
        );
        assert_eq!(m.flops.len(), 2);
    }

    #[test]
    fn merge_bisimilar_flops_requires_egraph_level() {
        let mut m = mutual_swap_flop_fixture(ResetKind::Async, 0);
        m.factorization_level = FactorizationLevel::Cse;
        assert_eq!(
            merge_bisimilar_flops(&mut m),
            0,
            "bisimulation requires effective e-graph (parity with semantic gate merge)"
        );
        assert_eq!(m.flops.len(), 2);
    }

    #[test]
    fn merge_bisimilar_flops_keeps_non_bisimilar_flops_distinct() {
        // f: D = Q_g ; g: D = a (primary input). Same width/reset/domain,
        // but their transitions differ under every state correspondence, so
        // refinement must split them and merge nothing.
        let mut m = non_bisimilar_flop_fixture();
        assert_eq!(
            merge_bisimilar_flops(&mut m),
            0,
            "flops with genuinely different transitions must not merge"
        );
        assert_eq!(m.flops.len(), 2);
    }

    /// A two-deep delay-line stateful leaf module (`out` = `in` delayed two
    /// cycles). When `double_not` is set, the first flop's D-cone is the
    /// semantically-equal `~~in` instead of a bare `in`, so the module is
    /// *structurally distinct* (an extra two `Not` gates) while staying
    /// *sequentially equivalent* — exactly the cross-module merge target.
    fn delay2_leaf(name: &str, double_not: bool, reset_kind: ResetKind) -> Module {
        let mut m = Module {
            name: name.into(),
            identity_mode: IdentityMode::NodeId,
            factorization_level: FactorizationLevel::EGraph,
            ..Module::default()
        };
        // Shared interface: clk(0), rst_n(1), in(2) -> out(3).
        m.inputs.push(Port {
            id: 0,
            name: "clk".into(),
            width: 1,
            dir: Direction::In,
        });
        m.inputs.push(Port {
            id: 1,
            name: "rst_n".into(),
            width: 1,
            dir: Direction::In,
        });
        m.inputs.push(Port {
            id: 2,
            name: "in".into(),
            width: 1,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 3,
            name: "out".into(),
            width: 1,
            dir: Direction::Out,
        });
        m.clock = Some(0);
        m.reset = Some(1);

        m.nodes.push(Node::PrimaryInput { port: 2, width: 1 }); // 0 = in
        let d0: NodeId = if double_not {
            m.nodes.push(Node::Gate {
                op: GateOp::Not,
                operands: vec![0],
                width: 1,
                deps: DepSet::from_port(2),
            }); // 1 = ~in
            m.nodes.push(Node::Gate {
                op: GateOp::Not,
                operands: vec![1],
                width: 1,
                deps: DepSet::from_port(2),
            }); // 2 = ~~in
            2
        } else {
            0
        };
        let q0_node = m.nodes.len() as NodeId;
        m.nodes.push(Node::FlopQ { flop: 0, width: 1 }); // Q_0
        let q1_node = m.nodes.len() as NodeId;
        m.nodes.push(Node::FlopQ { flop: 1, width: 1 }); // Q_1

        m.flops.push(Flop {
            id: 0,
            width: 1,
            d: Some(d0), // stage 0 captures `in` (possibly via ~~in)
            q: q0_node,
            reset_val: 0,
            reset_kind,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.flops.push(Flop {
            id: 1,
            width: 1,
            d: Some(q0_node), // stage 1 captures stage 0's Q
            q: q1_node,
            reset_val: 0,
            reset_kind,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.drives.push((3, q1_node)); // out = Q_1 (two-cycle delay)

        rebuild_instance_tables(&mut m);
        m
    }

    /// A one-deep delay module sharing the delay-line interface and flop shape
    /// but observing stage 0 (`out` = `in` delayed *one* cycle): genuinely
    /// NOT sequentially equivalent to [`delay2_leaf`].
    fn delay1_leaf(name: &str) -> Module {
        let mut m = delay2_leaf(name, false, ResetKind::Async);
        // Rewire the output drive from Q_1 (node 2) to Q_0 (node 1).
        let q0_node = 1 as NodeId;
        m.drives.clear();
        m.drives.push((3, q0_node));
        rebuild_instance_tables(&mut m);
        m
    }

    #[test]
    fn modules_sequentially_equivalent_merges_structurally_distinct_delay_lines() {
        // Two two-cycle delay lines, one built with a redundant `~~in` D-cone:
        // structurally distinct (so `dedup_modules` keeps them apart) but
        // sequentially equivalent up to the identity state correspondence the
        // cross-module bisimulation discovers.
        let a = delay2_leaf("delay_a", false, ResetKind::Async);
        let b = delay2_leaf("delay_b", true, ResetKind::Async);
        assert!(
            modules_sequentially_equivalent(&a, &b),
            "two-cycle delay lines must be proven sequentially equivalent"
        );
        // Symmetric.
        assert!(modules_sequentially_equivalent(&b, &a));
    }

    #[test]
    fn modules_sequentially_equivalent_rejects_non_equivalent_delays() {
        let a = delay2_leaf("delay2", false, ResetKind::Async);
        let c = delay1_leaf("delay1");
        assert!(
            !modules_sequentially_equivalent(&a, &c),
            "one-cycle and two-cycle delays differ for some input sequence"
        );
    }

    #[test]
    fn modules_sequentially_equivalent_compares_clock_edge_and_reset_polarity() {
        let mut a = delay2_leaf("delay_a", false, ResetKind::Async);
        let mut b = delay2_leaf("delay_b", true, ResetKind::Async);
        a.active_high_reset_ports.insert(a.reset.unwrap());
        assert!(!modules_sequentially_equivalent(&a, &b));
        assert!(!modules_sequentially_equivalent(&b, &a));
        b.active_high_reset_ports.insert(b.reset.unwrap());
        assert!(modules_sequentially_equivalent(&a, &b));
        a.falling_edge_clock_ports.insert(a.clock.unwrap());
        assert!(!modules_sequentially_equivalent(&a, &b));
        assert!(!modules_sequentially_equivalent(&b, &a));
        b.falling_edge_clock_ports.insert(b.clock.unwrap());
        assert!(modules_sequentially_equivalent(&a, &b));
    }

    #[test]
    fn modules_sequentially_equivalent_rejects_resetless_modules() {
        // No reset => no t=0 base case => the cross-module correspondence is
        // unprovable. Carries the resetless boundary forward.
        let a = delay2_leaf("delay_a", false, ResetKind::None);
        let b = delay2_leaf("delay_b", true, ResetKind::None);
        assert!(
            !modules_sequentially_equivalent(&a, &b),
            "resetless stateful modules have no bisimulation base case"
        );
    }

    #[test]
    fn modules_sequentially_equivalent_rejects_interface_mismatch() {
        let a = delay2_leaf("delay_a", false, ResetKind::Async);
        let mut b = delay2_leaf("delay_b", true, ResetKind::Async);
        // Widen the output port: same behaviour class, different interface, so
        // an instance rewrite would break parent-side bindings => reject.
        b.outputs[0].width = 2;
        assert!(
            !modules_sequentially_equivalent(&a, &b),
            "mismatched output interface must not merge"
        );
    }

    #[test]
    fn merge_equivalent_flops_keeps_self_hold_reset_mismatches_distinct() {
        let mut m = self_hold_flop_fixture(8, 8, 0, 1, ResetKind::Async);

        let removed = merge_equivalent_flops(&mut m);
        assert_eq!(removed, 0);
        assert_eq!(m.flops.len(), 2);
    }

    #[test]
    fn merge_equivalent_flops_keeps_self_hold_domain_mismatches_distinct() {
        let mut m = self_hold_flop_fixture(8, 8, 0, 0, ResetKind::Async);
        attach_two_clock_domains(&mut m);
        m.flop_domains.insert(0, 0);
        m.flop_domains.insert(1, 1);

        let removed = merge_equivalent_flops(&mut m);
        assert_eq!(removed, 0);
        assert_eq!(m.flops.len(), 2);
        validate(&m).expect("cross-domain self-hold fixture should remain valid");
    }

    #[test]
    fn merge_equivalent_flops_keeps_self_hold_width_mismatches_distinct() {
        let mut m = self_hold_flop_fixture(8, 4, 0, 0, ResetKind::Async);

        let removed = merge_equivalent_flops(&mut m);
        assert_eq!(removed, 0);
        assert_eq!(m.flops.len(), 2);
        validate(&m).expect("width-mismatch self-hold fixture should remain valid");
    }

    #[test]
    fn merge_equivalent_flops_merges_same_endpoint_duplicate_d_cones() {
        let mut m = non_self_duplicate_d_fixture();

        let removed = merge_equivalent_flops(&mut m);
        assert_eq!(removed, 1);
        assert_eq!(m.flops.len(), 1);

        let compacted = compact_node_ids(&mut m);
        assert_eq!(
            compacted, 2,
            "duplicate D-cone and Q should become unreachable"
        );
        validate(&m).expect("merged duplicate D-cones should still validate");
    }

    #[test]
    fn merge_equivalent_flops_merges_small_semantic_equivalents_with_same_endpoints() {
        let mut m = semantic_equivalent_d_fixture();

        let removed = merge_equivalent_flops(&mut m);
        assert_eq!(removed, 1);
        assert_eq!(m.flops.len(), 1);

        let compacted = compact_node_ids(&mut m);
        assert_eq!(
            compacted, 3,
            "duplicate semantic cone subtree and Q should become unreachable"
        );
        validate(&m).expect("merged semantic-equivalent D-cones should still validate");
    }

    #[test]
    fn merge_equivalent_gates_merges_small_semantic_equivalents() {
        let mut m = semantic_equivalent_gate_fixture();
        let before = checked_output_table(&m);

        let removed = merge_equivalent_gates(&mut m);
        assert_eq!(removed, 1);
        assert_eq!(checked_output_table(&m), before);

        let compacted = compact_node_ids(&mut m);
        assert_eq!(compacted, 1, "duplicate semantic gate should compact");
        assert_eq!(checked_output_table(&m), before);
    }

    #[test]
    fn merge_equivalent_gates_folds_small_semantic_gate_to_existing_endpoint() {
        let mut m = semantic_endpoint_fold_gate_fixture();
        let before = checked_output_table(&m);

        let removed = merge_equivalent_gates(&mut m);
        assert_eq!(removed, 1);
        assert_eq!(
            m.drives[0].1, 0,
            "gate proven equal to the canonical endpoint should be rewired to that endpoint"
        );
        assert_eq!(checked_output_table(&m), before);

        let compacted = compact_node_ids(&mut m);
        assert_eq!(
            compacted, 4,
            "folded endpoint-equivalent cone should become unreachable"
        );
        assert_eq!(checked_output_table(&m), before);
    }

    #[test]
    fn wide_case_selector_merge_preserves_the_default() {
        let mut m = Module {
            name: "wide_case_selector".into(),
            factorization_level: FactorizationLevel::EGraph,
            ..Module::default()
        };
        let input = push_primary(&mut m, 0, 1);
        let selector = push_constant(&mut m, usize::BITS + 1, 1u128 << usize::BITS);
        let one = push_constant(&mut m, 1, 1);
        let zero = push_constant(&mut m, 1, 0);
        let case = push_raw_gate(&mut m, GateOp::CaseMux, vec![selector, one, zero], 1);
        let root = push_raw_gate(&mut m, GateOp::Xor, vec![case, input], 1);
        m.outputs.push(Port {
            id: 1,
            name: "out".into(),
            width: 1,
            dir: Direction::Out,
        });
        m.drives.push((1, root));

        let before = checked_output_table(&m);
        assert!(merge_equivalent_gates(&mut m) > 0);
        assert_eq!(m.drives, [(1, input)], "the case default is zero");
        assert_eq!(checked_output_table(&m), before);
        compact_node_ids(&mut m);
        assert_eq!(checked_output_table(&m), before);
    }

    #[test]
    fn merge_equivalent_gates_folds_small_semantic_gate_to_existing_constant() {
        let mut m = semantic_constant_fold_gate_fixture();
        let before = checked_output_table(&m);

        let removed = merge_equivalent_gates(&mut m);
        assert_eq!(removed, 1);
        assert_eq!(
            m.drives[0].1, 1,
            "gate proven equal to an existing constant should be rewired to that constant"
        );
        assert_eq!(checked_output_table(&m), before);

        let compacted = compact_node_ids(&mut m);
        assert_eq!(
            compacted, 3,
            "constant-equivalent helper cone should become unreachable"
        );
        assert_eq!(checked_output_table(&m), before);
    }

    #[test]
    fn merge_equivalent_gates_keeps_same_shape_different_endpoints_distinct() {
        let mut m = same_shape_different_endpoints_gate_fixture();
        let before = checked_output_table(&m);

        let removed = merge_equivalent_gates(&mut m);
        assert_eq!(
            removed, 3,
            "tautology sub-cones may merge and each root may fold to its own endpoint"
        );
        assert_eq!(
            m.drives,
            vec![(4, 0), (5, 2)],
            "same-shape cones over different endpoints must not collapse to the same canonical node"
        );

        assert_eq!(checked_output_table(&m), before);

        m.drives[1].1 = m.drives[0].1;
        assert_ne!(checked_output_table(&m), before, "a legal but wrong merge");
    }

    #[test]
    fn merge_equivalent_gates_respects_requested_level() {
        let mut m = semantic_equivalent_gate_fixture();
        m.factorization_level = FactorizationLevel::Peephole;

        let removed = merge_equivalent_gates(&mut m);
        assert_eq!(removed, 0);
    }

    #[test]
    fn merge_equivalent_gates_respects_relaxed_identity() {
        use crate::config::IdentityMode;

        let mut m = semantic_equivalent_gate_fixture();
        m.identity_mode = IdentityMode::Relaxed;

        let removed = merge_equivalent_gates(&mut m);
        assert_eq!(removed, 0);
    }

    #[test]
    fn merge_equivalent_fsms_merges_duplicate_blocks_and_remaps_consumers() {
        let mut m = duplicate_fsm_fixture(IdentityMode::NodeId, FactorizationLevel::Cse, false);

        let removed = merge_equivalent_fsms(&mut m);
        assert_eq!(removed, 1);
        assert_eq!(m.fsms.len(), 1);

        let Node::Gate { operands, deps, .. } = &m.nodes[3] else {
            panic!("drive root should still be the fsm-output combiner");
        };
        assert_eq!(
            operands,
            &vec![1, 1],
            "duplicate FsmOut consumers must be rewired to the canonical output"
        );
        assert_eq!(deps.len(), 1, "virtual FSM deps should coalesce");
        assert!(deps.contains_fsm_virtual(0));

        let compacted = compact_node_ids(&mut m);
        assert_eq!(compacted, 1, "duplicate FsmOut should become unreachable");
        validate(&m).expect("merged duplicate FSMs should still validate");
        assert_eq!(m.fsms[0].id, 0);
        match &m.nodes[1] {
            Node::FsmOut { fsm, width } => {
                assert_eq!((*fsm, *width), (0, 8));
            }
            other => panic!("expected surviving canonical FsmOut, got {other:?}"),
        }
    }

    #[test]
    fn fsm_merge_preserves_distinct_mux_branches() {
        let mut fixture =
            duplicate_fsm_fixture(IdentityMode::NodeId, FactorizationLevel::Cse, false);
        let mut duplicate = fixture.fsms[0].clone();
        duplicate.id = 2;
        fixture.fsms.push(duplicate);
        let duplicate_out = fixture.nodes.len() as NodeId;
        fixture.nodes.push(Node::FsmOut { fsm: 2, width: 8 });
        fixture.nodes.push(Node::FsmOut { fsm: 2, width: 8 });
        push_output(&mut fixture, 10, "alias_out", duplicate_out + 1);
        let canonical_alias = fixture.nodes.len() as NodeId;
        fixture.nodes.push(Node::FsmOut { fsm: 0, width: 8 });
        let selector = push_primary(&mut fixture, 11, 1);
        let mux = push_raw_gate(
            &mut fixture,
            GateOp::Mux,
            vec![selector, duplicate_out, canonical_alias],
            8,
        );
        push_output(&mut fixture, 12, "mux_out", mux);
        validate(&fixture).expect("FSM mux fixture should validate");

        for rate in [0.0, 0.5, 1.0] {
            let mut m = fixture.clone();
            m.mux_arm_duplication_rate = rate;
            let merge_both = rate > 0.0;
            assert_eq!(
                merge_equivalent_fsms(&mut m),
                if merge_both { 2 } else { 1 },
                "rate {rate}"
            );
            compact_node_ids(&mut m);
            validate(&m).expect("merged FSM mux should validate");
            let Node::Gate { operands, deps, .. } = &m.nodes[m.drives[2].1 as usize] else {
                panic!("expected a mux at the third output");
            };
            let duplicate_fsm = u32::from(!merge_both);
            assert_eq!(operands[1] == operands[2], merge_both);
            assert!(matches!(
                m.nodes[operands[2] as usize],
                Node::FsmOut { fsm: 0, .. }
            ));
            for node_id in [operands[1], m.drives[1].1] {
                assert!(
                    matches!(m.nodes[node_id as usize], Node::FsmOut { fsm, .. } if fsm == duplicate_fsm)
                );
            }
            assert!(deps.contains_fsm_virtual(0));
            assert_eq!(deps.contains_fsm_virtual(1), !merge_both);
            assert_eq!(merge_equivalent_fsms(&mut m), 0);
        }
    }

    #[test]
    fn merge_equivalent_fsms_respects_relaxed_identity() {
        let mut m = duplicate_fsm_fixture(IdentityMode::Relaxed, FactorizationLevel::EGraph, false);

        let removed = merge_equivalent_fsms(&mut m);
        assert_eq!(removed, 0);
        assert_eq!(m.fsms.len(), 2);
    }

    #[test]
    fn merge_equivalent_fsms_respects_factorization_off() {
        let mut m = duplicate_fsm_fixture(IdentityMode::NodeId, FactorizationLevel::None, false);

        let removed = merge_equivalent_fsms(&mut m);
        assert_eq!(removed, 0);
        assert_eq!(m.fsms.len(), 2);
    }

    #[test]
    fn merge_equivalent_fsms_keeps_distinct_selector_proofs() {
        let mut m = duplicate_fsm_fixture(IdentityMode::NodeId, FactorizationLevel::Cse, true);

        let removed = merge_equivalent_fsms(&mut m);
        assert_eq!(removed, 0, "different selector endpoints are distinct FSMs");
        assert_eq!(m.fsms.len(), 2);
    }

    #[test]
    fn semantic_merge_proof_skips_large_low_support_cones() {
        let mut m = Module {
            max_ast_instances: u32::MAX,
            factorization_level: FactorizationLevel::EGraph,
            ..Module::default()
        };
        let x = push_primary(&mut m, 0, 1);
        let y = push_primary(&mut m, 1, 1);
        let mut root = x;
        for _ in 0..(MAX_MERGE_SEMANTIC_CONE_NODES + 8) {
            root = push_raw_gate(&mut m, GateOp::Xor, vec![root, y], 1);
        }

        let mut endpoint_memo = std::collections::HashMap::new();
        assert!(
            semantic_cone_proof(&m, root, &mut endpoint_memo).is_none(),
            "semantic merge proof must skip large cones even when endpoint support stays tiny"
        );
    }

    #[test]
    fn semantic_merge_proof_accepts_tiny_twelve_bit_cones() {
        let mut m = Module {
            max_ast_instances: u32::MAX,
            factorization_level: FactorizationLevel::EGraph,
            ..Module::default()
        };
        let operands: Vec<NodeId> = (0..MAX_SEMANTIC_SUPPORT_BITS)
            .map(|port| push_primary(&mut m, port, 1))
            .collect();
        let root = push_raw_gate(&mut m, GateOp::Concat, operands, MAX_SEMANTIC_SUPPORT_BITS);

        let mut endpoint_memo = std::collections::HashMap::new();
        let proof =
            semantic_cone_proof(&m, root, &mut endpoint_memo).expect("tiny 12-bit proof fits");
        assert_eq!(proof.endpoints.len(), MAX_SEMANTIC_SUPPORT_BITS as usize);
        assert_eq!(proof.outputs.len(), 1usize << MAX_SEMANTIC_SUPPORT_BITS);
    }

    #[test]
    fn semantic_merge_proof_skips_twelve_bit_cones_over_work_budget() {
        let mut m = Module {
            max_ast_instances: u32::MAX,
            factorization_level: FactorizationLevel::EGraph,
            ..Module::default()
        };
        let inputs: Vec<NodeId> = (0..MAX_SEMANTIC_SUPPORT_BITS)
            .map(|port| push_primary(&mut m, port, 1))
            .collect();
        let mut root = inputs[0];
        for &input in &inputs[1..] {
            root = push_raw_gate(&mut m, GateOp::Xor, vec![root, input], 1);
        }
        let max_twelve_bit_nodes =
            MAX_MERGE_SEMANTIC_WORK_UNITS / (1usize << MAX_SEMANTIC_SUPPORT_BITS);
        while m.nodes.len() <= max_twelve_bit_nodes {
            root = push_raw_gate(&mut m, GateOp::Xor, vec![root, inputs[0]], 1);
        }

        let mut endpoint_memo = std::collections::HashMap::new();
        assert!(
            semantic_cone_proof(&m, root, &mut endpoint_memo).is_none(),
            "12-bit proofs must stay within the old 10-bit work envelope"
        );
    }

    fn push_primary(m: &mut Module, port: PortId, width: u32) -> NodeId {
        if !m.inputs.iter().any(|existing| existing.id == port) {
            m.inputs.push(Port {
                id: port,
                name: format!("i_{port}"),
                width,
                dir: Direction::In,
            });
        }
        let node_id = m.nodes.len() as NodeId;
        m.nodes.push(Node::PrimaryInput { port, width });
        node_id
    }

    fn push_constant(m: &mut Module, width: u32, value: u128) -> NodeId {
        let (node_id, _) = m.intern_constant(width, value);
        node_id
    }

    fn deps_of(m: &Module, id: NodeId) -> DepSet {
        match &m.nodes[id as usize] {
            Node::PrimaryInput { port, .. } => DepSet::from_port(*port),
            Node::Constant { .. } => DepSet::new(),
            Node::InstanceOutput { instance, port, .. } => {
                DepSet::from_instance_output_virtual(*instance, *port)
            }
            Node::FlopQ { flop, .. } => DepSet::from_flop_virtual(*flop),
            Node::MemRead { mem, read_port, .. } => m.memory_read_dependencies(*mem, *read_port),
            Node::FsmOut { fsm, .. } => DepSet::from_fsm_virtual(*fsm),
            Node::Gate { deps, .. } => deps.clone(),
        }
    }

    fn push_gate(m: &mut Module, op: GateOp, operands: Vec<NodeId>, width: u32) -> NodeId {
        let dep_sets: Vec<DepSet> = operands
            .iter()
            .map(|operand| deps_of(m, *operand))
            .collect();
        let dep_refs: Vec<&DepSet> = dep_sets.iter().collect();
        let deps = DepSet::union(&dep_refs);
        let (node_id, _) = m.intern_gate(op, operands, width, deps);
        node_id
    }

    fn push_raw_gate(m: &mut Module, op: GateOp, operands: Vec<NodeId>, width: u32) -> NodeId {
        let dep_sets: Vec<DepSet> = operands
            .iter()
            .map(|operand| deps_of(m, *operand))
            .collect();
        let dep_refs: Vec<&DepSet> = dep_sets.iter().collect();
        let deps = DepSet::union(&dep_refs);
        let node_id = m.nodes.len() as NodeId;
        m.nodes.push(Node::Gate {
            op,
            operands,
            width,
            deps,
        });
        node_id
    }

    fn push_output(m: &mut Module, port: PortId, name: &str, root: NodeId) {
        m.outputs.push(Port {
            id: port,
            name: name.into(),
            width: m.nodes[root as usize].width(),
            dir: Direction::Out,
        });
        m.drives.push((port, root));
    }

    fn checked_output_table(m: &Module) -> crate::metrics::SemanticModuleProof {
        validate(m).expect("valid combinational rewrite fixture");
        crate::metrics::semantic_module_proof_with_modules(m, &BTreeMap::new())
            .expect("combinational fixture fits the proof budget")
    }

    #[test]
    fn signed_operators_use_two_complement_widths_in_bounded_proofs() {
        let mut m = Module {
            factorization_level: FactorizationLevel::EGraph,
            identity_mode: IdentityMode::NodeId,
            ..Module::default()
        };
        let left = push_primary(&mut m, 0, 2);
        let right = push_primary(&mut m, 1, 2);
        let amount = push_primary(&mut m, 2, 3);
        let wide = push_raw_gate(&mut m, GateOp::Signed(SignedOp::Resize), vec![left], 128);
        let signed_lt = push_raw_gate(
            &mut m,
            GateOp::Signed(SignedOp::LessThan),
            vec![left, right],
            1,
        );
        let unsigned_lt = push_raw_gate(&mut m, GateOp::Lt, vec![left, right], 1);
        let shifted = push_raw_gate(
            &mut m,
            GateOp::Signed(SignedOp::ShiftRight),
            vec![left, amount],
            2,
        );
        for (port, name, root) in [
            (3, "wide", wide),
            (4, "signed_lt", signed_lt),
            (5, "unsigned_lt", unsigned_lt),
            (6, "shifted", shifted),
        ] {
            push_output(&mut m, port, name, root);
        }

        let signed = |value: i32| (value << 30) >> 30;
        let proof = |root| {
            semantic_cone_proof(&m, root, &mut HashMap::new())
                .expect("signed fixture fits the gate proof budget")
                .outputs
        };
        assert_eq!(
            proof(wide),
            (0..4).map(|bits| signed(bits) as u128).collect::<Vec<_>>()
        );
        assert_eq!(
            proof(signed_lt),
            (0..16)
                .map(|bits| u128::from(signed(bits & 3) < signed(bits >> 2)))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            proof(shifted),
            (0..32)
                .map(|bits| ((signed(bits & 3) >> (bits >> 2)) as u128) & 3)
                .collect::<Vec<_>>()
        );

        let before = checked_output_table(&m);
        merge_equivalent_gates(&mut m);
        compact_node_ids(&mut m);
        assert_ne!(m.drives[1].1, m.drives[2].1);
        assert_eq!(checked_output_table(&m), before);
    }

    #[test]
    fn guarded_division_proofs_handle_zero_and_even_divisors() {
        use crate::ir::GuardedOp;

        let mut m = Module {
            factorization_level: FactorizationLevel::EGraph,
            identity_mode: IdentityMode::NodeId,
            ..Module::default()
        };
        let lhs = push_primary(&mut m, 0, 4);
        let rhs = push_primary(&mut m, 1, 4);
        for (port, name, op) in [
            (2, "quotient", GuardedOp::Divide),
            (3, "remainder", GuardedOp::Remainder),
        ] {
            let root = push_raw_gate(&mut m, GateOp::Guarded(op), vec![lhs, rhs], 4);
            push_output(&mut m, port, name, root);
            let proof = semantic_cone_proof(&m, root, &mut HashMap::new()).unwrap();
            let expected: Vec<_> = (0..256_u128)
                .map(|bits| {
                    let dividend = bits & 15;
                    let divisor = (bits >> 4).max(1);
                    let quotient = dividend / divisor;
                    match op {
                        GuardedOp::Divide => quotient,
                        GuardedOp::Remainder => dividend - quotient * divisor,
                    }
                })
                .collect();
            assert_eq!(proof.outputs, expected);
        }

        let before = checked_output_table(&m);
        merge_equivalent_gates(&mut m);
        compact_node_ids(&mut m);
        assert_ne!(m.drives[0].1, m.drives[1].1);
        assert_eq!(checked_output_table(&m), before);

        let wide_lhs = push_constant(&mut m, 128, u128::MAX);
        let wide_rhs = push_constant(&mut m, 128, 0);
        let divide = GateOp::Guarded(GuardedOp::Divide);
        let wide = push_raw_gate(&mut m, divide, vec![wide_lhs, wide_rhs], 128);
        let proof = semantic_cone_proof(&m, wide, &mut HashMap::new()).unwrap();
        assert_eq!(proof.outputs, [u128::MAX]);

        let larger_lhs = push_constant(&mut m, 129, u128::MAX);
        let larger_rhs = push_constant(&mut m, 129, 0);
        let larger = push_raw_gate(&mut m, divide, vec![larger_lhs, larger_rhs], 129);
        assert!(semantic_cone_proof(&m, larger, &mut HashMap::new()).is_none());
    }

    #[test]
    fn constant_power_proofs_keep_the_low_result_bits() {
        use crate::ir::PowerExponent;

        let mut m = Module {
            factorization_level: FactorizationLevel::EGraph,
            identity_mode: IdentityMode::NodeId,
            ..Module::default()
        };
        let base = push_primary(&mut m, 0, 8);
        let square = push_raw_gate(&mut m, GateOp::Power(PowerExponent::Square), vec![base], 8);
        let cube = push_raw_gate(&mut m, GateOp::Power(PowerExponent::Cube), vec![base], 8);
        push_output(&mut m, 1, "squared", square);
        push_output(&mut m, 2, "cubed", cube);

        let proof = |root| {
            semantic_cone_proof(&m, root, &mut HashMap::new())
                .unwrap()
                .outputs
        };
        assert_eq!(
            proof(square),
            (0..256_u128)
                .map(|base| (base * base) & 255)
                .collect::<Vec<_>>()
        );
        assert_eq!(
            proof(cube),
            (0..256_u128)
                .map(|base| (base * base * base) & 255)
                .collect::<Vec<_>>()
        );
        let before = checked_output_table(&m);
        merge_equivalent_gates(&mut m);
        compact_node_ids(&mut m);
        assert_ne!(m.drives[0].1, m.drives[1].1);
        assert_eq!(checked_output_table(&m), before);
    }

    fn compare_construction_layer(
        mut prefix: Module,
        layer: FactorizationLevel,
        cases: Vec<(GateOp, Vec<NodeId>, u32)>,
    ) {
        let (previous, rewrites): (_, fn(&Module) -> u64) = match layer {
            FactorizationLevel::Associative => (FactorizationLevel::Commutative, |m| {
                m.flatten_associative_applied
            }),
            FactorizationLevel::ConstantFold => (FactorizationLevel::Associative, |m| {
                m.fold_identities_applied
            }),
            FactorizationLevel::Peephole => (FactorizationLevel::ConstantFold, |m| {
                m.peephole_rewrites_applied
            }),
            _ => panic!("expected a construction rewrite layer"),
        };
        let observer_port = prefix.inputs.len() as PortId;
        let observer = push_primary(&mut prefix, observer_port, 1);
        let mut before = prefix.clone();
        let mut after = prefix;
        before.factorization_level = previous;
        after.factorization_level = layer;

        for (index, (op, operands, width)) in cases.into_iter().enumerate() {
            let port = observer_port + 1 + index as PortId;
            let name = format!("o_{index}");
            let original = push_gate(&mut before, op, operands.clone(), width);
            assert!(
                matches!(
                    before.nodes[original as usize],
                    Node::Gate { op: original_op, .. } if original_op == op
                ),
                "{previous:?} already rewrote {op:?} at output {name}, width={width}"
            );
            let count = rewrites(&after);
            let rewritten = push_gate(&mut after, op, operands, width);
            assert!(
                rewrites(&after) > count,
                "{layer:?} did not rewrite {op:?} at output {name}, width={width}"
            );
            // Keep each output live even when its tested subexpression is constant.
            let original_output = push_raw_gate(
                &mut before,
                GateOp::Concat,
                vec![original, observer],
                width + 1,
            );
            let rewritten_output = push_raw_gate(
                &mut after,
                GateOp::Concat,
                vec![rewritten, observer],
                width + 1,
            );
            push_output(&mut before, port, &name, original_output);
            push_output(&mut after, port, &name, rewritten_output);
        }

        assert_eq!(rewrites(&before), 0);
        assert_eq!(
            checked_output_table(&before),
            checked_output_table(&after),
            "{layer:?}"
        );
    }

    #[test]
    fn construction_rewrites_preserve_tables_after_flattening() {
        for width in 1..=3 {
            let mut m = Module {
                name: "construction_associative".into(),
                ..Module::default()
            };
            let a = push_primary(&mut m, 0, width);
            let b = push_primary(&mut m, 1, width);
            let c = push_primary(&mut m, 2, width);
            let mut cases = Vec::new();
            for op in [
                GateOp::And,
                GateOp::Or,
                GateOp::Xor,
                GateOp::Add,
                GateOp::Mul,
            ] {
                let inner = push_raw_gate(&mut m, op, vec![b, c], width);
                cases.push((op, vec![a, inner], width));
            }
            for op in [GateOp::And, GateOp::Or, GateOp::Xor] {
                let inner = push_raw_gate(&mut m, op, vec![a, b], width);
                cases.push((op, vec![a, inner], width));
                if op == GateOp::Xor {
                    cases.push((op, vec![a, b, inner], width));
                }
            }
            compare_construction_layer(m, FactorizationLevel::Associative, cases);
        }
    }

    #[test]
    fn construction_rewrites_preserve_tables_after_constant_folding() {
        for width in 2..=4 {
            let mut m = Module {
                name: "construction_constant_fold".into(),
                ..Module::default()
            };
            let a = push_primary(&mut m, 0, width);
            let zero = push_constant(&mut m, width, 0);
            let one = push_constant(&mut m, width, 1);
            let two = push_constant(&mut m, width, 2);
            let max = push_constant(&mut m, width, bitmask(width));
            let overshift = push_constant(&mut m, width, u128::from(width));
            let narrow_one = push_constant(&mut m, 1, 1);
            let mut cases = vec![
                (GateOp::And, vec![a, zero], width),
                (GateOp::Or, vec![a, max], width),
                (GateOp::Mul, vec![a, zero], width),
                (GateOp::Sub, vec![zero, one], width),
            ];
            for op in [
                GateOp::And,
                GateOp::Or,
                GateOp::Xor,
                GateOp::Add,
                GateOp::Mul,
            ] {
                cases.push((op, vec![max, one], width));
                // Use a nonabsorbing pair for the mixed fold, including Or.
                cases.push((op, vec![one, a, two], width));
            }
            for op in [GateOp::Sub, GateOp::Shl, GateOp::Shr] {
                cases.push((op, vec![a, zero], width));
            }
            for op in [GateOp::Shl, GateOp::Shr] {
                cases.push((op, vec![max, overshift], width));
                cases.push((op, vec![max, narrow_one], width));
            }
            compare_construction_layer(m, FactorizationLevel::ConstantFold, cases);
        }
    }

    #[test]
    fn construction_rewrites_preserve_tables_after_peepholes() {
        for width in 2..=4 {
            let mut m = Module {
                name: "construction_peepholes".into(),
                ..Module::default()
            };
            let a = push_primary(&mut m, 0, width);
            let b = push_primary(&mut m, 1, width);
            let zero = push_constant(&mut m, width, 0);
            let one = push_constant(&mut m, width, 1);
            let max = push_constant(&mut m, width, bitmask(width));
            let sel_zero = push_constant(&mut m, 1, 0);
            let sel_one = push_constant(&mut m, 1, 1);
            let not_a = push_raw_gate(&mut m, GateOp::Not, vec![a], width);
            let mut cases = vec![
                (GateOp::Not, vec![not_a], width),
                (GateOp::Not, vec![one], width),
                (GateOp::Mux, vec![sel_zero, a, b], width),
                (GateOp::Mux, vec![sel_one, a, b], width),
                (
                    GateOp::Slice {
                        hi: width - 1,
                        lo: 0,
                    },
                    vec![a],
                    width,
                ),
                (GateOp::Slice { hi: 1, lo: 1 }, vec![one], 1),
                (GateOp::Concat, vec![a], width),
                (GateOp::Concat, vec![one, max], 2 * width),
                (GateOp::RedAnd, vec![max], 1),
                (GateOp::RedOr, vec![one], 1),
                (GateOp::RedXor, vec![max], 1),
            ];
            for op in [
                GateOp::Eq,
                GateOp::Neq,
                GateOp::Lt,
                GateOp::Gt,
                GateOp::Le,
                GateOp::Ge,
            ] {
                let comparison = push_raw_gate(&mut m, op, vec![a, b], 1);
                cases.push((GateOp::Not, vec![comparison], 1));
                cases.push((op, vec![one, max], 1));
            }
            for (op, lhs, rhs) in [
                (GateOp::Lt, a, zero),
                (GateOp::Ge, a, zero),
                (GateOp::Le, a, max),
                (GateOp::Gt, a, max),
                (GateOp::Gt, zero, a),
                (GateOp::Le, zero, a),
                (GateOp::Lt, max, a),
                (GateOp::Ge, max, a),
            ] {
                cases.push((op, vec![lhs, rhs], 1));
            }
            compare_construction_layer(m, FactorizationLevel::Peephole, cases);
        }
    }

    #[test]
    fn settled_aliases_respect_operand_and_mux_duplication_rates() {
        type Rewrite = fn(&mut Module) -> u32;
        let passes: [(&str, GateOp, Rewrite); 4] = [
            ("exact", GateOp::Mux, fold_proven_gates),
            ("flatten", GateOp::Xor, flatten_posthoc_associative_gates),
            ("mixed", GateOp::Add, fold_mixed_associative_constants),
            ("merge", GateOp::Mux, merge_equivalent_gates),
        ];
        for (pass, alias_op, rewrite) in passes {
            for (consumer, alias_first) in [
                (GateOp::Add, false),
                (GateOp::Add, true),
                (GateOp::Mul, false),
                (GateOp::Mul, true),
                (GateOp::Mux, false),
                (GateOp::Mux, true),
            ] {
                for rate in [0.0, 0.5, 1.0] {
                    let context =
                        format!("{pass} {consumer:?} alias_first={alias_first} rate={rate}");
                    let is_mux = consumer == GateOp::Mux;
                    let mut m = Module {
                        name: "settled_operand_alias".into(),
                        factorization_level: FactorizationLevel::EGraph,
                        operand_duplication_rate: if is_mux { 1.0 } else { rate },
                        mux_arm_duplication_rate: if is_mux { rate } else { 1.0 },
                        ..Module::default()
                    };
                    let a = push_primary(&mut m, 0, 3);
                    let b = push_primary(&mut m, 1, 3);
                    let make_alias = |m: &mut Module, target, helper| match alias_op {
                        GateOp::Mux => {
                            let one = push_constant(m, 1, 1);
                            push_raw_gate(m, GateOp::Mux, vec![one, target, helper], 3)
                        }
                        GateOp::Xor => {
                            let inner = push_raw_gate(m, GateOp::Xor, vec![helper, target], 3);
                            push_raw_gate(m, GateOp::Xor, vec![helper, inner], 3)
                        }
                        GateOp::Add => {
                            let one = push_constant(m, 3, 1);
                            let seven = push_constant(m, 3, 7);
                            push_raw_gate(m, GateOp::Add, vec![target, one, seven], 3)
                        }
                        _ => unreachable!(),
                    };
                    let alias = make_alias(&mut m, b, a);
                    let unrelated = make_alias(&mut m, a, b);
                    let mut original = Vec::new();
                    if is_mux {
                        original.push(push_primary(&mut m, 4, 1));
                    }
                    original.extend(if alias_first { [alias, b] } else { [b, alias] });
                    let root = push_raw_gate(&mut m, consumer, original.clone(), 3);
                    push_output(&mut m, 2, "expression", root);
                    push_output(&mut m, 3, "unrelated_alias", unrelated);
                    let before = checked_output_table(&m);

                    let strict = if is_mux { rate == 0.0 } else { rate < 1.0 };
                    // This small mux also has a proof for replacing its entire output.
                    let replace_mux = is_mux && pass == "merge";
                    let expected_changes = if strict { 1 } else { 2 } + u32::from(replace_mux);
                    assert_eq!(rewrite(&mut m), expected_changes, "{context}");
                    let mut expected = original;
                    if !strict {
                        expected[usize::from(is_mux)..].fill(b);
                    }
                    assert!(
                        matches!(
                            &m.nodes[root as usize],
                            Node::Gate { operands, .. } if operands == &expected
                        ),
                        "{context}"
                    );
                    let output = if replace_mux { b } else { root };
                    assert_eq!(m.drives, [(2, output), (3, a)], "{context}");
                    assert_eq!(checked_output_table(&m), before, "{context}");
                }
            }
        }
    }

    #[test]
    fn settled_aliases_can_keep_one_of_two_competing_remaps() {
        let mut m = Module {
            name: "competing_arithmetic_aliases".into(),
            factorization_level: FactorizationLevel::EGraph,
            ..Module::default()
        };
        let a = push_primary(&mut m, 0, 3);
        let b = push_primary(&mut m, 1, 3);
        let zero = push_constant(&mut m, 1, 0);
        let one = push_constant(&mut m, 1, 1);
        let first = push_raw_gate(&mut m, GateOp::Mux, vec![one, b, a], 3);
        let second = push_raw_gate(&mut m, GateOp::Mux, vec![zero, a, b], 3);
        let add = push_raw_gate(&mut m, GateOp::Add, vec![first, second], 3);
        push_output(&mut m, 2, "sum", add);
        let before = checked_output_table(&m);

        assert_eq!(merge_equivalent_gates(&mut m), 1);
        assert!(matches!(
            &m.nodes[add as usize],
            Node::Gate { operands, .. } if operands == &[b, second]
        ));
        assert_eq!(checked_output_table(&m), before);
    }

    #[test]
    fn flatten_posthoc_associative_gates_preserves_bounded_output_tables() {
        for width in 1..=3 {
            for op in [
                GateOp::And,
                GateOp::Or,
                GateOp::Xor,
                GateOp::Add,
                GateOp::Mul,
            ] {
                let mut m = Module {
                    name: "settled_associative".into(),
                    factorization_level: FactorizationLevel::Associative,
                    ..Module::default()
                };
                let a = push_primary(&mut m, 0, width);
                let b = push_primary(&mut m, 1, width);
                let c = push_primary(&mut m, 2, width);
                let inner = push_raw_gate(&mut m, op, vec![b, c], width);
                let outer = push_raw_gate(&mut m, op, vec![a, inner], width);
                push_output(&mut m, 3, "nested", outer);

                let before = checked_output_table(&m);
                assert_eq!(flatten_posthoc_associative_gates(&mut m), 1);
                assert!(matches!(
                    &m.nodes[outer as usize],
                    Node::Gate { operands, .. } if operands == &[a, b, c]
                ));
                assert_eq!(checked_output_table(&m), before, "{op:?} width={width}");
            }
        }
    }

    #[test]
    fn flatten_posthoc_associative_gates_preserves_cancelling_xor_outputs() {
        let mut m = Module {
            name: "settled_xor_cancellation".into(),
            factorization_level: FactorizationLevel::Associative,
            ..Module::default()
        };
        let a = push_primary(&mut m, 0, 3);
        let b = push_primary(&mut m, 1, 3);
        let inner = push_raw_gate(&mut m, GateOp::Xor, vec![a, b], 3);
        let alias = push_raw_gate(&mut m, GateOp::Xor, vec![a, inner], 3);
        let zero = push_raw_gate(&mut m, GateOp::Xor, vec![a, b, inner], 3);
        push_output(&mut m, 2, "alias", alias);
        push_output(&mut m, 3, "zero", zero);

        let before = checked_output_table(&m);
        assert_eq!(flatten_posthoc_associative_gates(&mut m), 2);
        assert_eq!(m.drives, [(2, b), (3, zero)]);
        assert!(matches!(
            m.nodes[zero as usize],
            Node::Constant { width: 3, value: 0 }
        ));
        assert_eq!(checked_output_table(&m), before);
    }

    #[test]
    fn flatten_posthoc_associative_gates_flattens_legal_nested_add() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: FactorizationLevel::Associative,
            ..Module::default()
        };
        let a = push_primary(&mut m, 0, 1);
        let b = push_primary(&mut m, 1, 1);
        let c = push_primary(&mut m, 2, 1);
        let inner = push_raw_gate(&mut m, GateOp::Add, vec![b, c], 1);
        let outer = push_raw_gate(&mut m, GateOp::Add, vec![a, inner], 1);

        let flattened = flatten_posthoc_associative_gates(&mut m);
        assert_eq!(flattened, 1);
        assert!(
            matches!(
                &m.nodes[outer as usize],
                Node::Gate {
                    op: GateOp::Add,
                    operands,
                    width: 1,
                    ..
                } if operands == &vec![a, b, c]
            ),
            "post-remap associative pass should splice the inner Add operands into the outer Add"
        );
    }

    #[test]
    fn flatten_posthoc_associative_gates_keeps_duplicate_bearing_add_nested() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: FactorizationLevel::Associative,
            operand_duplication_rate: 0.0,
            ..Module::default()
        };
        let a = push_primary(&mut m, 0, 1);
        let b = push_primary(&mut m, 1, 1);
        let inner = push_raw_gate(&mut m, GateOp::Add, vec![a, b], 1);
        let outer = push_raw_gate(&mut m, GateOp::Add, vec![a, inner], 1);
        push_output(&mut m, 2, "nested", outer);
        let before = checked_output_table(&m);

        let flattened = flatten_posthoc_associative_gates(&mut m);
        assert_eq!(flattened, 0);
        assert!(
            matches!(
                &m.nodes[outer as usize],
                Node::Gate {
                    op: GateOp::Add,
                    operands,
                    width: 1,
                    ..
                } if operands == &vec![a, inner]
            ),
            "duplicate-bearing Add nesting must remain intact under the strict duplicate policy"
        );
        assert_eq!(checked_output_table(&m), before);
    }

    #[test]
    fn flatten_posthoc_associative_gates_dedups_idempotent_duplicates() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: FactorizationLevel::Associative,
            ..Module::default()
        };
        let a = push_primary(&mut m, 0, 1);
        let b = push_primary(&mut m, 1, 1);
        let and = push_raw_gate(&mut m, GateOp::And, vec![a, b, a], 1);
        push_output(&mut m, 2, "duplicate_and", and);
        let before = checked_output_table(&m);

        let flattened = flatten_posthoc_associative_gates(&mut m);
        assert_eq!(flattened, 1);
        assert!(
            matches!(
                &m.nodes[and as usize],
                Node::Gate {
                    op: GateOp::And,
                    operands,
                    width: 1,
                    ..
                } if operands == &vec![a, b]
            ),
            "post-remap associative pass should still dedup idempotent duplicates even without a same-op child splice"
        );
        assert_eq!(checked_output_table(&m), before);
    }

    #[test]
    fn late_wide_constant_folds_preserve_carries_and_masks() {
        let mut m = Module::default();
        let input = push_primary(&mut m, 0, 256);
        let low_mask = push_constant(&mut m, 256, u128::MAX);
        let other_mask = push_constant(&mut m, 256, u128::MAX);
        let one = push_constant(&mut m, 256, 1);
        let two = push_constant(&mut m, 256, 2);
        let add = push_raw_gate(&mut m, GateOp::Add, vec![input, low_mask, one], 256);
        let multiply = push_raw_gate(&mut m, GateOp::Mul, vec![input, low_mask, two], 256);
        let masked = push_raw_gate(&mut m, GateOp::And, vec![input, low_mask, other_mask], 256);

        assert_eq!(fold_mixed_associative_constants(&mut m), 1);
        for id in [add, multiply] {
            assert!(
                matches!(&m.nodes[id as usize], Node::Gate { operands, .. } if operands.len() == 3)
            );
        }
        let Node::Gate { operands, .. } = &m.nodes[masked as usize] else {
            panic!("the wide and must keep its low-bit mask");
        };
        assert_eq!(operands.len(), 2);
        assert!(operands.contains(&input));
        assert!(operands.iter().any(|&id| matches!(
            m.nodes[id as usize],
            Node::Constant {
                width: 256,
                value: u128::MAX
            }
        )));
    }

    #[test]
    fn fold_mixed_associative_constants_cancels_duplicate_ones_in_width1_add() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: FactorizationLevel::ConstantFold,
            ..Module::default()
        };
        let x = push_primary(&mut m, 0, 1);
        let y = push_primary(&mut m, 1, 1);
        let one = push_constant(&mut m, 1, 1);
        let add = push_raw_gate(&mut m, GateOp::Add, vec![one, x, one, y], 1);

        let simplified = fold_mixed_associative_constants(&mut m);
        assert_eq!(simplified, 1);
        assert!(
            matches!(
                &m.nodes[add as usize],
                Node::Gate {
                    op: GateOp::Add,
                    operands,
                    width: 1,
                    ..
                } if operands == &vec![x, y]
            ),
            "1-bit Add with two literal ones should cancel them modulo 2"
        );
    }

    fn late_constant_fold_fixture(op: GateOp, width: u32, pair: (u128, u128)) -> Module {
        let mut m = Module {
            name: "late_constant_fold".into(),
            max_ast_instances: 2,
            factorization_level: FactorizationLevel::ConstantFold,
            ..Module::default()
        };
        let input = push_primary(&mut m, 0, width);
        let observer = push_primary(&mut m, 1, width);
        let lhs = push_constant(&mut m, width, pair.0);
        let rhs = push_constant(&mut m, width, pair.1);
        let mixed = push_raw_gate(&mut m, op, vec![lhs, input, rhs], width);
        let constants = push_raw_gate(&mut m, op, vec![lhs, rhs], width);
        for (port, name, result) in [(2, "mixed", mixed), (3, "constant_pair", constants)] {
            // The independent input keeps the output live even when the fold is constant.
            let root = push_raw_gate(&mut m, GateOp::Xor, vec![observer, result], width);
            m.outputs.push(Port {
                id: port,
                name: name.into(),
                width,
                dir: Direction::Out,
            });
            m.drives.push((port, root));
        }
        m
    }

    #[test]
    fn late_constant_fold_preserves_bounded_output_tables() {
        use crate::metrics::semantic_module_proof_with_modules;

        let modules = BTreeMap::new();
        let mut cases = 0;
        for width in 1..=4 {
            let mask = bitmask(width);
            let pairs = BTreeSet::from([(0, 0), (0, 1), (1, 1), (mask, 1), (mask, mask)]);
            for op in [
                GateOp::And,
                GateOp::Or,
                GateOp::Xor,
                GateOp::Add,
                GateOp::Mul,
            ] {
                for &pair in &pairs {
                    let mut m = late_constant_fold_fixture(op, width, pair);
                    validate(&m).expect("valid raw mixed-constant fixture");
                    let before = semantic_module_proof_with_modules(&m, &modules)
                        .expect("raw fixture fits the proof budget");
                    assert_eq!(
                        fold_mixed_associative_constants(&mut m),
                        2,
                        "{op:?} width={width} pair={pair:?}"
                    );
                    validate(&m).expect("valid mixed-constant rewrite result");
                    let after = semantic_module_proof_with_modules(&m, &modules)
                        .expect("rewritten fixture fits the same proof budget");
                    assert_eq!(before, after, "{op:?} width={width} pair={pair:?}");
                    cases += 1;
                }
            }
        }
        assert_eq!(cases, 90);
    }

    #[test]
    fn late_constant_fold_proof_rejects_a_wrong_aggregate() {
        use crate::metrics::semantic_module_proof_with_modules;

        let modules = BTreeMap::new();
        let mut m = late_constant_fold_fixture(GateOp::Add, 2, (1, 1));
        let before = semantic_module_proof_with_modules(&m, &modules)
            .expect("raw fixture fits the proof budget");
        assert_eq!(fold_mixed_associative_constants(&mut m), 2);
        let after = semantic_module_proof_with_modules(&m, &modules)
            .expect("rewritten fixture fits the proof budget");
        assert_eq!(before, after);

        let aggregate = m
            .nodes
            .iter_mut()
            .find(|node| matches!(node, Node::Constant { width: 2, value: 2 }))
            .expect("two ones were folded to two");
        *aggregate = Node::Constant { width: 2, value: 3 };
        rebuild_instance_tables(&mut m);
        validate(&m).expect("the wrong aggregate still produces valid IR");
        let planted = semantic_module_proof_with_modules(&m, &modules)
            .expect("the planted rewrite still fits the proof budget");
        assert_ne!(
            before, planted,
            "the comparison must detect the wrong aggregate"
        );
    }

    /// A bit reported known must hold on every input, or a real output gets replaced for
    /// being constant when it is not. So every gate small enough to enumerate, in real
    /// generated modules across every shape, is checked bit by bit against the same
    /// exhaustive evaluator the fold passes trust. It floors on how much it checked, since
    /// a soundness test that reaches nothing passes.
    #[test]
    fn known_bits_agree_with_exhaustive_evaluation() {
        use crate::ir::known_bits::known_bits;
        use crate::{Config, Generator};

        let configs = [
            Config::default(),
            Config {
                case_mux_prob: 0.5,
                casez_mux_prob: 0.5,
                for_fold_prob: 0.5,
                priority_encoder_prob: 0.5,
                ..Config::default()
            },
            Config {
                flop_prob: 0.0,
                ..Config::default()
            },
        ];
        let (mut gates, mut with_known, mut bits_checked) = (0u64, 0u64, 0u64);
        let mut ops_seen = std::collections::BTreeSet::new();
        for (index, base) in configs.iter().enumerate() {
            for seed in 0..24u64 {
                let mut generator = Generator::new(Config {
                    seed: seed + 1000 * index as u64,
                    ..base.clone()
                });
                let m = generator.generate_module();
                let mut known_memo = HashMap::new();
                let mut endpoint_memo = HashMap::new();
                for id in 0..m.nodes.len() as NodeId {
                    let Node::Gate { op, width, .. } = &m.nodes[id as usize] else {
                        continue;
                    };
                    let (op, width) = (*op, *width);
                    if width > 128 {
                        continue;
                    }
                    let endpoints = collect_leaf_endpoints(&m, id, &mut endpoint_memo, None);
                    let support: u32 = endpoints.iter().map(|e| e.width()).sum();
                    if support > 10 {
                        continue;
                    }
                    let known = known_bits(&m, id, &mut known_memo);
                    let mut offsets = HashMap::new();
                    let mut offset = 0u32;
                    for endpoint in &endpoints {
                        offsets.insert(*endpoint, offset);
                        offset += endpoint.width();
                    }
                    gates += 1;
                    ops_seen.insert(format!("{op:?}").chars().take(6).collect::<String>());
                    if known.zero | known.one != 0 {
                        with_known += 1;
                    }
                    assert_eq!(known.zero & known.one, 0, "gate {id}: a bit is both");
                    for assignment in 0..(1u128 << support) {
                        let mut memo = HashMap::new();
                        let value = evaluate_node_under_assignment(
                            &m, id, assignment, &offsets, &mut memo, None,
                        );
                        bits_checked += u128::from((known.zero | known.one).count_ones()) as u64;
                        assert_eq!(
                            value & known.zero,
                            0,
                            "seed {seed} gate {id} {op:?}: a bit known 0 reads 1, value {value:#x}, known {known:?}"
                        );
                        assert_eq!(
                            value & known.one,
                            known.one,
                            "seed {seed} gate {id} {op:?}: a bit known 1 reads 0, value {value:#x}, known {known:?}"
                        );
                    }
                }
            }
        }
        assert!(
            gates > 2_000,
            "only {gates} gates were small enough to check"
        );
        assert!(
            with_known > 1_000,
            "only {with_known} gates had a known bit"
        );
        assert!(
            bits_checked > 100_000,
            "only {bits_checked} bits were checked"
        );
        assert!(
            ops_seen.len() >= 12,
            "only these ops were reached: {ops_seen:?}"
        );
    }

    /// What induction says about a flop must hold on every cycle. So real generated modules
    /// run from reset, cycle by cycle, with random inputs and free memories, on the same
    /// evaluator, and every known bit of every flop is checked on every cycle. It floors on
    /// how much it checked, since a soundness test that reaches nothing passes.
    #[test]
    fn flop_facts_hold_on_every_cycle() {
        use crate::ir::known_bits::flop_facts;
        use crate::{Config, Generator};
        use rand::{Rng, SeedableRng};

        let configs = [
            Config::default(),
            Config {
                flop_prob: 1.0,
                ..Config::default()
            },
        ];
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(37);
        let (mut flops_with_facts, mut bits_checked, mut stuck_whole) = (0u64, 0u64, 0u64);
        for (index, base) in configs.iter().enumerate() {
            for seed in 0..64u64 {
                let mut generator = Generator::new(Config {
                    seed: seed + 1000 * index as u64,
                    ..base.clone()
                });
                let m = generator.generate_module();
                let facts = flop_facts(&m);
                flops_with_facts += facts.values().filter(|k| k.zero | k.one != 0).count() as u64;
                stuck_whole += m
                    .flops
                    .iter()
                    .filter(|f| {
                        facts.get(&f.id).is_some_and(|k| {
                            (k.zero | k.one) & bitmask(f.width) == bitmask(f.width)
                        })
                    })
                    .count() as u64;
                let mut state: HashMap<FlopId, u128> = m
                    .flops
                    .iter()
                    .map(|f| (f.id, f.reset_val & bitmask(f.width)))
                    .collect();
                for _cycle in 0..64 {
                    // Leaves are seeded, so the evaluator reads them and needs no assignment.
                    let mut memo: HashMap<NodeId, u128> = HashMap::new();
                    for id in 0..m.nodes.len() as NodeId {
                        match &m.nodes[id as usize] {
                            Node::FlopQ { flop, .. } => {
                                memo.insert(id, state[flop]);
                            }
                            Node::PrimaryInput { width, .. }
                            | Node::MemRead { width, .. }
                            | Node::FsmOut { width, .. }
                            | Node::InstanceOutput { width, .. } => {
                                memo.insert(id, rng.gen::<u128>() & bitmask(*width));
                            }
                            _ => {}
                        }
                    }
                    let offsets = HashMap::new();
                    let mut next = HashMap::new();
                    for flop in &m.flops {
                        let Some(d) = flop.d else { continue };
                        let value =
                            evaluate_node_under_assignment(&m, d, 0, &offsets, &mut memo, None)
                                & bitmask(flop.width);
                        if let Some(known) = facts.get(&flop.id) {
                            bits_checked += u64::from((known.zero | known.one).count_ones());
                            assert_eq!(
                                value & known.zero,
                                0,
                                "seed {seed} flop {}: a bit known 0 reads 1",
                                flop.id
                            );
                            assert_eq!(
                                value & known.one,
                                known.one,
                                "seed {seed} flop {}: a bit known 1 reads 0",
                                flop.id
                            );
                        }
                        next.insert(flop.id, value);
                    }
                    state.extend(next);
                }
            }
        }
        assert!(
            flops_with_facts > 50,
            "only {flops_with_facts} flops had a known bit"
        );
        assert!(
            stuck_whole > 5,
            "only {stuck_whole} flops were wholly stuck"
        );
        assert!(
            bits_checked > 50_000,
            "only {bits_checked} bits were checked"
        );
    }

    /// Induction on hand-built flops: what holds, what does not, and a pair that hold only
    /// because each holds the other.
    #[test]
    fn flop_facts_read_each_shape() {
        use crate::ir::known_bits::{flop_facts, is_constant};
        use crate::ir::{Flop, FlopKind, FlopMux, ResetKind};

        let mut m = Module::default();
        let input = push_primary(&mut m, 0, 4);
        let zero = push_constant(&mut m, 4, 0);
        let flop = |m: &mut Module, id: FlopId, reset_val: u128| {
            m.nodes.push(Node::FlopQ { flop: id, width: 4 });
            let q = (m.nodes.len() - 1) as NodeId;
            m.flops.push(Flop {
                id,
                width: 4,
                d: None,
                q,
                reset_val,
                reset_kind: ResetKind::Async,
                enable: None,
                kind: FlopKind::ZeroDefault,
                mux: FlopMux::None,
            });
            q
        };
        let held = flop(&mut m, 0, 0);
        let toggled = flop(&mut m, 1, 0);
        let pair_a = flop(&mut m, 2, 5);
        let pair_b = flop(&mut m, 3, 5);
        let split_a = flop(&mut m, 4, 5);
        let split_b = flop(&mut m, 5, 6);
        let gate = |m: &mut Module, op, operands: Vec<NodeId>| {
            m.nodes.push(Node::Gate {
                op,
                operands,
                width: 4,
                deps: crate::ir::DepSet::default(),
            });
            (m.nodes.len() - 1) as NodeId
        };
        // held <= held & input, from 0: stays 0 on every cycle.
        m.flops[0].d = Some(gate(&mut m, GateOp::And, vec![held, input]));
        // toggled <= ~toggled, from 0: moves on the first cycle.
        m.flops[1].d = Some(gate(&mut m, GateOp::Not, vec![toggled]));
        // Each holds the other, from the same value, so both stay there.
        m.flops[2].d = Some(pair_b);
        m.flops[3].d = Some(pair_a);
        // The same pair from different values swaps, and bit 2 is the only one they share.
        m.flops[4].d = Some(split_b);
        m.flops[5].d = Some(split_a);
        let _ = zero;
        let facts = flop_facts(&m);
        assert!(is_constant(&m, held, &facts), "held at its reset value");
        assert!(
            !is_constant(&m, toggled, &facts),
            "a flop that inverts itself"
        );
        assert!(
            is_constant(&m, pair_a, &facts) && is_constant(&m, pair_b, &facts),
            "a pair"
        );
        assert!(
            !is_constant(&m, split_a, &facts),
            "a pair from different values swaps"
        );
        // 5 is 0101 and 6 is 0110, so bits 3 and 2 agree and bits 1 and 0 do not.
        assert_eq!(facts[&4].one & 0xf, 0b0100);
        assert_eq!(facts[&4].zero & 0xf, 0b1000);
    }

    /// Equal operands cancel in an XOR, and an operand and its inverse leave all ones, whatever
    /// the value is, including through a shift by literal zero. Each row is checked against
    /// evaluation over every value of `x`, so a wrong rule fails here and not silently later.
    #[test]
    fn known_bits_cancels_equal_operands_in_an_xor() {
        use crate::ir::known_bits::{flop_facts, is_constant, known_bits};

        let mut m = Module::default();
        let x = push_primary(&mut m, 0, 4);
        let y = push_primary(&mut m, 1, 4);
        let one = push_constant(&mut m, 4, 1);
        let zero_amount = push_constant(&mut m, 1, 0);
        let gate = |m: &mut Module, op, operands: Vec<NodeId>| {
            m.nodes.push(Node::Gate {
                op,
                operands,
                width: 4,
                deps: crate::ir::DepSet::default(),
            });
            (m.nodes.len() - 1) as NodeId
        };
        let not_x = gate(&mut m, GateOp::Not, vec![x]);
        let not_y = gate(&mut m, GateOp::Not, vec![y]);
        let one_amount = push_constant(&mut m, 1, 1);
        let x_shifted = gate(&mut m, GateOp::Shl, vec![x, zero_amount]);
        let not_shifted = gate(&mut m, GateOp::Not, vec![x_shifted]);
        let x_moved = gate(&mut m, GateOp::Shl, vec![x, one_amount]);
        // Wider than the arithmetic here, so it and its inverse read as unknown and no more.
        let wide = push_primary(&mut m, 2, 200);
        m.nodes.push(Node::Gate {
            op: GateOp::Not,
            operands: vec![wide],
            width: 200,
            deps: crate::ir::DepSet::default(),
        });
        let not_wide = (m.nodes.len() - 1) as NodeId;
        // Narrower than the gate, so all ones at its own width reads as 0 above that.
        let narrow = push_primary(&mut m, 3, 2);
        m.nodes.push(Node::Gate {
            op: GateOp::Not,
            operands: vec![narrow],
            width: 2,
            deps: crate::ir::DepSet::default(),
        });
        let not_narrow = (m.nodes.len() - 1) as NodeId;
        let rows: Vec<(&str, Vec<NodeId>, Option<u128>)> = vec![
            ("x ^ x", vec![x, x], Some(0)),
            ("x ^ x ^ 1", vec![x, x, one], Some(1)),
            ("x ^ ~x", vec![x, not_x], Some(0xf)),
            ("x ^ ~x ^ 1", vec![x, not_x, one], Some(0xe)),
            ("x ^ (x << 0)", vec![x, x_shifted], Some(0)),
            ("(x << 0) ^ ~x", vec![x_shifted, not_x], Some(0xf)),
            ("x ^ ~(x << 0)", vec![x, not_shifted], Some(0xf)),
            ("x ^ x ^ x", vec![x, x, x], None),
            ("x ^ y", vec![x, y], None),
            ("x ^ ~y", vec![x, not_y], None),
            ("x ^ x ^ y", vec![x, x, y], None),
            ("x ^ ~x ^ y", vec![x, not_x, y], None),
            // A shift by anything but zero is another value, so nothing cancels.
            ("x ^ (x << 1)", vec![x, x_moved], None),
            // A later pair must not make a too-wide pair read as known.
            ("narrow ^ ~narrow", vec![narrow, not_narrow], Some(0b0011)),
            ("wide ^ ~wide", vec![wide, not_wide], None),
            (
                "wide ^ ~wide ^ x ^ ~x",
                vec![wide, not_wide, x, not_x],
                None,
            ),
        ];
        let facts = flop_facts(&m);
        // AND and OR read through the same aliases, for a value and its inverse.
        let rows: Vec<(&str, GateOp, Vec<NodeId>, Option<u128>)> = rows
            .into_iter()
            .map(|(name, operands, expected)| (name, GateOp::Xor, operands, expected))
            .chain([
                ("x & ~x", GateOp::And, vec![x, not_x], Some(0)),
                ("x & ~(x << 0)", GateOp::And, vec![x, not_shifted], Some(0)),
                (
                    "(x << 0) & ~x",
                    GateOp::And,
                    vec![x_shifted, not_x],
                    Some(0),
                ),
                ("x | ~(x << 0)", GateOp::Or, vec![x, not_shifted], Some(0xf)),
                (
                    "(x << 0) | ~x",
                    GateOp::Or,
                    vec![x_shifted, not_x],
                    Some(0xf),
                ),
                ("x & ~y", GateOp::And, vec![x, not_y], None),
                ("x & (x << 1)", GateOp::And, vec![x, x_moved], None),
                (
                    "x | ~(x << 1)",
                    GateOp::Or,
                    vec![x, not_x, x_moved],
                    Some(0xf),
                ),
            ])
            .collect();
        for (name, op, operands, expected) in rows {
            let id = gate(&mut m, op, operands);
            assert_eq!(is_constant(&m, id, &facts), expected.is_some(), "{name}");
            let known = known_bits(&m, id, &mut HashMap::new());
            if let Some(value) = expected {
                assert_eq!(known.one & 0xf, value, "{name}");
            }
            // Against evaluation, whatever the rule claimed. y is read at a value of its own,
            // since a rule that wrongly treats x and y as one would pass with them equal.
            for value in 0..16u128 {
                let mut memo: HashMap<NodeId, u128> = HashMap::new();
                memo.insert(x, value);
                memo.insert(y, value ^ 0b0110);
                memo.insert(wide, value.wrapping_mul(0x9e37_79b9));
                memo.insert(narrow, value & 0b11);
                let got =
                    evaluate_node_under_assignment(&m, id, 0, &HashMap::new(), &mut memo, None)
                        & 0xf;
                assert_eq!(
                    got & known.zero,
                    0,
                    "{name} at x={value}: a known 0 reads 1"
                );
                assert_eq!(
                    got & known.one,
                    known.one,
                    "{name} at x={value}: a known 1 reads 0"
                );
            }
        }
    }

    use crate::ir::InstanceId;

    /// One cycle of a module and everything under it, with state per instance path, so a
    /// claim about a child under its parent's bindings is checked against what they do.
    struct HierarchySim<'a> {
        by_name: &'a BTreeMap<&'a str, &'a Module>,
        rng: rand_chacha::ChaCha8Rng,
        state: HashMap<Vec<InstanceId>, HashMap<FlopId, u128>>,
        next: HashMap<Vec<InstanceId>, HashMap<FlopId, u128>>,
    }

    impl HierarchySim<'_> {
        fn reset(&mut self, m: &Module, path: &mut Vec<InstanceId>) {
            use rand::Rng;
            let mut flops = HashMap::new();
            for flop in &m.flops {
                let value = if flop.reset_kind == crate::ir::ResetKind::None {
                    self.rng.gen::<u128>()
                } else {
                    flop.reset_val
                };
                flops.insert(flop.id, value & bitmask(flop.width));
            }
            self.state.insert(path.clone(), flops);
            for inst in &m.instances {
                path.push(inst.id);
                let child = self.by_name[inst.module.as_str()];
                self.reset(child, path);
                path.pop();
            }
        }

        fn run_instance(
            &mut self,
            m: &Module,
            id: InstanceId,
            path: &mut Vec<InstanceId>,
            memo: &mut HashMap<NodeId, u128>,
            done: &mut BTreeSet<InstanceId>,
        ) {
            if !done.insert(id) {
                return;
            }
            let inst = m.instances.iter().find(|i| i.id == id).unwrap();
            // A binding can read a sibling, so that sibling runs first.
            let mut seen = BTreeSet::new();
            let mut stack: Vec<NodeId> = inst.inputs.iter().map(|(_, n)| *n).collect();
            let mut first = BTreeSet::new();
            while let Some(n) = stack.pop() {
                if !seen.insert(n) {
                    continue;
                }
                match &m.nodes[n as usize] {
                    Node::Gate { operands, .. } => stack.extend(operands.iter().copied()),
                    Node::InstanceOutput { instance, .. } => {
                        first.insert(*instance);
                    }
                    _ => {}
                }
            }
            for other in first {
                self.run_instance(m, other, path, memo, done);
            }
            let inputs: HashMap<PortId, u128> = inst
                .inputs
                .iter()
                .map(|(port, node)| {
                    let offsets = HashMap::new();
                    let value = evaluate_node_under_assignment(m, *node, 0, &offsets, memo, None);
                    (*port, value)
                })
                .collect();
            let child = self.by_name[inst.module.as_str()];
            path.push(id);
            let (_, outputs) = self.cycle(child, path, &inputs);
            path.pop();
            for (node, entry) in m.nodes.iter().enumerate() {
                if let Node::InstanceOutput {
                    instance,
                    port,
                    width,
                } = entry
                {
                    if *instance == id {
                        let value = outputs.get(port).copied().unwrap_or(0) & bitmask(*width);
                        memo.insert(node as NodeId, value);
                    }
                }
            }
        }

        fn cycle(
            &mut self,
            m: &Module,
            path: &mut Vec<InstanceId>,
            inputs: &HashMap<PortId, u128>,
        ) -> (HashMap<NodeId, u128>, HashMap<PortId, u128>) {
            use rand::Rng;
            let mut memo: HashMap<NodeId, u128> = HashMap::new();
            let flops = self.state[path.as_slice()].clone();
            for (id, node) in m.nodes.iter().enumerate() {
                let value = match node {
                    Node::PrimaryInput { port, width } => {
                        let free = self.rng.gen::<u128>();
                        inputs.get(port).copied().unwrap_or(free) & bitmask(*width)
                    }
                    Node::FlopQ { flop, .. } => flops[flop],
                    Node::MemRead { width, .. } | Node::FsmOut { width, .. } => {
                        self.rng.gen::<u128>() & bitmask(*width)
                    }
                    _ => continue,
                };
                memo.insert(id as NodeId, value);
            }
            let mut done = BTreeSet::new();
            for inst in &m.instances {
                self.run_instance(m, inst.id, path, &mut memo, &mut done);
            }
            let offsets = HashMap::new();
            let mut next = HashMap::new();
            for flop in &m.flops {
                let value = match flop.d {
                    Some(d) => {
                        evaluate_node_under_assignment(m, d, 0, &offsets, &mut memo, None)
                            & bitmask(flop.width)
                    }
                    None => flops[&flop.id],
                };
                next.insert(flop.id, value);
            }
            self.next.insert(path.clone(), next);
            let outputs = m
                .drives
                .iter()
                .map(|(port, root)| {
                    let value =
                        evaluate_node_under_assignment(m, *root, 0, &offsets, &mut memo, None);
                    (*port, value)
                })
                .collect();
            (memo, outputs)
        }
    }

    fn hierarchical_configs() -> Vec<crate::Config> {
        use crate::Config;
        let routes = Config {
            min_hierarchy_depth: 2,
            max_hierarchy_depth: 2,
            min_child_instances_per_module: 2,
            max_child_instances_per_module: 2,
            hierarchy_sibling_route_prob: 0.5,
            hierarchy_child_input_cone_prob: 0.5,
            hierarchy_parent_flop_prob: 0.3,
            flop_prob: 0.5,
            ..Config::default()
        };
        vec![
            routes.clone(),
            Config {
                hierarchy_parent_cone_instance_prob: 0.5,
                memory_prob: 0.35,
                ..routes.clone()
            },
            Config {
                max_hierarchy_depth: 3,
                max_child_instances_per_module: 3,
                hierarchy_module_dedup: true,
                hierarchy_semantic_module_dedup: true,
                hierarchy_sequential_module_dedup: true,
                bisimulation_flop_merge: true,
                identity_mode: IdentityMode::Relaxed,
                ..routes
            },
        ]
    }

    /// Whether every node in this cone fits the 128 bits the evaluator holds.
    fn cone_fits(m: &Module, node: NodeId, memo: &mut HashMap<NodeId, bool>) -> bool {
        if let Some(fits) = memo.get(&node) {
            return *fits;
        }
        let own = m.nodes[node as usize].width() <= 128;
        let fits = own
            && match &m.nodes[node as usize] {
                Node::Gate { operands, .. } => {
                    operands.iter().all(|operand| cone_fits(m, *operand, memo))
                }
                _ => true,
            };
        memo.insert(node, fits);
        fits
    }

    /// The soundness of reading a child under its parent: every bit the analysis claims on
    /// every node of a top holds on every cycle, in a simulation of the whole hierarchy from
    /// reset with random inputs. A wrong claim here would silently replace a live output.
    #[test]
    fn known_bits_under_a_hierarchy_hold_on_every_cycle() {
        use crate::ir::known_bits::{
            flop_facts, flop_facts_under, known_bits_under, known_bits_with, Hierarchy,
        };
        use crate::Generator;
        use rand::{Rng, SeedableRng};

        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(38);
        let (mut designs, mut bits_checked, mut gained, mut instance_bits, mut parent_flops) =
            (0u64, 0u64, 0u64, 0u64, 0u64);
        for (index, base) in hierarchical_configs().iter().enumerate() {
            for seed in 0..5u64 {
                let design = Generator::new(crate::Config {
                    seed: seed + 1000 * index as u64,
                    ..base.clone()
                })
                .generate_design();
                let by_name: BTreeMap<&str, &Module> = design
                    .modules
                    .iter()
                    .map(|m| (m.name.as_str(), m))
                    .collect();
                let top = by_name[design.top.as_str()];
                designs += 1;
                let hierarchy = Hierarchy::new(&by_name);
                let facts = flop_facts_under(top, &hierarchy);
                let alone = flop_facts(top);
                let (mut with, mut without) = (HashMap::new(), HashMap::new());
                let mut fits = HashMap::new();
                let mut claims = Vec::new();
                for id in 0..top.nodes.len() as NodeId {
                    if !matches!(
                        top.nodes[id as usize],
                        Node::Gate { .. } | Node::FlopQ { .. } | Node::InstanceOutput { .. }
                    ) || !cone_fits(top, id, &mut fits)
                    {
                        continue;
                    }
                    let known = known_bits_under(top, id, &mut with, &facts, &hierarchy);
                    let before = known_bits_with(top, id, &mut without, &alone);
                    let extra =
                        ((known.zero | known.one) & !(before.zero | before.one)).count_ones();
                    gained += u64::from(extra);
                    match &top.nodes[id as usize] {
                        Node::InstanceOutput { .. } => {
                            instance_bits += u64::from(extra);
                        }
                        Node::FlopQ { .. } => {
                            parent_flops += u64::from(extra);
                        }
                        _ => {}
                    }
                    if known.zero | known.one != 0 {
                        claims.push((id, known));
                    }
                }
                let mut sim = HierarchySim {
                    by_name: &by_name,
                    rng: rand_chacha::ChaCha8Rng::seed_from_u64(rng.gen()),
                    state: HashMap::new(),
                    next: HashMap::new(),
                };
                sim.reset(top, &mut Vec::new());
                for cycle in 0..24 {
                    let (mut memo, _) = sim.cycle(top, &mut Vec::new(), &HashMap::new());
                    let offsets = HashMap::new();
                    for (id, known) in &claims {
                        let value =
                            evaluate_node_under_assignment(top, *id, 0, &offsets, &mut memo, None)
                                & bitmask(top.nodes[*id as usize].width());
                        bits_checked += u64::from((known.zero | known.one).count_ones());
                        assert_eq!(
                            value & known.zero,
                            0,
                            "config {index} seed {seed} cycle {cycle} node {id}: a bit known 0 reads 1"
                        );
                        assert_eq!(
                            value & known.one,
                            known.one,
                            "config {index} seed {seed} cycle {cycle} node {id}: a bit known 1 reads 0"
                        );
                    }
                    let next = std::mem::take(&mut sim.next);
                    sim.state = next;
                }
            }
        }
        println!("{designs} designs, {bits_checked} bits, {gained} gained under the hierarchy, {instance_bits} on instance outputs, {parent_flops} on the parent's flops");
        assert!(designs >= 15, "only {designs} designs");
        assert!(
            bits_checked > 500_000,
            "only {bits_checked} bits were checked"
        );
        assert!(
            instance_bits > 100,
            "only {instance_bits} instance-output bits were known"
        );
        assert!(gained > 300, "the hierarchy only added {gained} known bits");
    }

    /// No parent ends generation with an output root the analysis can prove constant.
    #[test]
    fn no_parent_output_root_holds_one_value_under_its_children() {
        use crate::ir::known_bits::{flop_facts_under, is_constant_under, Hierarchy};
        use crate::Generator;

        let (mut parents, mut roots) = (0u64, 0u64);
        // The last is `dedup-identity`'s knobs, on the seeds where the census found outputs this
        // repair replaces, so that this reads a real case and not only quiet designs.
        let mut configs = hierarchical_configs();
        configs.push(crate::Config {
            min_hierarchy_depth: 2,
            max_hierarchy_depth: 3,
            min_child_instances_per_module: 2,
            max_child_instances_per_module: 3,
            hierarchy_module_dedup: true,
            hierarchy_semantic_module_dedup: true,
            hierarchy_sequential_module_dedup: true,
            bisimulation_flop_merge: true,
            identity_mode: IdentityMode::Relaxed,
            flop_prob: 0.35,
            ..crate::Config::default()
        });
        let quiet = configs.len() - 1;
        for (index, base) in configs.iter().enumerate() {
            for seed in 1..=4u64 {
                let design = Generator::new(crate::Config {
                    seed: if index == quiet {
                        seed
                    } else {
                        seed + 1000 * index as u64
                    },
                    ..base.clone()
                })
                .generate_design();
                let by_name: BTreeMap<&str, &Module> = design
                    .modules
                    .iter()
                    .map(|m| (m.name.as_str(), m))
                    .collect();
                for m in design.modules.iter().filter(|m| !m.instances.is_empty()) {
                    parents += 1;
                    let hierarchy = Hierarchy::new(&by_name);
                    let facts = flop_facts_under(m, &hierarchy);
                    for (port, root) in &m.drives {
                        roots += 1;
                        assert!(
                            !is_constant_under(m, *root, &facts, &hierarchy),
                            "config {index} seed {seed} {} output {port}",
                            m.name
                        );
                    }
                }
            }
        }
        println!("{parents} parents, {roots} roots");
        assert!(parents > 40, "only {parents} parents");
        assert!(roots > 300, "only {roots} roots");
    }

    /// A parent's binding decides what a child's output is, and each way out of that reads
    /// as unknown: an input left free, a parameter, a reset that is not the parent's.
    #[test]
    fn a_child_is_read_under_what_its_parent_feeds_it() {
        use crate::ir::known_bits::{
            flop_facts, flop_facts_under, is_constant, is_constant_under, Hierarchy,
        };
        use crate::ir::{Flop, FlopKind, FlopMux, Instance, InstanceRole, ResetKind};

        // child: output = i[1:0], and a flop holding `flop | i[1:0]` from 0.
        let mut child = Module {
            name: "child".into(),
            ..Module::default()
        };
        let input = push_primary(&mut child, 0, 3);
        let reset = push_primary(&mut child, 9, 1);
        let _ = reset;
        child.reset = Some(9);
        child.nodes.push(Node::Gate {
            op: GateOp::Slice { hi: 1, lo: 0 },
            operands: vec![input],
            width: 2,
            deps: crate::ir::DepSet::default(),
        });
        let low = (child.nodes.len() - 1) as NodeId;
        child.nodes.push(Node::FlopQ { flop: 0, width: 2 });
        let q = (child.nodes.len() - 1) as NodeId;
        child.nodes.push(Node::Gate {
            op: GateOp::Or,
            operands: vec![q, low],
            width: 2,
            deps: crate::ir::DepSet::default(),
        });
        let d = (child.nodes.len() - 1) as NodeId;
        child.flops.push(Flop {
            id: 0,
            width: 2,
            d: Some(d),
            q,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        for (id, name) in [(0, "direct"), (1, "held")] {
            child.outputs.push(Port {
                id,
                name: name.into(),
                width: 2,
                dir: Direction::Out,
            });
        }
        child.drives.push((0, low));
        child.drives.push((1, q));

        // The parent: `x & 3'h4` clears the two bits the child reads, and `x` leaves them.
        let build = |masked: bool, params: bool, parent_reset: bool| {
            let mut parent = Module {
                name: "parent".into(),
                ..Module::default()
            };
            let x = push_primary(&mut parent, 0, 3);
            let r = push_primary(&mut parent, 9, 1);
            let other = push_primary(&mut parent, 8, 1);
            parent.reset = Some(9);
            let four = push_constant(&mut parent, 3, 4);
            parent.nodes.push(Node::Gate {
                op: GateOp::And,
                operands: vec![x, four],
                width: 3,
                deps: crate::ir::DepSet::default(),
            });
            let and = (parent.nodes.len() - 1) as NodeId;
            parent.instances.push(Instance {
                id: 0,
                name: "u".into(),
                module: "child".into(),
                role: InstanceRole::PlannedChild,
                inputs: vec![
                    (0, if masked { and } else { x }),
                    (9, if parent_reset { r } else { other }),
                ],
                param_bindings: if params {
                    vec![("W".into(), 4)]
                } else {
                    Vec::new()
                },
            });
            parent.nodes.push(Node::InstanceOutput {
                instance: 0,
                port: 0,
                width: 2,
            });
            parent.nodes.push(Node::InstanceOutput {
                instance: 0,
                port: 1,
                width: 2,
            });
            let n = parent.nodes.len() as NodeId;
            (parent, n - 2, n - 1)
        };
        // child's own view: nothing about it is fixed, since its input is free.
        assert!(!is_constant(&child, low, &flop_facts(&child)));
        let rows = [
            ("masked", true, false, true, (false, false), true),
            ("free", false, false, true, (false, false), false),
            ("parameterized", true, true, true, (false, false), false),
            (
                "reset from elsewhere",
                true,
                false,
                false,
                (false, false),
                false,
            ),
            ("opposite reset", true, false, true, (true, false), false),
            (
                "shared active-high reset",
                true,
                false,
                true,
                (true, true),
                true,
            ),
        ];
        // Two instances of one child, one masked and one free: what is known about the first
        // must not be reused for the second, whichever is read first.
        for masked_first in [true, false] {
            let (mut parent, _, _) = build(true, false, true);
            let x = 0;
            let and = parent
                .nodes
                .iter()
                .position(|n| {
                    matches!(
                        n,
                        Node::Gate {
                            op: GateOp::And,
                            ..
                        }
                    )
                })
                .unwrap() as NodeId;
            let r = parent.instances[0].inputs[1].1;
            parent.instances.push(Instance {
                id: 1,
                name: "v".into(),
                module: "child".into(),
                role: InstanceRole::PlannedChild,
                inputs: vec![(0, x), (9, r)],
                param_bindings: Vec::new(),
            });
            parent.instances[0].inputs[0].1 = and;
            parent.nodes.push(Node::InstanceOutput {
                instance: 1,
                port: 0,
                width: 2,
            });
            let free = (parent.nodes.len() - 1) as NodeId;
            let masked = parent
                .nodes
                .iter()
                .position(|n| {
                    matches!(
                        n,
                        Node::InstanceOutput {
                            instance: 0,
                            port: 0,
                            ..
                        }
                    )
                })
                .unwrap() as NodeId;
            let by_name: BTreeMap<&str, &Module> = [("child", &child), ("parent", &parent)]
                .into_iter()
                .collect();
            let hierarchy = Hierarchy::new(&by_name);
            let facts = flop_facts_under(&parent, &hierarchy);
            if masked_first {
                assert!(is_constant_under(&parent, masked, &facts, &hierarchy));
                assert!(!is_constant_under(&parent, free, &facts, &hierarchy));
            } else {
                assert!(!is_constant_under(&parent, free, &facts, &hierarchy));
                assert!(is_constant_under(&parent, masked, &facts, &hierarchy));
            }
        }
        for (name, masked, params, parent_reset, (parent_high, child_high), expected) in rows {
            let (mut parent, direct, held) = build(masked, params, parent_reset);
            let mut child = child.clone();
            if parent_high {
                parent.active_high_reset_ports.insert(parent.reset.unwrap());
            }
            if child_high {
                child.active_high_reset_ports.insert(child.reset.unwrap());
            }
            let by_name: BTreeMap<&str, &Module> = [("child", &child), ("parent", &parent)]
                .into_iter()
                .collect();
            let hierarchy = Hierarchy::new(&by_name);
            let facts = flop_facts_under(&parent, &hierarchy);
            assert_eq!(
                is_constant_under(&parent, direct, &facts, &hierarchy),
                expected,
                "{name}: direct"
            );
            assert_eq!(
                is_constant_under(&parent, held, &facts, &hierarchy),
                expected,
                "{name}: a flop under the tie"
            );
            // With no hierarchy, an instance output is unknown as it always was.
            assert!(
                !is_constant(&parent, direct, &flop_facts(&parent)),
                "{name}: alone"
            );
        }
    }

    /// Hand rows for what the generator may not reach often, and the worked case.
    #[test]
    fn known_bits_reads_each_op() {
        use crate::ir::known_bits::{is_constant, known_bits};

        let mut m = Module::default();
        let mut node = |n: Node| {
            m.nodes.push(n);
            (m.nodes.len() - 1) as NodeId
        };
        let input = node(Node::PrimaryInput { port: 0, width: 8 });
        let mask84 = node(Node::Constant {
            width: 8,
            value: 0x84,
        });
        let gate = |op, operands: Vec<NodeId>, width| Node::Gate {
            op,
            operands,
            width,
            deps: crate::ir::DepSet::default(),
        };
        let masked = node(gate(GateOp::And, vec![input, mask84], 8));
        let slice = node(gate(GateOp::Slice { hi: 6, lo: 3 }, vec![masked], 4));
        let reduced = node(gate(GateOp::RedAnd, vec![slice], 1));
        let replicated = node(gate(GateOp::Concat, vec![reduced, reduced, reduced], 3));
        let top_bit = node(gate(GateOp::Slice { hi: 7, lo: 7 }, vec![masked], 1));
        let shifted = node(gate(GateOp::Shl, vec![mask84, input], 8));
        let compare = node(gate(GateOp::Lt, vec![masked, mask84], 1));
        let inverted = node(gate(GateOp::Not, vec![input], 8));
        let complement_and = node(gate(GateOp::And, vec![input, mask84, inverted], 8));
        let complement_or = node(gate(GateOp::Or, vec![input, inverted], 8));
        // Masked by 0x84, so its low chunk 0100 and high chunk 1000 share no set bit.
        let fold_zero = node(gate(
            GateOp::ForFold {
                kind: crate::ir::ForFoldKind::And,
                trip_count: 2,
                chunk_width: 4,
            },
            vec![masked],
            4,
        ));
        let fold_live = node(gate(
            GateOp::ForFold {
                kind: crate::ir::ForFoldKind::Xor,
                trip_count: 2,
                chunk_width: 4,
            },
            vec![input],
            4,
        ));
        let facts = crate::ir::known_bits::no_flop_facts();
        assert!(
            is_constant(&m, slice, &facts),
            "bits 6 to 3 of a value masked by 0x84"
        );
        assert!(
            is_constant(&m, reduced, &facts),
            "a reduction with a known 0"
        );
        assert!(
            is_constant(&m, replicated, &facts),
            "the worked case's replicate"
        );
        assert!(
            !is_constant(&m, masked, &facts),
            "bits 7 and 2 still follow the input"
        );
        assert!(
            !is_constant(&m, top_bit, &facts),
            "bit 7 still follows the input"
        );
        assert!(!is_constant(&m, input, &facts), "an input is never known");
        assert!(
            !is_constant(&m, shifted, &facts),
            "a shift by an unknown amount"
        );
        assert!(
            !is_constant(&m, compare, &facts),
            "masked can equal or be below the mask"
        );
        assert!(is_constant(&m, complement_and, &facts), "x & mask & ~x");
        assert!(is_constant(&m, complement_or, &facts), "x | ~x");
        assert!(
            is_constant(&m, fold_zero, &facts),
            "a for-fold AND with a zero chunk"
        );
        assert!(
            !is_constant(&m, fold_live, &facts),
            "a for-fold XOR of live chunks"
        );
        let mut memo = HashMap::new();
        let shifted_bits = known_bits(&m, shifted, &mut memo);
        assert_eq!(
            shifted_bits.zero, 0b11,
            "0x84's low 2 zeros survive any left shift"
        );
        assert_eq!(shifted_bits.one, 0);
    }

    #[test]
    fn fold_proven_gates_preserves_bounded_output_tables() {
        for width in 2u32..=4 {
            let mut m = Module {
                name: "settled_exact".into(),
                factorization_level: FactorizationLevel::None,
                ..Module::default()
            };
            let a = push_primary(&mut m, 0, width);
            let b = push_primary(&mut m, 1, width);
            let zero = push_constant(&mut m, 1, 0);
            let one = push_constant(&mut m, 1, 1);
            let minimum_shift = push_constant(&mut m, width, width.next_power_of_two().into());
            let shift_amount = push_raw_gate(&mut m, GateOp::Or, vec![b, minimum_shift], width);
            let shifted = push_raw_gate(&mut m, GateOp::Shr, vec![a, shift_amount], width);
            let choose_a = push_raw_gate(&mut m, GateOp::Mux, vec![one, a, b], width);
            let choose_b = push_raw_gate(&mut m, GateOp::Mux, vec![zero, a, b], width);
            let observer = push_raw_gate(&mut m, GateOp::Xor, vec![shifted, choose_a], width);
            push_output(&mut m, 2, "observer", observer);
            push_output(&mut m, 3, "false_arm", choose_b);
            push_output(&mut m, 4, "overshift", shifted);

            let before = checked_output_table(&m);
            assert_eq!(fold_proven_gates(&mut m), 3, "width={width}");
            assert_eq!(m.drives, [(2, observer), (3, b), (4, shifted)]);
            assert!(matches!(
                &m.nodes[observer as usize],
                Node::Gate { operands, .. } if operands == &[shifted, a]
            ));
            assert!(matches!(
                m.nodes[shifted as usize],
                Node::Constant { value: 0, .. }
            ));
            assert_eq!(checked_output_table(&m), before, "width={width}");
        }
    }

    #[test]
    fn equal_literal_mux_cleanup_preserves_values_and_stress_rates() {
        for width in [1, 128] {
            let value = (1u128 << (width - 1)) | 1;
            for rate in [0.0, 0.5, 1.0] {
                let mut m = Module {
                    mux_arm_duplication_rate: rate,
                    ..Module::default()
                };
                let select = push_primary(&mut m, 0, 1);
                let first = push_constant(&mut m, width, value);
                let second = m.nodes.len() as NodeId;
                let outside_width = if width == 1 { 2 } else { 0 };
                m.nodes.push(Node::Constant {
                    width,
                    value: value | outside_width,
                });
                let other = push_constant(&mut m, width, value ^ 1);
                let inner = push_raw_gate(&mut m, GateOp::Mux, vec![select, first, second], width);
                let outer = push_raw_gate(&mut m, GateOp::Mux, vec![select, inner, first], width);
                let mixed = push_raw_gate(&mut m, GateOp::Mux, vec![select, first, other], width);
                push_output(&mut m, 1, "equal", outer);
                push_output(&mut m, 2, "different", mixed);
                let before = checked_output_table(&m);

                let fold = rate == 0.0;
                assert_eq!(fold_equal_literal_muxes(&mut m), if fold { 2 } else { 0 });
                assert_eq!(compact_node_ids(&mut m), if fold { 2 } else { 0 });
                assert_eq!(checked_output_table(&m), before);
                assert_eq!(fold_equal_literal_muxes(&mut m), 0);
            }
        }
    }

    #[test]
    fn fold_proven_gates_revisits_constant_selector_mux_chains() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let bit = push_primary(&mut m, 0, 1);
        let zero1 = push_constant(&mut m, 1, 0);
        let zero5 = push_constant(&mut m, 5, 0);
        let hi = push_constant(&mut m, 5, 0x12);
        let c0d = push_constant(&mut m, 5, 0x0d);
        let c1a = push_constant(&mut m, 5, 0x1a);
        let c5 = push_constant(&mut m, 5, 0x05);
        let c8 = push_constant(&mut m, 5, 0x08);
        let c10 = push_constant(&mut m, 5, 0x0a);
        let c31 = push_constant(&mut m, 5, 0x1f);
        let concat = push_gate(&mut m, GateOp::Concat, vec![bit, bit, bit, bit, bit], 5);
        let dead_sel = push_gate(&mut m, GateOp::Mux, vec![zero1, hi, zero5], 5);
        let masked = push_gate(&mut m, GateOp::And, vec![c0d, concat, dead_sel, c1a], 5);
        let not_bit = push_gate(&mut m, GateOp::Sub, vec![zero1, bit], 1);
        let rhs_const = push_gate(&mut m, GateOp::And, vec![c31, c8, c5], 5);
        let rhs = push_gate(&mut m, GateOp::Mux, vec![not_bit, c10, rhs_const], 5);
        let cmp = push_gate(&mut m, GateOp::Le, vec![masked, rhs], 1);
        m.outputs.push(Port {
            id: 1,
            name: "o_0".into(),
            width: 1,
            dir: Direction::Out,
        });
        m.drives.push((1, cmp));

        let before = checked_output_table(&m);
        assert!(fold_proven_gates(&mut m) > 0);
        assert!(matches!(
            &m.nodes[dead_sel as usize],
            Node::Constant { width: 5, value: 0 }
        ));
        assert!(matches!(
            &m.nodes[masked as usize],
            Node::Constant { width: 5, value: 0 }
        ));
        assert!(matches!(
            &m.nodes[rhs_const as usize],
            Node::Constant { width: 5, value: 0 }
        ));
        assert!(matches!(
            &m.nodes[cmp as usize],
            Node::Constant { width: 1, value: 1 }
        ));
        assert_eq!(checked_output_table(&m), before);
    }

    #[test]
    fn fold_proven_gates_revisits_overshift_compare_chain() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let wide = push_primary(&mut m, 0, 9);
        let slice = push_gate(&mut m, GateOp::Slice { hi: 3, lo: 0 }, vec![wide], 4);
        let variable = push_primary(&mut m, 1, 8);
        let sel = push_primary(&mut m, 2, 1);
        let c7b = push_constant(&mut m, 8, 0x7b);
        let cde = push_constant(&mut m, 8, 0xde);
        let c80 = push_constant(&mut m, 8, 0x80);
        let shift_amt = push_gate(&mut m, GateOp::Or, vec![variable, c7b, cde, c80], 8);
        let shifted = push_gate(&mut m, GateOp::Shr, vec![slice, shift_amt], 4);
        let maybe_slice = push_gate(&mut m, GateOp::Mux, vec![sel, slice, shifted], 4);
        let masked = push_gate(&mut m, GateOp::And, vec![shifted, maybe_slice], 4);
        let cmp = push_gate(&mut m, GateOp::Lt, vec![slice, masked], 1);
        m.outputs.push(Port {
            id: 3,
            name: "o_0".into(),
            width: 1,
            dir: Direction::Out,
        });
        m.drives.push((3, cmp));

        assert!(fold_proven_gates(&mut m) > 0);
        assert!(matches!(
            &m.nodes[shift_amt as usize],
            Node::Constant {
                width: 8,
                value: 0xff
            }
        ));
        assert!(matches!(
            &m.nodes[cmp as usize],
            Node::Constant { width: 1, value: 0 }
        ));
    }

    /// `SIGNOFF-AUTOMATION-EXPANSION.4d`, the shape Yosys reported as always constant: a shift
    /// amount summing masked values and a constant. The `Or` of two masked values cannot exceed
    /// their covering mask, so the sum cannot wrap, and the constant term is a lower bound above
    /// the source's width. With `Or` read as all-ones the `Add` looked as if it might wrap.
    #[test]
    fn fold_proven_gates_proves_overshift_through_an_or_of_masked_terms() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        // Separate wide inputs, so no exhaustive small-support proof can answer this and the
        // interval bounds have to.
        let source = push_primary(&mut m, 0, 6);
        let first = push_primary(&mut m, 1, 32);
        let second = push_primary(&mut m, 2, 32);
        let third = push_primary(&mut m, 3, 32);
        let low = push_constant(&mut m, 32, 0x0f);
        let high = push_constant(&mut m, 32, 0x4b);
        let masked_first = push_gate(&mut m, GateOp::And, vec![first, low], 32);
        let masked_second = push_gate(&mut m, GateOp::And, vec![second, low], 32);
        let masked_third = push_gate(&mut m, GateOp::And, vec![third, high], 32);
        let or = push_gate(&mut m, GateOp::Or, vec![masked_second, masked_third], 32);
        let c31 = push_constant(&mut m, 32, 0x1f);
        let amount = push_gate(&mut m, GateOp::Add, vec![masked_first, or, c31], 32);
        let shr = push_gate(&mut m, GateOp::Shr, vec![source, amount], 6);
        m.outputs.push(Port {
            id: 4,
            name: "o_0".into(),
            width: 6,
            dir: Direction::Out,
        });
        m.drives.push((4, shr));

        assert!(fold_proven_gates(&mut m) > 0);
        assert!(
            matches!(
                &m.nodes[shr as usize],
                Node::Constant { width: 6, value: 0 }
            ),
            "a shift by at least 31 of a 6-bit source is 0, as Yosys says"
        );
    }

    /// The exact shape from the module Yosys warned on: a term that is provably zero through a
    /// replicated `And`, an `Or` of masked replicated bits, and a constant. The zero term sends the
    /// walk through `exact_gate_value`, which shares the bounds memo, so this also proves the
    /// tighter `Or` bound survives that path rather than being cached over.
    #[test]
    fn fold_proven_gates_proves_overshift_past_a_zero_term_and_masked_replicas() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let source = push_primary(&mut m, 0, 17);
        let wide = push_primary(&mut m, 1, 32);
        let bit_a = push_primary(&mut m, 2, 1);
        let bit_b = push_primary(&mut m, 3, 1);
        let bit_c = push_primary(&mut m, 4, 1);
        let free = push_gate(&mut m, GateOp::Slice { hi: 7, lo: 0 }, vec![wide], 8);

        let zero_bit = push_constant(&mut m, 1, 0);
        let one_bit = push_constant(&mut m, 1, 1);
        let dead = push_gate(&mut m, GateOp::And, vec![zero_bit, bit_a], 1);
        let still_dead = push_gate(&mut m, GateOp::And, vec![dead, one_bit], 1);
        let replicated_dead = push_gate(&mut m, GateOp::Concat, vec![still_dead; 8], 8);
        let zero_term = push_gate(&mut m, GateOp::And, vec![replicated_dead, free], 8);

        let m1 = push_constant(&mut m, 8, 0x4e);
        let m2 = push_constant(&mut m, 8, 0x4b);
        let rep_b = push_gate(&mut m, GateOp::Concat, vec![bit_b; 8], 8);
        let rep_c = push_gate(&mut m, GateOp::Concat, vec![bit_c; 8], 8);
        let masked_b = push_gate(&mut m, GateOp::And, vec![rep_b, m1], 8);
        let masked_c = push_gate(&mut m, GateOp::And, vec![rep_c, m2], 8);
        let or = push_gate(&mut m, GateOp::Or, vec![masked_b, masked_c], 8);

        let c31 = push_constant(&mut m, 8, 0x1f);
        let amount = push_gate(&mut m, GateOp::Add, vec![zero_term, or, c31], 8);
        let shr = push_gate(&mut m, GateOp::Shr, vec![source, amount], 17);
        m.outputs.push(Port {
            id: 5,
            name: "o_0".into(),
            width: 17,
            dir: Direction::Out,
        });
        m.drives.push((5, shr));

        fold_proven_gates(&mut m);
        assert!(
            matches!(
                &m.nodes[shr as usize],
                Node::Constant {
                    width: 17,
                    value: 0
                }
            ),
            "a shift by at least 31 of a 17-bit source is 0, as Yosys reports for this shape"
        );
    }

    /// The tighter `Or` bound must not prove what is not so. Here a mask reaches the top bit, so
    /// the sum really can wrap and the shift really can read the source.
    #[test]
    fn fold_proven_gates_keeps_a_shift_whose_or_can_wrap_its_amount() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let source = push_primary(&mut m, 0, 6);
        let first = push_primary(&mut m, 1, 8);
        let second = push_primary(&mut m, 2, 8);
        let high = push_constant(&mut m, 8, 0xf0);
        let low = push_constant(&mut m, 8, 0x0f);
        let masked_first = push_gate(&mut m, GateOp::And, vec![first, high], 8);
        let masked_second = push_gate(&mut m, GateOp::And, vec![second, low], 8);
        let or = push_gate(&mut m, GateOp::Or, vec![masked_first, masked_second], 8);
        let c31 = push_constant(&mut m, 8, 0x1f);
        let amount = push_gate(&mut m, GateOp::Add, vec![or, c31], 8);
        let shr = push_gate(&mut m, GateOp::Shr, vec![source, amount], 6);
        m.outputs.push(Port {
            id: 3,
            name: "o_0".into(),
            width: 6,
            dir: Direction::Out,
        });
        m.drives.push((3, shr));

        fold_proven_gates(&mut m);
        assert!(
            matches!(&m.nodes[shr as usize], Node::Gate { .. }),
            "`or + 31` wraps when `or` is 0xe1 or above, so this shift is not constant"
        );
    }

    #[test]
    fn fold_proven_gates_keeps_shifts_with_wrapping_u128_amounts() {
        for op in [GateOp::Add, GateOp::Mul] {
            let mut m = Module {
                name: "wide_arithmetic_shift".into(),
                max_ast_instances: 1,
                factorization_level: FactorizationLevel::None,
                ..Module::default()
            };
            let source = push_primary(&mut m, 0, 6);
            let left = push_primary(&mut m, 1, 128);
            let right = push_primary(&mut m, 2, 128);
            let top_bit = push_constant(&mut m, 128, 1 << 127);
            let left = push_gate(&mut m, GateOp::Or, vec![left, top_bit], 128);
            let right = push_gate(&mut m, GateOp::Or, vec![right, top_bit], 128);
            let amount = push_gate(&mut m, op, vec![left, right], 128);
            let shift = push_gate(&mut m, GateOp::Shr, vec![source, amount], 6);
            m.outputs.push(Port {
                id: 3,
                name: "o_0".into(),
                width: 6,
                dir: Direction::Out,
            });
            m.drives.push((3, shift));
            validate(&m).unwrap();

            fold_proven_gates(&mut m);

            // With both wide inputs zero, either operation wraps to zero and the
            // output still reads the source.
            assert!(
                matches!(
                    &m.nodes[shift as usize],
                    Node::Gate { op: GateOp::Shr, operands, .. }
                        if operands == &[source, amount]
                ),
                "the shift amount can wrap through {op:?}"
            );
            validate(&m).unwrap();
        }
    }

    #[test]
    fn fold_proven_gates_covers_xor_without_losing_its_constant_operand() {
        for constant in [0, 0x8000_0000] {
            let mut m = Module {
                max_ast_instances: 1,
                factorization_level: FactorizationLevel::None,
                ..Module::default()
            };
            let source = push_primary(&mut m, 0, 6);
            let left = push_primary(&mut m, 1, 32);
            let right = push_primary(&mut m, 2, 32);
            let left_mask = push_constant(&mut m, 32, 0x7fff_ffff);
            let right_mask = push_constant(&mut m, 32, 0x03);
            let left = push_gate(&mut m, GateOp::And, vec![left, left_mask], 32);
            let right = push_gate(&mut m, GateOp::And, vec![right, right_mask], 32);
            let parity = push_constant(&mut m, 32, constant);
            let xor = push_gate(&mut m, GateOp::Xor, vec![left, right, parity], 32);
            let addend = push_constant(&mut m, 32, 31);
            let amount = push_gate(&mut m, GateOp::Add, vec![xor, addend], 32);
            let shift = push_gate(&mut m, GateOp::Shr, vec![source, amount], 6);
            m.outputs.push(Port {
                id: 3,
                name: "o_0".into(),
                width: 6,
                dir: Direction::Out,
            });
            m.drives.push((3, shift));

            fold_proven_gates(&mut m);

            // The high constant allows XOR to reach 0xffff_ffe1, where adding 31 wraps.
            assert!(
                matches!(
                    (constant, &m.nodes[shift as usize]),
                    (0, Node::Constant { width: 6, value: 0 })
                        | (
                            0x8000_0000,
                            Node::Gate {
                                op: GateOp::Shr,
                                ..
                            }
                        )
                ),
                "constant XOR operand {constant:#x}"
            );
        }
    }

    #[test]
    fn fold_proven_gates_revisits_dynamic_overshift_through_wide_slice() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let wide = push_primary(&mut m, 0, 9);
        let slice = push_gate(&mut m, GateOp::Slice { hi: 7, lo: 0 }, vec![wide], 8);
        let c26 = push_constant(&mut m, 8, 0x26);
        let ceb = push_constant(&mut m, 8, 0xeb);
        let or = push_gate(&mut m, GateOp::Or, vec![slice, c26, slice, ceb], 8);
        let one = push_constant(&mut m, 1, 1);
        let shl = push_gate(&mut m, GateOp::Shl, vec![or, one], 8);
        let five = push_constant(&mut m, 8, 5);
        let rhs = push_gate(&mut m, GateOp::Sub, vec![shl, five], 8);
        let shr = push_gate(&mut m, GateOp::Shr, vec![shl, rhs], 8);
        let sink = push_gate(&mut m, GateOp::Add, vec![shr, five], 8);
        m.outputs.push(Port {
            id: 1,
            name: "o_0".into(),
            width: 8,
            dir: Direction::Out,
        });
        m.drives.push((1, sink));

        assert!(fold_proven_gates(&mut m) > 0);
        assert!(matches!(
            &m.nodes[shr as usize],
            Node::Constant { width: 8, value: 0 }
        ));
        assert!(matches!(
            &m.nodes[sink as usize],
            Node::Constant { width: 8, value: 5 }
        ));
    }

    #[test]
    fn fold_proven_gates_keeps_high_bits_of_wide_shifts() {
        let mut m = Module::default();
        let one = push_constant(&mut m, 256, 1);
        let amount = push_constant(&mut m, 8, 128);
        let shifted = push_gate(&mut m, GateOp::Shl, vec![one, amount], 256);
        let high_bit = push_gate(&mut m, GateOp::Slice { hi: 128, lo: 128 }, vec![shifted], 1);
        let unshifted = push_gate(&mut m, GateOp::Shr, vec![shifted, amount], 256);

        assert_eq!(fold_proven_gates(&mut m), 0);
        for id in [shifted, high_bit, unshifted] {
            assert!(matches!(m.nodes[id as usize], Node::Gate { .. }));
        }
    }

    #[test]
    fn bounded_cleanup_uses_live_input_bits_without_losing_a_high_slice() {
        let mut m = Module {
            max_ast_instances: u32::MAX,
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let data = push_primary(&mut m, 0, 29);
        let low = push_raw_gate(&mut m, GateOp::Slice { hi: 3, lo: 0 }, vec![data], 4);
        let not_low = push_raw_gate(&mut m, GateOp::Not, vec![low], 4);
        let zero = push_raw_gate(&mut m, GateOp::And, vec![low, not_low], 4);
        let zero_bit = push_raw_gate(&mut m, GateOp::RedOr, vec![zero], 1);
        let high = push_raw_gate(&mut m, GateOp::Slice { hi: 28, lo: 28 }, vec![data], 1);
        let out = push_raw_gate(&mut m, GateOp::Or, vec![zero_bit, high], 1);
        m.outputs.push(Port {
            id: 1,
            name: "o_0".into(),
            width: 1,
            dir: Direction::Out,
        });
        m.drives.push((1, out));
        crate::ir::validate::validate(&m).unwrap();

        fold_proven_gates(&mut m);

        crate::ir::validate::validate(&m).unwrap();
        assert!(matches!(
            m.nodes[zero as usize],
            Node::Constant { width: 4, value: 0 }
        ));
        assert!(matches!(
            m.nodes[out as usize],
            Node::Gate { op: GateOp::Or, .. }
        ));
        assert_eq!(m.nodes[data as usize].width(), 29);
    }

    #[test]
    fn cleanup_exact_proof_skips_four_endpoint_cones() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let a = push_primary(&mut m, 0, 1);
        let b = push_primary(&mut m, 1, 1);
        let c = push_primary(&mut m, 2, 1);
        let d = push_primary(&mut m, 3, 1);
        let concat = push_gate(&mut m, GateOp::Concat, vec![a, b, c, d], 4);

        let mut endpoint_memo = std::collections::HashMap::new();
        assert!(
            cleanup_exact_assignments(&m, concat, &mut endpoint_memo).is_none(),
            "post-construction exact cleanup must skip cones with more than three canonical leaf endpoints"
        );
    }

    #[test]
    fn cleanup_exact_proof_accepts_tiny_twelve_bit_three_endpoint_cones() {
        let mut m = Module {
            max_ast_instances: u32::MAX,
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let a = push_primary(&mut m, 0, 4);
        let b = push_primary(&mut m, 1, 4);
        let c = push_primary(&mut m, 2, 4);
        let xor = push_raw_gate(&mut m, GateOp::Xor, vec![a, b, c], 4);
        let root = push_raw_gate(&mut m, GateOp::RedOr, vec![xor], 1);

        let mut endpoint_memo = std::collections::HashMap::new();
        assert!(
            cleanup_exact_assignments(&m, root, &mut endpoint_memo).is_some(),
            "tiny cleanup proofs may use up to twelve support bits across three endpoints"
        );
    }

    #[test]
    fn cleanup_exact_proof_skips_large_low_support_cones() {
        let mut m = Module {
            max_ast_instances: u32::MAX,
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let x = push_primary(&mut m, 0, 1);
        let y = push_primary(&mut m, 1, 1);
        let mut root = x;
        for _ in 0..(MAX_CLEANUP_SEMANTIC_CONE_NODES + 8) {
            root = push_raw_gate(&mut m, GateOp::Xor, vec![root, y], 1);
        }

        let mut endpoint_memo = std::collections::HashMap::new();
        assert!(
            cleanup_exact_assignments(&m, root, &mut endpoint_memo).is_none(),
            "post-construction exact cleanup must skip large cones even when the endpoint support stays tiny"
        );
    }

    #[test]
    fn cleanup_exact_proof_skips_twelve_bit_cones_over_work_budget() {
        let mut m = Module {
            max_ast_instances: u32::MAX,
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let a = push_primary(&mut m, 0, 4);
        let b = push_primary(&mut m, 1, 4);
        let c = push_primary(&mut m, 2, 4);
        let mut root = push_raw_gate(&mut m, GateOp::Xor, vec![a, b, c], 4);
        let max_twelve_bit_nodes =
            MAX_CLEANUP_SEMANTIC_WORK_UNITS / (1usize << MAX_SEMANTIC_SUPPORT_BITS);
        while m.nodes.len() <= max_twelve_bit_nodes {
            root = push_raw_gate(&mut m, GateOp::Xor, vec![root, a], 4);
        }
        root = push_raw_gate(&mut m, GateOp::RedOr, vec![root], 1);

        let mut endpoint_memo = std::collections::HashMap::new();
        assert!(
            cleanup_exact_assignments(&m, root, &mut endpoint_memo).is_none(),
            "cleanup proofs keep the tighter old 10-bit work envelope"
        );
    }

    #[test]
    fn fold_proven_gates_revisits_large_endpoint_unsigned_compare() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let lhs = push_primary(&mut m, 0, 2);
        let a = push_primary(&mut m, 1, 1);
        let b = push_primary(&mut m, 2, 1);
        let c = push_primary(&mut m, 3, 1);
        let d = push_primary(&mut m, 4, 1);
        let zero1 = push_constant(&mut m, 1, 0);
        let zero2 = push_constant(&mut m, 2, 0);
        let dead_sel = push_gate(&mut m, GateOp::And, vec![zero1, a, b, c, d], 1);
        let true_arm = push_gate(&mut m, GateOp::Concat, vec![a, b], 2);
        let rhs = push_gate(&mut m, GateOp::Mux, vec![dead_sel, true_arm, zero2], 2);
        let ge = push_gate(&mut m, GateOp::Ge, vec![lhs, rhs], 1);

        let mut endpoint_memo = std::collections::HashMap::new();
        assert!(
            cleanup_exact_assignments(&m, ge, &mut endpoint_memo).is_none(),
            "the general cleanup exact prover should skip this large-endpoint compare"
        );

        assert!(fold_proven_gates(&mut m) > 0);
        assert!(matches!(
            &m.nodes[ge as usize],
            Node::Constant { width: 1, value: 1 }
        ));
    }

    #[test]
    fn fold_proven_gates_revisits_large_endpoint_overshift_shift() {
        let mut m = Module {
            max_ast_instances: 1,
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let a = push_primary(&mut m, 0, 1);
        let b = push_primary(&mut m, 1, 1);
        let c = push_primary(&mut m, 2, 1);
        let d = push_primary(&mut m, 3, 1);
        let eight = push_constant(&mut m, 4, 8);
        let one = push_constant(&mut m, 2, 1);
        let rhs = push_gate(&mut m, GateOp::Concat, vec![a, b, c, d], 4);
        let rhs_masked = push_gate(&mut m, GateOp::Or, vec![rhs, eight], 4);
        let shr = push_gate(&mut m, GateOp::Shr, vec![one, rhs_masked], 2);

        let mut endpoint_memo = std::collections::HashMap::new();
        assert!(
            cleanup_exact_assignments(&m, shr, &mut endpoint_memo).is_none(),
            "the general cleanup exact prover should skip this large-endpoint shift"
        );

        assert!(fold_proven_gates(&mut m) > 0);
        assert!(matches!(
            &m.nodes[shr as usize],
            Node::Constant { width: 2, value: 0 }
        ));
    }

    #[test]
    fn post_reset_overshift_proof_checks_the_register_update() {
        let mut m = Module {
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let value = push_primary(&mut m, 0, 2);
        let input = push_primary(&mut m, 1, 8);
        let mask = push_constant(&mut m, 8, 127);
        let bounded_update = push_gate(&mut m, GateOp::And, vec![input, mask], 8);
        let q = m.nodes.len() as NodeId;
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 });
        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(bounded_update),
            q,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::QFeedback,
            mux: FlopMux::None,
        });
        let addend = push_constant(&mut m, 8, 79);
        let amount = push_gate(&mut m, GateOp::Add, vec![q, addend], 8);
        let shift = push_gate(&mut m, GateOp::Shr, vec![value, amount], 2);

        assert_eq!(fold_proven_gates(&mut m), 0);

        let mut wrapping_update = m.clone();
        wrapping_update.flops[0].d = Some(input);
        let facts = super::super::known_bits::flop_facts(&wrapping_update);
        assert_eq!(fold_post_reset_overshifts(&mut wrapping_update, &facts), 0);

        let mut resetless = m.clone();
        resetless.flops[0].reset_kind = ResetKind::None;
        let facts = super::super::known_bits::flop_facts(&resetless);
        assert_eq!(fold_post_reset_overshifts(&mut resetless, &facts), 0);

        let facts = super::super::known_bits::flop_facts(&m);
        assert_eq!(fold_post_reset_overshifts(&mut m, &facts), 1);
        assert!(matches!(
            m.nodes[shift as usize],
            Node::Constant { width: 2, value: 0 }
        ));
    }

    #[test]
    fn shift_bounds_use_the_default_for_an_out_of_range_case_selector() {
        let mut m = Module {
            factorization_level: FactorizationLevel::None,
            ..Module::default()
        };
        let on_first = push_primary(&mut m, 0, 32);
        let on_second = push_primary(&mut m, 1, 32);
        let selector = push_constant(&mut m, usize::BITS, usize::MAX as u128);
        let amount = push_gate(
            &mut m,
            GateOp::CaseMux,
            vec![selector, on_first, on_second],
            32,
        );
        let shift = push_gate(&mut m, GateOp::Shr, vec![on_first, amount], 32);

        validate(&m).expect("an out-of-range selector takes the default arm");
        let mut bounds = HashMap::new();
        assert_eq!(
            crate::gen::cone::shift_amount_lower_bound(&m, amount, &mut bounds),
            0
        );
        fold_proven_gates(&mut m);
        assert!(matches!(
            m.nodes[shift as usize],
            Node::Gate {
                op: GateOp::Shr,
                ..
            }
        ));
    }

    fn count_orphan_gates(m: &Module) -> usize {
        let n = m.nodes.len();
        let mut used = vec![false; n];
        for node in &m.nodes {
            if let Node::Gate { operands, .. } = node {
                for &op in operands {
                    used[op as usize] = true;
                }
            }
        }
        for flop in &m.flops {
            if let Some(d) = flop.d {
                used[d as usize] = true;
            }
            used[flop.q as usize] = true;
            match &flop.mux {
                FlopMux::None => {}
                FlopMux::OneHot(arms) => {
                    for arm in arms {
                        used[arm.data as usize] = true;
                        used[arm.sel as usize] = true;
                    }
                }
                FlopMux::Encoded { sel, data } => {
                    used[*sel as usize] = true;
                    for d in data {
                        used[*d as usize] = true;
                    }
                }
            }
        }
        for (_, root) in &m.drives {
            used[*root as usize] = true;
        }
        m.nodes
            .iter()
            .enumerate()
            .filter(|(i, n)| matches!(n, Node::Gate { .. }) && !used[*i])
            .count()
    }

    fn add_control_port(m: &mut Module, name: &str) -> PortId {
        let id = m
            .inputs
            .iter()
            .chain(m.outputs.iter())
            .map(|p| p.id)
            .max()
            .map(|id| id + 1)
            .unwrap_or(0);
        m.inputs.push(Port {
            id,
            name: name.into(),
            width: 1,
            dir: Direction::In,
        });
        id
    }

    fn attach_implicit_clock_domain(m: &mut Module) {
        m.clock = Some(add_control_port(m, "clk"));
        m.reset = Some(add_control_port(m, "rst_n"));
    }

    fn attach_two_clock_domains(m: &mut Module) {
        if m.clock.is_none() {
            attach_implicit_clock_domain(m);
        }
        let clk_b = add_control_port(m, "clk_b");
        let rst_n_b = add_control_port(m, "rst_n_b");
        m.clock_domains.push(ClockDomain {
            clk: m.clock.unwrap(),
            rst_n: m.reset.unwrap(),
            name: "a".to_string(),
        });
        m.clock_domains.push(ClockDomain {
            clk: clk_b,
            rst_n: rst_n_b,
            name: "b".to_string(),
        });
    }

    fn exact_signature_flop_fixture(
        identity_mode: IdentityMode,
        factorization_level: FactorizationLevel,
        reset0: u128,
        reset1: u128,
    ) -> Module {
        let mut m = Module {
            name: "f".into(),
            identity_mode,
            factorization_level,
            ..Module::default()
        };
        m.inputs.push(Port {
            id: 0,
            name: "a".into(),
            width: 8,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 1,
            name: "y".into(),
            width: 8,
            dir: Direction::Out,
        });

        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 1
        m.nodes.push(Node::FlopQ { flop: 1, width: 8 }); // 2
        m.nodes.push(Node::Gate {
            op: GateOp::Add,
            operands: vec![1, 2],
            width: 8,
            deps: DepSet::union(&[&DepSet::from_flop_virtual(0), &DepSet::from_flop_virtual(1)]),
        }); // 3
        m.drives.push((1, 3));

        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(0),
            q: 1,
            reset_val: reset0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.flops.push(Flop {
            id: 1,
            width: 8,
            d: Some(0),
            q: 2,
            reset_val: reset1,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::QFeedback,
            mux: FlopMux::OneHot(vec![]),
        });

        attach_implicit_clock_domain(&mut m);
        rebuild_instance_tables(&mut m);
        m
    }

    fn self_feedback_flop_fixture() -> Module {
        let mut m = Module {
            name: "self_feedback".into(),
            identity_mode: IdentityMode::NodeId,
            factorization_level: FactorizationLevel::Cse,
            ..Module::default()
        };
        m.outputs.push(Port {
            id: 0,
            name: "y".into(),
            width: 8,
            dir: Direction::Out,
        });

        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 0
        m.nodes.push(Node::FlopQ { flop: 1, width: 8 }); // 1
        m.nodes.push(Node::Constant { width: 8, value: 1 }); // 2
        m.nodes.push(Node::Gate {
            op: GateOp::Add,
            operands: vec![0, 2],
            width: 8,
            deps: DepSet::from_flop_virtual(0),
        }); // 3
        m.nodes.push(Node::Gate {
            op: GateOp::Add,
            operands: vec![1, 2],
            width: 8,
            deps: DepSet::from_flop_virtual(1),
        }); // 4
        m.nodes.push(Node::Gate {
            op: GateOp::Add,
            operands: vec![0, 1],
            width: 8,
            deps: DepSet::union(&[&DepSet::from_flop_virtual(0), &DepSet::from_flop_virtual(1)]),
        }); // 5
        m.drives.push((0, 5));

        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(3),
            q: 0,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.flops.push(Flop {
            id: 1,
            width: 8,
            d: Some(4),
            q: 1,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::QFeedback,
            mux: FlopMux::OneHot(vec![]),
        });

        rebuild_instance_tables(&mut m);
        m
    }

    /// Two equal-reset flops whose D-cones are each other's `Q`
    /// (`D_f = Q_g`, `D_g = Q_f`). Both `Q`s are observed by an output.
    /// This is the mutually-recursive-register class the exact pass cannot
    /// prove but bounded bisimulation can. Built with the bisimulation knob
    /// enabled under node-id / e-graph; tests toggle the gating fields.
    fn mutual_swap_flop_fixture(reset_kind: ResetKind, reset_val: u128) -> Module {
        let mut m = Module {
            name: "mutual_swap".into(),
            identity_mode: IdentityMode::NodeId,
            factorization_level: FactorizationLevel::EGraph,
            bisimulation_flop_merge: true,
            ..Module::default()
        };
        m.outputs.push(Port {
            id: 0,
            name: "y0".into(),
            width: 8,
            dir: Direction::Out,
        });
        m.outputs.push(Port {
            id: 1,
            name: "y1".into(),
            width: 8,
            dir: Direction::Out,
        });
        // Real clock/reset ports so the merged self-hold register emits a
        // proper `always_ff` block (downstream-clean smoke evidence).
        m.inputs.push(Port {
            id: 2,
            name: "clk".into(),
            width: 1,
            dir: Direction::In,
        });
        m.inputs.push(Port {
            id: 3,
            name: "rst_n".into(),
            width: 1,
            dir: Direction::In,
        });
        m.clock = Some(2);
        m.reset = Some(3);

        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 0 = Q_f
        m.nodes.push(Node::FlopQ { flop: 1, width: 8 }); // 1 = Q_g
        m.drives.push((0, 0)); // y0 observes Q_f
        m.drives.push((1, 1)); // y1 observes Q_g

        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(1), // D_f = Q_g
            q: 0,
            reset_val,
            reset_kind,
            enable: None,
            kind: FlopKind::QFeedback,
            mux: FlopMux::None,
        });
        m.flops.push(Flop {
            id: 1,
            width: 8,
            d: Some(0), // D_g = Q_f
            q: 1,
            reset_val,
            reset_kind,
            enable: None,
            kind: FlopKind::QFeedback,
            mux: FlopMux::None,
        });

        rebuild_instance_tables(&mut m);
        m
    }

    /// Two equal-reset flops with genuinely different transitions:
    /// `D_f = Q_g` but `D_g = a` (a primary input). No state correspondence
    /// makes them bisimilar, so refinement must split them.
    fn non_bisimilar_flop_fixture() -> Module {
        let mut m = Module {
            name: "non_bisim".into(),
            identity_mode: IdentityMode::NodeId,
            factorization_level: FactorizationLevel::EGraph,
            bisimulation_flop_merge: true,
            ..Module::default()
        };
        m.inputs.push(Port {
            id: 0,
            name: "a".into(),
            width: 8,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 1,
            name: "y0".into(),
            width: 8,
            dir: Direction::Out,
        });
        m.outputs.push(Port {
            id: 2,
            name: "y1".into(),
            width: 8,
            dir: Direction::Out,
        });

        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0 = a
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 1 = Q_f
        m.nodes.push(Node::FlopQ { flop: 1, width: 8 }); // 2 = Q_g
        m.drives.push((1, 1)); // y0 observes Q_f
        m.drives.push((2, 2)); // y1 observes Q_g

        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(2), // D_f = Q_g
            q: 1,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::QFeedback,
            mux: FlopMux::None,
        });
        m.flops.push(Flop {
            id: 1,
            width: 8,
            d: Some(0), // D_g = a (primary input)
            q: 2,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });

        rebuild_instance_tables(&mut m);
        m
    }

    fn self_hold_flop_fixture(
        width0: u32,
        width1: u32,
        reset0: u128,
        reset1: u128,
        reset_kind: ResetKind,
    ) -> Module {
        let mut m = Module {
            name: "self_hold".into(),
            identity_mode: IdentityMode::NodeId,
            factorization_level: FactorizationLevel::Cse,
            ..Module::default()
        };
        m.outputs.push(Port {
            id: 0,
            name: "y0".into(),
            width: width0,
            dir: Direction::Out,
        });
        m.outputs.push(Port {
            id: 1,
            name: "y1".into(),
            width: width1,
            dir: Direction::Out,
        });

        m.nodes.push(Node::FlopQ {
            flop: 0,
            width: width0,
        }); // 0
        m.nodes.push(Node::FlopQ {
            flop: 1,
            width: width1,
        }); // 1
        m.drives.push((0, 0));
        m.drives.push((1, 1));

        m.flops.push(Flop {
            id: 0,
            width: width0,
            d: Some(0),
            q: 0,
            reset_val: reset0,
            reset_kind,
            enable: None,
            kind: FlopKind::QFeedback,
            mux: FlopMux::None,
        });
        m.flops.push(Flop {
            id: 1,
            width: width1,
            d: Some(1),
            q: 1,
            reset_val: reset1,
            reset_kind,
            enable: None,
            kind: FlopKind::QFeedback,
            mux: FlopMux::None,
        });

        attach_implicit_clock_domain(&mut m);
        rebuild_instance_tables(&mut m);
        m
    }

    fn non_self_duplicate_d_fixture() -> Module {
        let mut m = Module {
            name: "non_self_duplicate_d".into(),
            identity_mode: IdentityMode::NodeId,
            factorization_level: FactorizationLevel::Cse,
            ..Module::default()
        };
        m.inputs.push(Port {
            id: 0,
            name: "a".into(),
            width: 8,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 1,
            name: "y".into(),
            width: 8,
            dir: Direction::Out,
        });

        m.nodes.push(Node::PrimaryInput { port: 0, width: 8 }); // 0
        m.nodes.push(Node::Constant { width: 8, value: 1 }); // 1
        m.nodes.push(Node::FlopQ { flop: 0, width: 8 }); // 2
        m.nodes.push(Node::FlopQ { flop: 1, width: 8 }); // 3
        m.nodes.push(Node::Gate {
            op: GateOp::Add,
            operands: vec![0, 1],
            width: 8,
            deps: DepSet::from_port(0),
        }); // 4
        m.nodes.push(Node::Gate {
            op: GateOp::Add,
            operands: vec![0, 1],
            width: 8,
            deps: DepSet::from_port(0),
        }); // 5
        m.nodes.push(Node::Gate {
            op: GateOp::Add,
            operands: vec![2, 3],
            width: 8,
            deps: DepSet::union(&[&DepSet::from_flop_virtual(0), &DepSet::from_flop_virtual(1)]),
        }); // 6
        m.drives.push((1, 6));

        m.flops.push(Flop {
            id: 0,
            width: 8,
            d: Some(4),
            q: 2,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.flops.push(Flop {
            id: 1,
            width: 8,
            d: Some(5),
            q: 3,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });

        attach_implicit_clock_domain(&mut m);
        rebuild_instance_tables(&mut m);
        m
    }

    fn duplicate_fsm_fixture(
        identity_mode: IdentityMode,
        factorization_level: FactorizationLevel,
        distinct_selector: bool,
    ) -> Module {
        let mut m = Module {
            name: "duplicate_fsm".into(),
            identity_mode,
            factorization_level,
            ..Module::default()
        };
        m.inputs.push(Port {
            id: 0,
            name: "sel0".into(),
            width: 1,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 1,
            name: "y".into(),
            width: 8,
            dir: Direction::Out,
        });

        m.nodes.push(Node::PrimaryInput { port: 0, width: 1 }); // 0 sel0
        let sel1 = if distinct_selector {
            m.inputs.push(Port {
                id: 2,
                name: "sel1".into(),
                width: 1,
                dir: Direction::In,
            });
            m.nodes.push(Node::PrimaryInput { port: 2, width: 1 }); // 1 sel1
            1
        } else {
            0
        };
        let fsm0_out = m.nodes.len() as NodeId;
        m.nodes.push(Node::FsmOut { fsm: 0, width: 8 });
        let fsm1_out = m.nodes.len() as NodeId;
        m.nodes.push(Node::FsmOut { fsm: 1, width: 8 });
        m.nodes.push(Node::Gate {
            op: GateOp::Or,
            operands: vec![fsm0_out, fsm1_out],
            width: 8,
            deps: DepSet::union(&[&DepSet::from_fsm_virtual(0), &DepSet::from_fsm_virtual(1)]),
        });
        m.drives.push((1, m.nodes.len() as NodeId - 1));

        let transitions = vec![vec![0, 1], vec![1, 0]];
        let outputs = vec![3, 7];
        m.fsms.push(crate::ir::Fsm {
            id: 0,
            num_states: 2,
            encoding: crate::ir::FsmEncoding::Binary,
            sel: 0,
            sel_width: 1,
            transitions: transitions.clone(),
            outputs: outputs.clone(),
            out_width: 8,
            mealy_outputs: None,
        });
        m.fsms.push(crate::ir::Fsm {
            id: 1,
            num_states: 2,
            encoding: crate::ir::FsmEncoding::Binary,
            sel: sel1,
            sel_width: 1,
            transitions,
            outputs,
            out_width: 8,
            mealy_outputs: None,
        });

        rebuild_instance_tables(&mut m);
        m
    }

    fn semantic_equivalent_d_fixture() -> Module {
        let mut m = Module {
            name: "semantic_equivalent_d".into(),
            identity_mode: IdentityMode::NodeId,
            factorization_level: FactorizationLevel::Cse,
            ..Module::default()
        };
        m.inputs.push(Port {
            id: 0,
            name: "a".into(),
            width: 1,
            dir: Direction::In,
        });
        m.inputs.push(Port {
            id: 1,
            name: "b".into(),
            width: 1,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 2,
            name: "y".into(),
            width: 1,
            dir: Direction::Out,
        });

        m.nodes.push(Node::PrimaryInput { port: 0, width: 1 }); // 0 a
        m.nodes.push(Node::PrimaryInput { port: 1, width: 1 }); // 1 b
        m.nodes.push(Node::FlopQ { flop: 0, width: 1 }); // 2
        m.nodes.push(Node::FlopQ { flop: 1, width: 1 }); // 3
        m.nodes.push(Node::Gate {
            op: GateOp::Not,
            operands: vec![1],
            width: 1,
            deps: DepSet::from_port(1),
        }); // 4 !b
        m.nodes.push(Node::Gate {
            op: GateOp::And,
            operands: vec![0, 1],
            width: 1,
            deps: DepSet::union(&[&DepSet::from_port(0), &DepSet::from_port(1)]),
        }); // 5 a&b
        m.nodes.push(Node::Gate {
            op: GateOp::And,
            operands: vec![0, 4],
            width: 1,
            deps: DepSet::union(&[&DepSet::from_port(0), &DepSet::from_port(1)]),
        }); // 6 a&!b
        m.nodes.push(Node::Gate {
            op: GateOp::Or,
            operands: vec![5, 6],
            width: 1,
            deps: DepSet::union(&[&DepSet::from_port(0), &DepSet::from_port(1)]),
        }); // 7 (a&b)|(a&!b)
        m.nodes.push(Node::Gate {
            op: GateOp::Or,
            operands: vec![1, 4],
            width: 1,
            deps: DepSet::from_port(1),
        }); // 8 b|!b
        m.nodes.push(Node::Gate {
            op: GateOp::And,
            operands: vec![0, 8],
            width: 1,
            deps: DepSet::union(&[&DepSet::from_port(0), &DepSet::from_port(1)]),
        }); // 9 a&(b|!b)
        m.nodes.push(Node::Gate {
            op: GateOp::Or,
            operands: vec![2, 3],
            width: 1,
            deps: DepSet::union(&[&DepSet::from_flop_virtual(0), &DepSet::from_flop_virtual(1)]),
        }); // 10
        m.drives.push((2, 10));

        m.flops.push(Flop {
            id: 0,
            width: 1,
            d: Some(7),
            q: 2,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });
        m.flops.push(Flop {
            id: 1,
            width: 1,
            d: Some(9),
            q: 3,
            reset_val: 0,
            reset_kind: ResetKind::Async,
            enable: None,
            kind: FlopKind::ZeroDefault,
            mux: FlopMux::None,
        });

        attach_implicit_clock_domain(&mut m);
        rebuild_instance_tables(&mut m);
        m
    }

    fn semantic_equivalent_gate_fixture() -> Module {
        let mut m = Module {
            name: "semantic_equivalent_gate".into(),
            identity_mode: IdentityMode::NodeId,
            factorization_level: FactorizationLevel::EGraph,
            ..Module::default()
        };
        m.inputs.push(Port {
            id: 0,
            name: "a".into(),
            width: 1,
            dir: Direction::In,
        });
        m.inputs.push(Port {
            id: 1,
            name: "b".into(),
            width: 1,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 2,
            name: "y0".into(),
            width: 1,
            dir: Direction::Out,
        });
        m.outputs.push(Port {
            id: 3,
            name: "y1".into(),
            width: 1,
            dir: Direction::Out,
        });

        m.nodes.push(Node::PrimaryInput { port: 0, width: 1 }); // 0 a
        m.nodes.push(Node::PrimaryInput { port: 1, width: 1 }); // 1 b
        m.nodes.push(Node::Gate {
            op: GateOp::Not,
            operands: vec![1],
            width: 1,
            deps: DepSet::from_port(1),
        }); // 2 !b
        m.nodes.push(Node::Gate {
            op: GateOp::Not,
            operands: vec![0],
            width: 1,
            deps: DepSet::from_port(0),
        }); // 3 !a
        m.nodes.push(Node::Gate {
            op: GateOp::And,
            operands: vec![0, 2],
            width: 1,
            deps: DepSet::union(&[&DepSet::from_port(0), &DepSet::from_port(1)]),
        }); // 4 a&!b
        m.nodes.push(Node::Gate {
            op: GateOp::And,
            operands: vec![3, 1],
            width: 1,
            deps: DepSet::union(&[&DepSet::from_port(0), &DepSet::from_port(1)]),
        }); // 5 !a&b
        m.nodes.push(Node::Gate {
            op: GateOp::Or,
            operands: vec![4, 5],
            width: 1,
            deps: DepSet::union(&[&DepSet::from_port(0), &DepSet::from_port(1)]),
        }); // 6 (a&!b)|(!a&b)
        m.nodes.push(Node::Gate {
            op: GateOp::Xor,
            operands: vec![0, 1],
            width: 1,
            deps: DepSet::union(&[&DepSet::from_port(0), &DepSet::from_port(1)]),
        }); // 7 a^b
        m.drives.push((2, 6));
        m.drives.push((3, 7));

        rebuild_instance_tables(&mut m);
        m
    }

    fn semantic_endpoint_fold_gate_fixture() -> Module {
        let mut m = Module {
            name: "semantic_endpoint_fold_gate".into(),
            identity_mode: IdentityMode::NodeId,
            factorization_level: FactorizationLevel::EGraph,
            ..Module::default()
        };
        m.inputs.push(Port {
            id: 0,
            name: "a".into(),
            width: 1,
            dir: Direction::In,
        });
        m.inputs.push(Port {
            id: 1,
            name: "b".into(),
            width: 1,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 2,
            name: "y".into(),
            width: 1,
            dir: Direction::Out,
        });

        m.nodes.push(Node::PrimaryInput { port: 0, width: 1 }); // 0 a
        m.nodes.push(Node::PrimaryInput { port: 1, width: 1 }); // 1 b
        m.nodes.push(Node::Gate {
            op: GateOp::Not,
            operands: vec![1],
            width: 1,
            deps: DepSet::from_port(1),
        }); // 2 !b
        m.nodes.push(Node::Gate {
            op: GateOp::Or,
            operands: vec![1, 2],
            width: 1,
            deps: DepSet::from_port(1),
        }); // 3 b|!b
        m.nodes.push(Node::Gate {
            op: GateOp::And,
            operands: vec![0, 3],
            width: 1,
            deps: DepSet::union(&[&DepSet::from_port(0), &DepSet::from_port(1)]),
        }); // 4 a&(b|!b)
        m.drives.push((2, 4));

        rebuild_instance_tables(&mut m);
        m
    }

    fn semantic_constant_fold_gate_fixture() -> Module {
        let mut m = Module {
            name: "semantic_constant_fold_gate".into(),
            identity_mode: IdentityMode::NodeId,
            factorization_level: FactorizationLevel::EGraph,
            ..Module::default()
        };
        m.inputs.push(Port {
            id: 0,
            name: "b".into(),
            width: 1,
            dir: Direction::In,
        });
        m.outputs.push(Port {
            id: 1,
            name: "y".into(),
            width: 1,
            dir: Direction::Out,
        });

        m.nodes.push(Node::PrimaryInput { port: 0, width: 1 }); // 0 b
        let one = push_constant(&mut m, 1, 1); // 1
        assert_eq!(one, 1);
        m.nodes.push(Node::Gate {
            op: GateOp::Not,
            operands: vec![0],
            width: 1,
            deps: DepSet::from_port(0),
        }); // 2 !b
        m.nodes.push(Node::Gate {
            op: GateOp::Or,
            operands: vec![0, 2],
            width: 1,
            deps: DepSet::from_port(0),
        }); // 3 b|!b
        m.drives.push((1, 3));

        rebuild_instance_tables(&mut m);
        m
    }

    fn same_shape_different_endpoints_gate_fixture() -> Module {
        let mut m = Module {
            name: "same_shape_different_endpoints_gate".into(),
            identity_mode: IdentityMode::NodeId,
            factorization_level: FactorizationLevel::EGraph,
            ..Module::default()
        };
        for (id, name) in [(0, "a"), (1, "b"), (2, "c"), (3, "d")] {
            m.inputs.push(Port {
                id,
                name: name.into(),
                width: 1,
                dir: Direction::In,
            });
            m.nodes.push(Node::PrimaryInput { port: id, width: 1 });
        }
        m.outputs.push(Port {
            id: 4,
            name: "y0".into(),
            width: 1,
            dir: Direction::Out,
        });
        m.outputs.push(Port {
            id: 5,
            name: "y1".into(),
            width: 1,
            dir: Direction::Out,
        });

        m.nodes.push(Node::Gate {
            op: GateOp::Not,
            operands: vec![1],
            width: 1,
            deps: DepSet::from_port(1),
        }); // 4 !b
        m.nodes.push(Node::Gate {
            op: GateOp::Or,
            operands: vec![1, 4],
            width: 1,
            deps: DepSet::from_port(1),
        }); // 5 b|!b
        m.nodes.push(Node::Gate {
            op: GateOp::And,
            operands: vec![0, 5],
            width: 1,
            deps: DepSet::union(&[&DepSet::from_port(0), &DepSet::from_port(1)]),
        }); // 6 a&(b|!b)

        m.nodes.push(Node::Gate {
            op: GateOp::Not,
            operands: vec![3],
            width: 1,
            deps: DepSet::from_port(3),
        }); // 7 !d
        m.nodes.push(Node::Gate {
            op: GateOp::Or,
            operands: vec![3, 7],
            width: 1,
            deps: DepSet::from_port(3),
        }); // 8 d|!d
        m.nodes.push(Node::Gate {
            op: GateOp::And,
            operands: vec![2, 8],
            width: 1,
            deps: DepSet::union(&[&DepSet::from_port(2), &DepSet::from_port(3)]),
        }); // 9 c&(d|!d)

        m.drives.push((4, 6));
        m.drives.push((5, 9));

        rebuild_instance_tables(&mut m);
        m
    }

    // ---- PHASE-6-ADVANCED-MOTIFS.2.1a: inferrable-memory IR core ----

    /// Minimal valid memory leaf: clk/rst_n control ports, we/waddr/
    /// wdata/raddr data inputs, one `Memory`, and a `MemRead` driving
    /// the `rdata` output. `wdata` is driven through a gate cone so a
    /// reachability regression would visibly strip it.
    fn memory_leaf(aw: u32, dw: u32, kind: crate::ir::MemKind) -> Module {
        use crate::ir::{Direction, MemKind, Memory, MemoryWritePort, Port};
        let mut m = Module {
            name: "mem_leaf".into(),
            clock: Some(0),
            reset: Some(1),
            ..Module::default()
        };
        let mk_in = |m: &mut Module, id: PortId, name: &str, w: u32| {
            m.inputs.push(Port {
                id,
                name: name.into(),
                width: w,
                dir: Direction::In,
            });
        };
        mk_in(&mut m, 0, "clk", 1);
        mk_in(&mut m, 1, "rst_n", 1);
        mk_in(&mut m, 2, "we", 1);
        mk_in(&mut m, 3, "waddr", aw);
        mk_in(&mut m, 4, "wdata_a", dw);
        mk_in(&mut m, 5, "wdata_b", dw);
        mk_in(&mut m, 6, "raddr", aw);
        m.outputs.push(Port {
            id: 7,
            name: "rdata".into(),
            width: dw,
            dir: Direction::Out,
        });
        // nodes
        let we = m.nodes.len() as NodeId; // 0
        m.nodes.push(Node::PrimaryInput { port: 2, width: 1 });
        let waddr = m.nodes.len() as NodeId; // 1
        m.nodes.push(Node::PrimaryInput { port: 3, width: aw });
        let wa = m.nodes.len() as NodeId; // 2
        m.nodes.push(Node::PrimaryInput { port: 4, width: dw });
        let wb = m.nodes.len() as NodeId; // 3
        m.nodes.push(Node::PrimaryInput { port: 5, width: dw });
        let raddr = m.nodes.len() as NodeId; // 4
        m.nodes.push(Node::PrimaryInput { port: 6, width: aw });
        // wdata = wa ^ wb (a real cone feeding the memory write)
        let wdata = push_gate(&mut m, GateOp::Xor, vec![wa, wb], dw);
        let waddr_for = if matches!(kind, MemKind::SinglePort) {
            // SinglePort shares one address: raddr == waddr.
            waddr
        } else {
            raddr
        };
        let mem_id = m.memories.len() as crate::ir::MemId;
        m.memories.push(Memory {
            id: mem_id,
            addr_width: aw,
            data_width: dw,
            kind,
            write_ports: vec![MemoryWritePort {
                enable: we,
                address: waddr,
                data: wdata,
                byte_enable: None,
            }],
            read_addresses: vec![waddr_for],
        });
        let rd = m.nodes.len() as NodeId;
        m.nodes.push(Node::MemRead {
            mem: mem_id,
            read_port: 0,
            width: dw,
        });
        m.drives.push((7, rd));
        m
    }

    #[test]
    fn memory_leaf_roundtrips_validate_and_emit() {
        let mut m = memory_leaf(4, 8, crate::ir::MemKind::SimpleDualPort);
        validate(&m).expect("memory leaf must validate");
        let sv = crate::emit::to_sv(&m);
        assert!(
            sv.contains("logic [7:0] mem_0 [0:15];"),
            "must declare the inferrable array:\n{sv}"
        );
        assert!(
            sv.contains("logic [7:0] memrd_0;"),
            "must declare the registered read signal:\n{sv}"
        );
        assert!(
            sv.contains("always_ff @(posedge clk) begin"),
            "memory must use a reset-less synchronous block:\n{sv}"
        );
        assert!(
            sv.contains("mem_0[") && sv.contains("] <= ") && sv.contains("memrd_0 <= mem_0["),
            "must emit the synchronous write + registered read:\n{sv}"
        );
        // clk is exposed even with no flops (memory is sequential state).
        assert!(sv.contains("input  logic  clk") || sv.contains("input  logic clk"));

        m.falling_edge_clock_ports.insert(m.clock.unwrap());
        validate(&m).expect("falling-edge memory clock must validate");
        assert!(crate::emit::to_sv(&m).contains("always_ff @(negedge clk) begin"));
    }

    #[test]
    fn memory_validation_rejects_bad_slot_and_dimensions() {
        use crate::ir::{validate::ValidateError, MemKind};

        let mut m = memory_leaf(4, 8, MemKind::SimpleDualPort);
        validate(&m).expect("valid memory slot and dimensions must pass");
        m.memories[0].id = 1;
        assert!(matches!(
            validate(&m),
            Err(ValidateError::BadMemory {
                mem: 1,
                reason: "memory table slot id mismatch",
            })
        ));

        m.memories[0].id = 0;
        m.memories[0].addr_width = 0;
        assert!(matches!(
            validate(&m),
            Err(ValidateError::BadMemory {
                mem: 0,
                reason: "addr_width and data_width must be >= 1",
            })
        ));

        m.memories[0].addr_width = 4;
        m.memories[0].data_width = 0;
        assert!(matches!(
            validate(&m),
            Err(ValidateError::BadMemory {
                mem: 0,
                reason: "addr_width and data_width must be >= 1",
            })
        ));
    }

    #[test]
    fn memory_validation_rejects_wrong_read_width() {
        use crate::ir::{validate::ValidateError, MemKind};

        let mut m = memory_leaf(4, 8, MemKind::SimpleDualPort);
        validate(&m).expect("read width matching the memory word must pass");
        let (_, read) = m.drives[0];
        let Node::MemRead { width, .. } = &mut m.nodes[read as usize] else {
            panic!("the memory fixture output must be driven by a read node");
        };
        *width = 4;
        m.outputs[0].width = 4;

        assert!(matches!(
            validate(&m),
            Err(ValidateError::MemReadWidthMismatch {
                node,
                mem: 0,
                got: 4,
                expected: 8,
            }) if node == read
        ));
    }

    #[test]
    fn memory_validation_rejects_read_of_unknown_memory() {
        use crate::ir::{validate::ValidateError, MemKind};

        let mut m = memory_leaf(4, 8, MemKind::SimpleDualPort);
        validate(&m).expect("read from a declared memory must pass");
        let (_, read) = m.drives[0];
        let missing = m.memories.len() as crate::ir::MemId;
        let Node::MemRead { mem, .. } = &mut m.nodes[read as usize] else {
            panic!("the memory fixture output must be driven by a read node");
        };
        *mem = missing;

        assert!(matches!(
            validate(&m),
            Err(ValidateError::DanglingMemRead { node, mem }) if node == read && mem == missing
        ));
    }

    #[test]
    fn async_memory_read_rejects_address_feedback_between_edges() {
        use crate::ir::{validate::ValidateError, MemKind};

        let mut m = memory_leaf(4, 4, MemKind::AsyncRead);
        validate(&m).expect("independent asynchronous address must validate");
        let sv = crate::emit::to_sv(&m);
        assert!(sv.contains("    end\n    assign memrd_0 = mem_0[raddr];"));

        let clock = m.clock.take();
        assert!(matches!(
            validate(&m),
            Err(ValidateError::BadMemory { mem: 0, .. })
        ));
        m.clock = clock;

        let read = m.drives[0].1;
        let address = m.memories[0].read_addresses[0];
        let next_address = push_gate(&mut m, GateOp::Xor, vec![read, address], 4);
        m.memories[0].read_addresses[0] = next_address;
        assert!(matches!(
            validate(&m),
            Err(ValidateError::AsyncReadCycle { read: root, .. }) if root == read
        ));

        m.memories[0].kind = MemKind::SimpleDualPort;
        validate(&m).expect("the registered read breaks the feedback path");
    }

    #[test]
    fn memory_reads_validate_their_port_slot() {
        use crate::ir::validate::ValidateError;

        let mut m = memory_leaf(4, 8, crate::ir::MemKind::SimpleDualPort);
        let read = m.drives[0].1;
        m.nodes[read as usize] = Node::MemRead {
            mem: 0,
            read_port: 1,
            width: 8,
        };
        assert!(matches!(
            validate(&m),
            Err(ValidateError::UndefinedMemoryReadPort {
                node,
                mem: 0,
                read_port: 1,
            }) if node == read
        ));

        m.memories[0].write_ports.clear();
        assert!(matches!(
            validate(&m),
            Err(ValidateError::BadMemory { mem: 0, .. })
        ));
    }

    #[test]
    fn byte_write_memory_validates_data_and_mask_widths() {
        use crate::ir::{validate::ValidateError, MemKind};

        for width in [8, 17] {
            let m = memory_leaf(4, width, MemKind::ByteWrite);
            assert!(matches!(
                validate(&m),
                Err(ValidateError::BadMemory {
                    reason: "byte-write memory requires at least two whole bytes per word",
                    ..
                })
            ));
        }

        let mut m = memory_leaf(4, 16, MemKind::ByteWrite);
        assert!(matches!(validate(&m), Err(ValidateError::BadMemory { .. })));
        m.memories[0].write_ports[0].byte_enable = Some(0);
        assert!(matches!(
            validate(&m),
            Err(ValidateError::MemoryNodeWidthMismatch {
                field: "byte_en",
                got: 1,
                expected: 2,
                ..
            })
        ));

        let mask = m.nodes.len() as NodeId;
        m.memories[0].write_ports[0].byte_enable = Some(mask);
        assert!(matches!(
            validate(&m),
            Err(ValidateError::UndefinedMemoryNode {
                field: "byte_en",
                ..
            })
        ));

        m.nodes.push(Node::Constant { width: 2, value: 1 });
        validate(&m).expect("sixteen-bit words take a two-bit mask");
        let sv = crate::emit::to_sv(&m);
        assert!(sv.contains("if (we && 1'h1) mem_0[waddr][7:0]"));
        assert!(sv.contains("if (we && 1'h0) mem_0[waddr][15:8]"));
        m.memories[0].kind = MemKind::SimpleDualPort;
        assert!(matches!(validate(&m), Err(ValidateError::BadMemory { .. })));
    }

    #[test]
    fn byte_write_memory_keeps_its_mask_cone_through_compaction() {
        use crate::introspect::analyze::module_memory_provenance;
        use crate::ir::{Direction, MemKind, Port};

        let mut m = memory_leaf(4, 16, MemKind::ByteWrite);
        m.nodes.push(Node::Constant { width: 2, value: 0 }); // dead, before the mask cone
        m.inputs.push(Port {
            id: 8,
            name: "byte_en".into(),
            width: 2,
            dir: Direction::In,
        });
        let input = m.nodes.len() as NodeId;
        m.nodes.push(Node::PrimaryInput { port: 8, width: 2 });
        let mask = push_gate(&mut m, GateOp::Not, vec![input], 2);
        m.memories[0].write_ports[0].byte_enable = Some(mask);
        validate(&m).expect("authored byte-mask cone must validate");
        let before = crate::emit::to_sv(&m);

        assert_eq!(compact_node_ids(&mut m), 1);
        validate(&m).expect("the byte mask remains live");
        assert_eq!(m.memories[0].write_ports[0].byte_enable, Some(mask - 1));
        assert_eq!(crate::emit::to_sv(&m), before);

        let result = module_memory_provenance(&m, Some("mem:0"));
        let provenance = &result.memory_provenance[0];
        assert_eq!(provenance.kind, "byte_write");
        let cone = provenance.byte_enable_support.as_ref().unwrap();
        assert_eq!(cone.target, "mem:0.byte_en");
        assert_eq!(cone.support_inputs, ["byte_en"]);
        assert_eq!(cone.cone_depth, 1);
    }

    #[test]
    fn true_dual_port_memory_keeps_both_read_endpoints() {
        use crate::introspect::analyze::{module_longest_path, module_memory_provenance};
        use crate::ir::{validate::ValidateError, Direction, MemKind, MemoryWritePort, Port};

        let mut m = memory_leaf(4, 8, MemKind::TrueDualPort);
        assert!(matches!(validate(&m), Err(ValidateError::BadMemory { .. })));
        let enable_b = push_primary(&mut m, 8, 1);
        let addr_a = m.memories[0].write_ports[0].address;
        let addr_b = m.memories[0].read_addresses[0];
        m.memories[0].write_ports.push(MemoryWritePort {
            enable: enable_b,
            address: addr_b,
            data: 3, // wdata_b
            byte_enable: None,
        });
        m.memories[0].read_addresses = vec![addr_a, addr_a];
        assert!(matches!(validate(&m), Err(ValidateError::BadMemory { .. })));
        m.memories[0].read_addresses[1] = addr_b;

        let read_b = m.nodes.len() as NodeId;
        m.nodes.push(Node::MemRead {
            mem: 0,
            read_port: 1,
            width: 8,
        });
        m.outputs.push(Port {
            id: 9,
            name: "rdata_b".into(),
            width: 8,
            dir: Direction::Out,
        });
        m.drives.push((9, read_b));
        validate(&m).expect("both full ports share their own address");
        compact_node_ids(&mut m);
        validate(&m).expect("compaction keeps both read ports and their sources");

        let read_a = m.drives[0].1;
        let read_b = m.drives[1].1;
        assert_ne!(deps_of(&m, read_a), deps_of(&m, read_b));
        let mut endpoints = HashMap::new();
        for (port, read) in [(0, read_a), (1, read_b)] {
            assert_eq!(
                collect_leaf_endpoints(&m, read, &mut endpoints, None),
                BTreeSet::from([LeafEndpoint::MemRead {
                    mem: 0,
                    read_port: port,
                    width: 8
                }])
            );
        }

        let paths = module_longest_path(&m, None).longest_path;
        assert_eq!(paths[0].leaf.as_ref().unwrap().name, "mem:0");
        assert_eq!(paths[1].leaf.as_ref().unwrap().name, "mem:0.1");
        let result = module_memory_provenance(&m, Some("mem:0"));
        let memory = &result.memory_provenance[0];
        assert_eq!(memory.kind, "true_dual_port");
        assert_eq!(memory.read_addr_support.support_inputs, ["waddr"]);
        let port_b = memory.port_b.as_ref().unwrap();
        assert_eq!(port_b.address_support.support_inputs, ["raddr"]);
        assert_eq!(port_b.write_data_support.support_inputs, ["wdata_b"]);
        assert_eq!(port_b.write_enable_support.support_inputs, ["i_8"]);
    }

    #[test]
    fn memread_keeps_memory_source_cones_through_compaction() {
        let mut m = memory_leaf(4, 8, crate::ir::MemKind::SimpleDualPort);
        // Put a dead node before the write-data gate so its id must change.
        let address = m.memories[0].read_addresses[0] as usize;
        let address_node =
            std::mem::replace(&mut m.nodes[address], Node::Constant { width: 4, value: 0 });
        m.memories[0].read_addresses[0] = m.nodes.len() as NodeId;
        m.nodes.push(address_node);

        for read_is_used in [true, false] {
            let mut module = m.clone();
            if !read_is_used {
                module.drives[0].1 = module.nodes.len() as NodeId;
                module.nodes.push(Node::Constant { width: 8, value: 0 });
            }
            validate(&module).expect("authored memory must validate before compaction");
            let before = crate::emit::to_sv(&module);
            let old_write_data = module.memories[0].write_ports[0].data;
            assert_eq!(
                compact_node_ids(&mut module),
                if read_is_used { 1 } else { 2 }
            );
            validate(&module).expect("memory sources must still resolve after compaction");
            assert_ne!(module.memories[0].write_ports[0].data, old_write_data);
            assert_eq!(crate::emit::to_sv(&module), before);
        }
    }

    #[test]
    fn memread_is_structurally_distinct_and_not_cse_merged() {
        use crate::metrics::canonical_module_signature;
        // (a) A MemRead-driven module has a different canonical
        // signature than a structurally-identical PrimaryInput-driven
        // one — MemRead carries its own structural identity, so it can
        // never be CSE-merged with a non-MemRead node.
        let mem_mod = memory_leaf(4, 8, crate::ir::MemKind::SimpleDualPort);
        let mut plain = mem_mod.clone();
        plain.memories.clear();
        // redirect rdata to a plain input instead of the MemRead node
        let pin = plain.nodes.len() as NodeId;
        plain.nodes.push(Node::PrimaryInput { port: 4, width: 8 });
        plain.drives.clear();
        plain.drives.push((7, pin));
        assert_ne!(
            canonical_module_signature(&mem_mod),
            canonical_module_signature(&plain),
            "a MemRead node must be structurally distinct from a PrimaryInput"
        );
        // (b) Two distinct memories' reads are distinct leaves: they
        // are never merged, and both survive compaction.
        let mut two = memory_leaf(4, 8, crate::ir::MemKind::SimpleDualPort);
        let m1 = two.memories.len() as crate::ir::MemId;
        // a second independent memory reusing the same source nodes
        let mut second = two.memories[0].clone();
        second.id = m1;
        two.memories.push(second);
        let rd1 = two.nodes.len() as NodeId;
        two.nodes.push(Node::MemRead {
            mem: m1,
            read_port: 0,
            width: 8,
        });
        two.outputs.push(crate::ir::Port {
            id: 8,
            name: "rdata1".into(),
            width: 8,
            dir: crate::ir::Direction::Out,
        });
        two.drives.push((8, rd1));
        validate(&two).expect("two-memory module validates");
        compact_node_ids(&mut two);
        let mem_reads = two
            .nodes
            .iter()
            .filter(|n| matches!(n, Node::MemRead { .. }))
            .count();
        assert_eq!(
            mem_reads, 2,
            "two distinct memories' reads must never be CSE-merged"
        );
    }

    #[test]
    fn memory_state_identity_stays_instance_local_under_full_factorization() {
        let mut m = memory_leaf(4, 8, crate::ir::MemKind::SimpleDualPort);
        m.identity_mode = IdentityMode::NodeId;
        m.factorization_level = FactorizationLevel::EGraph;

        let m1 = m.memories.len() as crate::ir::MemId;
        let mut second = m.memories[0].clone();
        second.id = m1;
        m.memories.push(second);
        let rd1 = m.nodes.len() as NodeId;
        m.nodes.push(Node::MemRead {
            mem: m1,
            read_port: 0,
            width: 8,
        });
        m.outputs.push(crate::ir::Port {
            id: 8,
            name: "rdata1".into(),
            width: 8,
            dir: crate::ir::Direction::Out,
        });
        m.drives.push((8, rd1));
        validate(&m).expect("two-memory module validates before identity passes");

        assert_eq!(
            merge_equivalent_flops(&mut m),
            0,
            "memory state must not be routed through the flop merge proof"
        );
        assert_eq!(
            merge_equivalent_fsms(&mut m),
            0,
            "memory state must not be routed through the reset-defined FSM merge proof"
        );
        compact_node_ids(&mut m);
        validate(&m).expect("two-memory module validates after identity passes");

        assert_eq!(
            m.memories.len(),
            2,
            "independent memory blocks remain state-by-instance even with equal source cones"
        );
        let mem_read_ids: Vec<_> = m
            .nodes
            .iter()
            .filter_map(|node| match node {
                Node::MemRead { mem, .. } => Some(*mem),
                _ => None,
            })
            .collect();
        assert_eq!(
            mem_read_ids,
            vec![0, 1],
            "both independent memory read leaves remain addressable"
        );
    }

    // ---- PHASE-6-ADVANCED-MOTIFS.3.2a: generated-encoding FSM IR core ----

    /// Minimal valid FSM leaf: clk/rst_n control ports, two `sel`
    /// inputs XOR'd into the 1-bit transition selector (a real cone
    /// so a reachability regression visibly strips it), one `Fsm`,
    /// and a `FsmOut` driving the `q` output.
    fn fsm_leaf(num_states: u32, encoding: crate::ir::FsmEncoding) -> Module {
        use crate::ir::{Direction, Fsm, Port};
        let mut m = Module {
            name: "fsm_leaf".into(),
            clock: Some(0),
            reset: Some(1),
            ..Module::default()
        };
        let mk_in = |m: &mut Module, id: PortId, name: &str, w: u32| {
            m.inputs.push(Port {
                id,
                name: name.into(),
                width: w,
                dir: Direction::In,
            });
        };
        mk_in(&mut m, 0, "clk", 1);
        mk_in(&mut m, 1, "rst_n", 1);
        mk_in(&mut m, 2, "sel_a", 1);
        mk_in(&mut m, 3, "sel_b", 1);
        let out_width = 8u32;
        m.outputs.push(Port {
            id: 4,
            name: "q".into(),
            width: out_width,
            dir: Direction::Out,
        });
        let sa = m.nodes.len() as NodeId;
        m.nodes.push(Node::PrimaryInput { port: 2, width: 1 });
        let sb = m.nodes.len() as NodeId;
        m.nodes.push(Node::PrimaryInput { port: 3, width: 1 });
        // sel = sel_a ^ sel_b — a real generated cone feeding the FSM.
        let sel = push_gate(&mut m, GateOp::Xor, vec![sa, sb], 1);
        // Ring transitions: sel==1 advances, sel==0 holds.
        let transitions: Vec<Vec<u32>> = (0..num_states)
            .map(|s| vec![s, (s + 1) % num_states])
            .collect();
        let outputs: Vec<u128> = (0..num_states).map(|s| (s as u128) * 3 + 1).collect();
        let fsm_id = m.fsms.len() as crate::ir::FsmId;
        m.fsms.push(Fsm {
            id: fsm_id,
            num_states,
            encoding,
            sel,
            sel_width: 1,
            transitions,
            outputs,
            out_width,
            mealy_outputs: None,
        });
        let fo = m.nodes.len() as NodeId;
        m.nodes.push(Node::FsmOut {
            fsm: fsm_id,
            width: out_width,
        });
        m.drives.push((4, fo));
        m
    }

    #[test]
    fn fsm_leaf_roundtrips_validate_and_emit() {
        let mut m = fsm_leaf(4, crate::ir::FsmEncoding::Binary);
        validate(&m).expect("fsm leaf must validate");
        let sv = crate::emit::to_sv(&m);
        // Binary, 4 states → 2-bit state register.
        assert!(
            sv.contains("logic [1:0] fsm_state_0;"),
            "must declare the encoded-state register:\n{sv}"
        );
        assert!(
            sv.contains("logic [7:0] fsm_0;"),
            "must declare the registered Moore output:\n{sv}"
        );
        assert!(
            sv.contains("localparam logic [1:0] FSM0_S0 = 2'h0;"),
            "must emit encoding-derived state constants:\n{sv}"
        );
        assert!(
            sv.contains("always_ff @(posedge clk or negedge rst_n) begin"),
            "state register must use the async-low-reset block:\n{sv}"
        );
        assert!(
            sv.contains("if (!rst_n) fsm_state_0 <= FSM0_S0;"),
            "state must reset to state 0:\n{sv}"
        );
        assert!(
            sv.contains("case (fsm_state_0)") && sv.contains("fsm_next_0 ="),
            "must emit the next-state decode case:\n{sv}"
        );
        assert!(
            sv.contains("fsm_0 = 8'h"),
            "must emit the Moore output decode:\n{sv}"
        );
        // clk/rst_n exposed (an FSM is sequential state).
        assert!(sv.contains("clk") && sv.contains("rst_n"));

        m.active_high_reset_ports.insert(m.reset.unwrap());
        validate(&m).expect("active-high FSM reset must validate");
        let sv = crate::emit::to_sv(&m);
        assert!(sv.contains("@(posedge clk or posedge rst_n) begin"));
        assert!(sv.contains("if (rst_n) fsm_state_0 <= FSM0_S0;"));

        m.falling_edge_clock_ports.insert(m.clock.unwrap());
        validate(&m).expect("falling-edge FSM clock must validate");
        let sv = crate::emit::to_sv(&m);
        assert!(sv.contains("@(negedge clk or posedge rst_n) begin"));
    }

    #[test]
    fn fsmout_keeps_sel_cone_through_compaction() {
        let mut m = fsm_leaf(4, crate::ir::FsmEncoding::OneHot);
        let old_select = m.fsms[0].sel as usize;
        let select = std::mem::replace(
            &mut m.nodes[old_select],
            Node::Constant { width: 1, value: 0 },
        );
        m.fsms[0].sel = m.nodes.len() as NodeId;
        m.nodes.push(select);
        rebuild_instance_tables(&mut m);

        for output_is_used in [true, false] {
            let mut module = m.clone();
            if !output_is_used {
                module.drives[0].1 = module.nodes.len() as NodeId;
                module.nodes.push(Node::Constant { width: 8, value: 0 });
            }
            validate(&module).expect("authored FSM must validate before compaction");
            let before = crate::emit::to_sv(&module);
            let old_select = module.fsms[0].sel;
            assert_eq!(
                compact_node_ids(&mut module),
                if output_is_used { 1 } else { 2 }
            );
            validate(&module).expect("FSM selector must still resolve after compaction");
            assert_ne!(module.fsms[0].sel, old_select);
            assert_eq!(crate::emit::to_sv(&module), before);
        }
    }

    #[test]
    fn fsmout_is_structurally_distinct_and_not_cse_merged() {
        use crate::metrics::canonical_module_signature;
        // (a) An FsmOut-driven module differs structurally from a
        // PrimaryInput-driven twin — FsmOut carries its own identity.
        let fsm_mod = fsm_leaf(4, crate::ir::FsmEncoding::Binary);
        let mut plain = fsm_mod.clone();
        plain.fsms.clear();
        let pin = plain.nodes.len() as NodeId;
        plain.nodes.push(Node::PrimaryInput { port: 2, width: 8 });
        plain.drives.clear();
        plain.drives.push((4, pin));
        assert_ne!(
            canonical_module_signature(&fsm_mod),
            canonical_module_signature(&plain),
            "an FsmOut node must be structurally distinct from a PrimaryInput"
        );
        // (b) Two distinct FSMs' outputs are distinct leaves: never
        // merged, both survive compaction.
        let mut two = fsm_leaf(4, crate::ir::FsmEncoding::Gray);
        let f1 = two.fsms.len() as crate::ir::FsmId;
        let src = &two.fsms[0];
        let (sel, sw, ns) = (src.sel, src.sel_width, src.num_states);
        let transitions = src.transitions.clone();
        let outputs = src.outputs.clone();
        two.fsms.push(crate::ir::Fsm {
            id: f1,
            num_states: ns,
            encoding: crate::ir::FsmEncoding::Gray,
            sel,
            sel_width: sw,
            transitions,
            outputs,
            out_width: 8,
            mealy_outputs: None,
        });
        let fo1 = two.nodes.len() as NodeId;
        two.nodes.push(Node::FsmOut { fsm: f1, width: 8 });
        two.outputs.push(crate::ir::Port {
            id: 5,
            name: "q1".into(),
            width: 8,
            dir: crate::ir::Direction::Out,
        });
        two.drives.push((5, fo1));
        validate(&two).expect("two-fsm module validates");
        compact_node_ids(&mut two);
        let fsm_outs = two
            .nodes
            .iter()
            .filter(|n| matches!(n, Node::FsmOut { .. }))
            .count();
        assert_eq!(
            fsm_outs, 2,
            "two distinct FSMs' outputs must never be CSE-merged"
        );
    }
}
