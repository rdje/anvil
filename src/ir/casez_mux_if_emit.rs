//! Mark selected dynamic `CasezMux` gates for procedural `if` chains.
//!
//! A local ordinal records the first matching `casez` pattern. The following
//! `if`/`else if` tests select the associated data, with zero as the no-match
//! ordinal. Unlike masked equality, native `casez` matching preserves selector
//! Z wildcards. The ordinal comparisons are disjoint even when several raw
//! patterns match the same selector.
//!
//! ```systemverilog
//! always_comb begin
//!     logic [1:0] selected_arm;
//!     casez (sel)
//!         2'b0?: selected_arm = 2'd1;
//!         2'b1?: selected_arm = 2'd2;
//!         default: selected_arm = 2'd0;
//!     endcase
//!     if (selected_arm == 2'd1) casez_mux_0 = a;
//!     else if (selected_arm == 2'd2) casez_mux_0 = b;
//!     else casez_mux_0 = 4'h0;
//! end
//! ```
//!
//! **Dynamic selectors only.** A `CasezMux` with a *constant* selector is
//! statically collapsed by the emitter to a continuous `assign` of the matching
//! arm (`render_static_structured_gate`), so it never emits an `always_comb`
//! block and is **not** a candidate. The predicate excludes it directly (its
//! selector operand is a `Node::Constant`), which keeps the
//! `num_emitted_casez_mux_if_chains` metric (`= casez_mux_if_gates.len()`) exact.
//!
//! **Rules-first, never generate-then-filter.** The `always_comb` block
//! re-expresses a `CasezMux` that is already valid in the flat emission;
//! selection happens here at construction time. There is nothing to
//! check-and-discard.
//!
//! **Non-rolling annotation, rolled at the call site like every other knob.**
//! The per-gate decision is a seeded `gen_bool(prob)` here (reproducible; never
//! `thread_rng`). The generator guards the call on
//! `Config::casez_mux_if_emit_prob > 0.0`, so the default (`0.0`) draws nothing
//! from the RNG and marks nothing ⇒ byte-identical stream + output. The
//! annotation is an emitter-surface marker only: the flat IR body, validators,
//! CSE keys and `canonical_module_signature` are all untouched. Mirrors
//! `crate::ir::case_mux_if_emit::annotate_case_mux_if_gates`.
//!
//! **Mutually exclusive with the sibling projections.** A gate is projected by
//! at most one emit-surface. This pass runs **after** `case_mux_if` and
//! excludes any gate already marked by a pass that ran before it — in practice
//! vacuous (no other pass marks a `CasezMux`; they target plain gates, `{N{x}}`
//! `Concat`, `Slice`, or `CaseMux`), but kept for robustness and the
//! established "later pass excludes earlier marks" convention.
//! `nested_generate_loop` runs after this one and excludes its marks.

use crate::ir::{GateOp, Module, Node, NodeId};
use rand::Rng;

/// True iff the gate at `id` qualifies for the procedural `always_comb`
/// CasezMux if-chain projection: a `Node::Gate` whose op
/// is `GateOp::CasezMux`, with a **non-constant (dynamic) selector**
/// (`operands[0]` is not a `Node::Constant` — a constant selector would render
/// as a static continuous `assign`, never an `always_comb` block), at least one
/// `(value, mask, data)` arm (`operands.len() >= 4`), and not already marked by
/// any sibling emit-projection.
fn gate_qualifies(m: &Module, id: NodeId, node: &Node) -> bool {
    let Node::Gate { op, operands, .. } = node else {
        return false;
    };
    if !matches!(op, GateOp::CasezMux) {
        return false;
    }
    // A selector + at least one full `(value, mask, data)` arm.
    if operands.len() < 4 {
        return false;
    }
    // Dynamic selector only: a constant selector is statically collapsed to a
    // continuous assign (`render_static_structured_gate`) and never emits an
    // `always_comb` block, so it cannot host the chain.
    if matches!(
        m.nodes.get(operands[0] as usize),
        Some(Node::Constant { .. })
    ) {
        return false;
    }
    // Sibling-projection exclusion (the pass runs after `case_mux_if` and the
    // seven projections before that). Vacuous for a `CasezMux` in practice — no
    // other pass marks one — but kept for robustness.
    if m.function_emit_gates.contains(&id)
        || m.generate_loop_gates.contains(&id)
        || m.task_emit_gates.contains(&id)
        || m.soft_union_slice_gates.contains(&id)
        || m.mux_if_gates.contains(&id)
        || m.case_mux_if_gates.contains(&id)
    {
        return false;
    }
    if m.multi_output_task_groups.contains_key(&id)
        || m.multi_output_task_groups
            .values()
            .flatten()
            .any(|&x| x == id)
    {
        return false;
    }
    if m.cone_function_gates.contains_key(&id)
        || m.cone_function_gates.values().flatten().any(|&x| x == id)
    {
        return false;
    }
    true
}

