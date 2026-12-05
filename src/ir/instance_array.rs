//! The instance groups shared by emission and structural introspection.

use super::{Instance, InstanceId, InstanceRole, Module, Node, PortId};
use std::collections::{BTreeMap, BTreeSet};

impl Module {
    /// Partition the finalized instances into scalar declarations and arrays.
    /// A named port can be left open for an entire array, or wired for every
    /// element. Mixed open and wired ports require separate declarations.
    /// Defparam bindings use scalar scopes supported by the downstream tools.
    pub(crate) fn emitted_instance_groups(&self) -> impl Iterator<Item = &[Instance]> {
        let mut wired_outputs = BTreeMap::<InstanceId, BTreeSet<PortId>>::new();
        if self.instance_arrays && self.instances.len() > 1 {
            for node in &self.nodes {
                if let Node::InstanceOutput { instance, port, .. } = node {
                    wired_outputs.entry(*instance).or_default().insert(*port);
                }
            }
        }
        self.instances.chunk_by(move |left, right| {
            self.instance_arrays
                && left.role != InstanceRole::NoPortChild
                && right.role != InstanceRole::NoPortChild
                && left.module == right.module
                && left.param_bindings == right.param_bindings
                && self.defparam_bindings(left).is_empty()
                && wired_outputs.get(&left.id) == wired_outputs.get(&right.id)
        })
    }

    /// HDL names of the array elements, keyed by their original logical names.
    pub(crate) fn array_element_names(&self) -> BTreeMap<String, String> {
        self.emitted_instance_groups()
            .filter(|group| group.len() > 1)
            .flat_map(|group| {
                let name = &group[0].name;
                group
                    .iter()
                    .rev()
                    .enumerate()
                    .map(move |(index, member)| (member.name.clone(), format!("{name}[{index}]")))
            })
            .collect()
    }
}
