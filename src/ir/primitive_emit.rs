//! Shared selection of primitive declarations for emission and metrics.

use super::{GateOp, Module, Node, NodeId};
use std::collections::BTreeSet;

impl Module {
    /// Yield the gate ID, primitive keyword and number of scalar instances.
    pub(crate) fn emitted_gate_primitives(
        &self,
    ) -> impl Iterator<Item = (NodeId, &'static str, u32)> + '_ {
        let nodes = if self.gate_primitives && self.param_env.is_none() {
            self.nodes.as_slice()
        } else {
            &[]
        };
        let mut projected = BTreeSet::new();
        if !nodes.is_empty() {
            projected.extend(self.function_emit_gates.iter().copied());
            projected.extend(self.task_emit_gates.iter().copied());
            for (root, interior) in &self.cone_function_gates {
                projected.insert(*root);
                projected.extend(interior.iter().copied());
            }
            for (leader, partners) in &self.multi_output_task_groups {
                projected.insert(*leader);
                projected.extend(partners.iter().copied());
            }
        }
        nodes.iter().enumerate().filter_map(move |(index, node)| {
            let Node::Gate { op, width, .. } = node else {
                return None;
            };
            let keyword = match op {
                GateOp::And => "and",
                GateOp::Or => "or",
                GateOp::Xor => "xor",
                GateOp::Not => "not",
                _ => return None,
            };
            let id = index as NodeId;
            (!projected.contains(&id)).then_some((id, keyword, *width))
        })
    }
}