/// Mark qualifying dynamic-selector `CasezMux` gates for the procedural
/// CasezMux if-chain projection by
/// rolling `prob` per qualifying gate on the seeded generator RNG. Returns the
/// number newly marked. Callers must gate on `prob > 0.0` so the default path is
/// byte-identical (draws nothing). Single-call per module (mirrors the
/// `case_mux_if_emit` call-site roll). Must run **after** `case_mux_if` and
/// every projection before it, so their marks are visible and excluded here.
pub fn annotate_casez_mux_if_gates(
    m: &mut Module,
    steering: &crate::config::SteeringConfig,
    rng: &mut impl Rng,
    prob: f64,
) -> usize {
    // Scope: leave Phase 5 parameterized modules out (their emitted widths are
    // symbolic; the param/structured cross-product is out of scope). Mirrors the
    // case_mux_if pass scoping.
    if m.param_env.is_some() {
        return 0;
    }
    let p = prob.clamp(0.0, 1.0);
    // Collect candidates first so the immutable scan over `m.nodes` does not
    // overlap the mutable insert into `m.casez_mux_if_gates`.
    let candidates: Vec<NodeId> = m
        .nodes
        .iter()
        .enumerate()
        .filter(|(i, n)| gate_qualifies(m, *i as NodeId, n))
        .map(|(i, _)| i as NodeId)
        .collect();
    let mut marked = 0usize;
    for id in candidates {
        if crate::ir::knob_roll::roll_knob_into(
            &mut m.knob_rolls,
            steering,
            rng,
            crate::ir::KnobId::CasezMuxIfEmitProb,
            p,
        ) && m.casez_mux_if_gates.insert(id)
        {
            marked += 1;
        }
    }
    marked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{DepSet, Direction, GateOp, Module, Node, Port};
    use rand::SeedableRng;
    use rand_chacha::ChaCha8Rng;

    fn rng() -> ChaCha8Rng {
        ChaCha8Rng::seed_from_u64(0)
    }

    /// `y = casez (sel) 2'b0?:a 2'b1?:b` over a 2-bit dynamic selector + two
    /// 4-bit inputs — node 6 is the `CasezMux` (the chain candidate). The arms
    /// use `wildcard_bits = 1` (mask `2'b01`), exactly like `build_casez_patterns`.
    fn module_casez_mux_gate() -> Module {
        let mut m = Module {
            name: "cz".into(),
            ..Module::default()
        };
        for (id, name, width) in [(0u32, "sel", 2u32), (1, "a", 4), (2, "b", 4)] {
            m.inputs.push(Port {
                id,
                name: name.into(),
                width,
                dir: Direction::In,
            });
        }
        m.outputs.push(Port {
            id: 3,
            name: "y".into(),
            width: 4,
            dir: Direction::Out,
        });
        m.nodes.push(Node::PrimaryInput { port: 0, width: 2 }); // id 0 (sel)
        m.nodes.push(Node::PrimaryInput { port: 1, width: 4 }); // id 1 (a)
        m.nodes.push(Node::PrimaryInput { port: 2, width: 4 }); // id 2 (b)
        m.nodes.push(Node::Constant { value: 0, width: 2 }); // id 3 (arm0 pattern 2'b00)
        m.nodes.push(Node::Constant { value: 1, width: 2 }); // id 4 (wildcard mask 2'b01, shared)
        m.nodes.push(Node::Constant { value: 2, width: 2 }); // id 5 (arm1 pattern 2'b10)
        m.nodes.push(Node::Gate {
            op: GateOp::CasezMux,
            // [sel, (value0, mask0, data0), (value1, mask1, data1)]
            operands: vec![0, 3, 4, 1, 5, 4, 2],
            width: 4,
            deps: DepSet::new(),
        }); // id 6
        m.drives.push((3, 6));
        m
    }

    /// The same shape but with a **constant** selector — statically collapsed by
    /// the emitter, never a chain candidate.
    fn module_static_casez_mux_gate() -> Module {
        let mut m = module_casez_mux_gate();
        // Replace the selector (node 0) with a constant. The CasezMux still
        // references operand 0; node 0 becomes a Constant.
        m.nodes[0] = Node::Constant { value: 1, width: 2 };
        m
    }

    #[test]
    fn prob_one_marks_a_dynamic_casez_mux() {
        let mut m = module_casez_mux_gate();
        let n = annotate_casez_mux_if_gates(&mut m, &Default::default(), &mut rng(), 1.0);
        assert_eq!(n, 1);
        assert!(m.casez_mux_if_gates.contains(&6));
    }

    #[test]
    fn constant_selector_casez_mux_is_excluded() {
        let mut m = module_static_casez_mux_gate();
        let n = annotate_casez_mux_if_gates(&mut m, &Default::default(), &mut rng(), 1.0);
        assert_eq!(n, 0, "a constant-selector CasezMux is statically collapsed");
        assert!(m.casez_mux_if_gates.is_empty());
    }

    #[test]
    fn prob_zero_marks_nothing_byte_identical() {
        let mut m = module_casez_mux_gate();
        let n = annotate_casez_mux_if_gates(&mut m, &Default::default(), &mut rng(), 0.0);
        assert_eq!(n, 0);
        assert!(m.casez_mux_if_gates.is_empty());
    }

    #[test]
    fn case_mux_gate_does_not_qualify() {
        // A plain (non-wildcard) CaseMux is the eighth surface's candidate, not
        // this one.
        let mut m = Module {
            name: "cm".into(),
            ..Module::default()
        };
        for (id, name, width) in [(0u32, "sel", 2u32), (1, "a", 4), (2, "b", 4), (3, "c", 4)] {
            m.inputs.push(Port {
                id,
                name: name.into(),
                width,
                dir: Direction::In,
            });
        }
        m.nodes.push(Node::PrimaryInput { port: 0, width: 2 });
        m.nodes.push(Node::PrimaryInput { port: 1, width: 4 });
        m.nodes.push(Node::PrimaryInput { port: 2, width: 4 });
        m.nodes.push(Node::PrimaryInput { port: 3, width: 4 });
        m.nodes.push(Node::Gate {
            op: GateOp::CaseMux,
            operands: vec![0, 1, 2, 3],
            width: 4,
            deps: DepSet::new(),
        });
        let n = annotate_casez_mux_if_gates(&mut m, &Default::default(), &mut rng(), 1.0);
        assert_eq!(n, 0);
        assert!(m.casez_mux_if_gates.is_empty());
    }

    #[test]
    fn plain_mux_gate_does_not_qualify() {
        let mut m = Module {
            name: "ng".into(),
            ..Module::default()
        };
        m.inputs.push(Port {
            id: 0,
            name: "sel".into(),
            width: 1,
            dir: Direction::In,
        });
        m.inputs.push(Port {
            id: 1,
            name: "a".into(),
            width: 4,
            dir: Direction::In,
        });
        m.inputs.push(Port {
            id: 2,
            name: "b".into(),
            width: 4,
            dir: Direction::In,
        });
        m.nodes.push(Node::PrimaryInput { port: 0, width: 1 });
        m.nodes.push(Node::PrimaryInput { port: 1, width: 4 });
        m.nodes.push(Node::PrimaryInput { port: 2, width: 4 });
        m.nodes.push(Node::Gate {
            op: GateOp::Mux,
            operands: vec![0, 1, 2],
            width: 4,
            deps: DepSet::new(),
        });
        let n = annotate_casez_mux_if_gates(&mut m, &Default::default(), &mut rng(), 1.0);
        assert_eq!(n, 0);
        assert!(m.casez_mux_if_gates.is_empty());
    }

    #[test]
    fn sibling_marked_casez_mux_is_excluded() {
        // A CasezMux already marked by a sibling projection (artificial — no real
        // pass marks a CasezMux) is never also chained: the robustness exclusion.
        // Includes the eighth surface's `case_mux_if_gates`.
        let mut m = module_casez_mux_gate();
        m.case_mux_if_gates.insert(6);
        assert_eq!(
            annotate_casez_mux_if_gates(&mut m, &Default::default(), &mut rng(), 1.0),
            0
        );
        assert!(m.casez_mux_if_gates.is_empty());
    }

    #[test]
    fn param_env_module_is_skipped() {
        use crate::ir::ParamEnv;
        let mut m = module_casez_mux_gate();
        m.param_env = Some(ParamEnv {
            name: "W".into(),
            min: 2,
            max: 8,
            design_value: 4,
        });
        let n = annotate_casez_mux_if_gates(&mut m, &Default::default(), &mut rng(), 1.0);
        assert_eq!(n, 0, "parameterized modules are out of scope");
    }

    #[test]
    fn marking_leaves_identity_and_node_count_untouched() {
        // The mark is an emitter-surface annotation only: it adds no IR node and
        // does not change `canonical_module_signature`.
        let mut m = module_casez_mux_gate();
        let nodes_before = m.nodes.len();
        let sig_before = crate::metrics::canonical_module_signature(&m);
        annotate_casez_mux_if_gates(&mut m, &Default::default(), &mut rng(), 1.0);
        assert_eq!(m.nodes.len(), nodes_before, "no new IR node");
        assert_eq!(
            crate::metrics::canonical_module_signature(&m),
            sig_before,
            "identity is unaffected by the emitter-surface mark"
        );
    }

    #[test]
    fn marked_casez_mux_decodes_first_match_before_the_if_chain() {
        use crate::emit::to_sv;

        let mut module = module_casez_mux_gate();
        let base = to_sv(&module);
        assert!(base.contains("2'b0?: casez_mux_0 = a;"));
        assert!(base.contains("2'b1?: casez_mux_0 = b;"));
        assert!(base.contains("default: casez_mux_0 = 4'h0;"));

        module.casez_mux_if_gates.insert(6);
        let source = to_sv(&module);
        assert!(source.contains("casez (sel)"));
        assert!(source.contains("2'b0?: __anvil_casez_arm_6 = 2'd1;"));
        assert!(source.contains("2'b1?: __anvil_casez_arm_6 = 2'd2;"));
        assert!(source.contains("default: __anvil_casez_arm_6 = 2'd0;"));
        assert!(source.contains("if (__anvil_casez_arm_6 == 2'd1) casez_mux_0 = a;"));
        assert!(source.contains("else if (__anvil_casez_arm_6 == 2'd2) casez_mux_0 = b;"));
        assert!(source.contains("else casez_mux_0 = 4'h0;"));
        assert!(source.contains("assign y = casez_mux_0;"));

        module.inputs[0].name = "__anvil_casez_arm_6".into();
        let renamed = to_sv(&module);
        assert!(renamed.contains("casez (__anvil_casez_arm_6)"));
        assert!(renamed.contains("logic [1:0] __anvil_casez_arm__6;"));
    }

    #[test]
    fn if_chain_qualifiers_require_disjoint_conditions() {
        use crate::config::IfChainQualifier;

        let mut module = module_casez_mux_gate();
        module.casez_mux_if_gates.insert(6);
        let unqualified = crate::emit::to_sv(&module);
        for (qualifier, keyword) in [
            (IfChainQualifier::Unique, "unique"),
            (IfChainQualifier::Priority, "priority"),
            (IfChainQualifier::Unique0, "unique0"),
        ] {
            module.if_chain_qualifier = qualifier;
            let source = crate::emit::to_sv(&module);
            assert_ne!(source, unqualified);
            assert_eq!(
                source.replacen(&format!("{keyword} if ("), "if (", 1),
                unqualified
            );
            assert_eq!(
                crate::metrics::compute(&module)
                    .if_chain_qualifiers_by_kind
                    .get(keyword),
                Some(&1)
            );
        }

        // Both raw patterns now match the same selectors. The decoder still
        // chooses one ordinal before the qualified conditions are evaluated.
        module.nodes[5] = Node::Constant { value: 1, width: 2 };
        let overlap = crate::emit::to_sv(&module);
        assert!(overlap.contains("2'b0?: __anvil_casez_arm_6 = 2'd1;"));
        assert!(overlap.contains("2'b0?: __anvil_casez_arm_6 = 2'd2;"));
        assert!(overlap.contains("unique0 if (__anvil_casez_arm_6 == 2'd1)"));
        assert!(overlap.contains("else if (__anvil_casez_arm_6 == 2'd2)"));
        assert_eq!(
            crate::metrics::compute(&module)
                .if_chain_qualifiers_by_kind
                .get("unique0"),
            Some(&1)
        );

        let mut static_module = module_static_casez_mux_gate();
        static_module.casez_mux_if_gates.insert(6);
        static_module.if_chain_qualifier = IfChainQualifier::Unique;
        assert!(!crate::emit::to_sv(&static_module).contains("unique if"));
        assert!(crate::metrics::compute(&static_module)
            .if_chain_qualifiers_by_kind
            .is_empty());
    }
}
