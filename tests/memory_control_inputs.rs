//! A generated memory's control inputs come from an exposed input, at every level.
//!
//! A parent's routes for a child input draw on its own logic, and a helper's input could be
//! tied to a constant. So over 256 vectors, 19 of 27 memories in `all-live` never returned a
//! written value, against 0 of 15 in `motif-max`, whose ports reach the top. A memory's write
//! enable and addresses decide whether it does anything, so they are exposed, and its write
//! data keeps its route.

use anvil::config::MemoryForm;
use anvil::ir::{validate::validate_design, InstanceRole, MemKind, Node};
use anvil::{Config, Generator};
use std::collections::{BTreeSet, HashMap};

fn hierarchical_memory_config(seed: u64) -> Config {
    Config {
        seed,
        memory_prob: 0.35,
        min_hierarchy_depth: 2,
        max_hierarchy_depth: 2,
        min_child_instances_per_module: 2,
        max_child_instances_per_module: 2,
        // These are the routes that left a memory's ports on logic that never moved.
        hierarchy_sibling_route_prob: 0.5,
        hierarchy_child_input_cone_prob: 0.5,
        hierarchy_parent_flop_prob: 0.3,
        // A helper instance inside a parent's cone binds its inputs through its own path.
        hierarchy_parent_cone_instance_prob: 0.5,
        max_parent_cone_instances_per_module: 2,
        ..Config::default()
    }
}

#[test]
fn every_memory_control_input_is_driven_by_an_input_of_its_parent() {
    let (mut checked, mut helper_checked, mut memories, mut wdata_routed) = (0, 0, 0, 0);
    for seed in 0..48 {
        let design = Generator::new(hierarchical_memory_config(seed)).generate_design();
        let by_name: HashMap<&str, _> = design
            .modules
            .iter()
            .map(|m| (m.name.as_str(), m))
            .collect();
        for parent in &design.modules {
            for instance in &parent.instances {
                let child = by_name[instance.module.as_str()];
                memories += usize::from(!child.memories.is_empty());
                for (port, node) in &instance.inputs {
                    let name = &child
                        .inputs
                        .iter()
                        .find(|input| input.id == *port)
                        .expect("a bound input exists on the child")
                        .name;
                    let suffix = name.rsplit("__").next().unwrap();
                    if matches!(suffix, "we" | "waddr" | "raddr") {
                        checked += 1;
                        helper_checked += usize::from(instance.role == InstanceRole::ParentCone);
                        assert!(
                            matches!(parent.nodes[*node as usize], Node::PrimaryInput { .. }),
                            "seed {seed}: {} drives {}.{name} from {:?}",
                            parent.name,
                            instance.name,
                            parent.nodes[*node as usize]
                        );
                    }
                    if suffix == "wdata"
                        && !matches!(parent.nodes[*node as usize], Node::PrimaryInput { .. })
                    {
                        wdata_routed += 1;
                    }
                }
            }
        }
    }
    println!(
        "{memories} memory children, {checked} control inputs ({helper_checked} on helpers), \
         {wdata_routed} routed wdata"
    );
    assert!(
        memories > 4,
        "only {memories} memory children were generated"
    );
    assert!(checked > 12, "only {checked} control inputs were read");
    assert!(
        helper_checked > 4,
        "only {helper_checked} control inputs on a parent-cone helper were read"
    );
    // The point of keeping `wdata` routed: cross-module driving of a memory still happens.
    assert!(
        wdata_routed > 0,
        "no memory's write data came from its parent's logic"
    );
}

#[test]
fn generated_memory_forms_expose_their_controls_through_nested_hierarchy() {
    for (form, kind, controls) in [
        (
            MemoryForm::AsyncRead,
            MemKind::AsyncRead,
            &["we", "waddr", "raddr"][..],
        ),
        (
            MemoryForm::ByteWrite,
            MemKind::ByteWrite,
            &["we", "waddr", "raddr", "byte_en"][..],
        ),
        (
            MemoryForm::TrueDualPort,
            MemKind::TrueDualPort,
            &["we_a", "we_b", "addr_a", "addr_b"][..],
        ),
    ] {
        let mut cfg = hierarchical_memory_config(42);
        cfg.memory_form = form;
        cfg.memory_prob = 1.0;
        cfg.min_width = 24;
        cfg.max_width = 24;
        cfg.min_outputs = 2;
        cfg.max_outputs = 2;
        cfg.max_depth = 2;
        cfg.validate().unwrap();
        let design = Generator::new(cfg).generate_design();
        validate_design(&design).unwrap();
        let by_name: HashMap<_, _> = design
            .modules
            .iter()
            .map(|m| (m.name.as_str(), m))
            .collect();
        assert!(design
            .modules
            .iter()
            .any(|m| m.memories.iter().any(|mem| mem.kind == kind)));

        let mut seen = BTreeSet::new();
        for parent in &design.modules {
            for instance in &parent.instances {
                let child = by_name[instance.module.as_str()];
                for &(port, node) in &instance.inputs {
                    let input = child.input_port(port).unwrap();
                    let suffix = input.name.rsplit("__").next().unwrap();
                    if controls.contains(&suffix) {
                        assert!(matches!(
                            parent.nodes[node as usize],
                            Node::PrimaryInput { .. }
                        ));
                        seen.insert(suffix);
                    }
                }
            }
        }
        assert_eq!(seen, controls.iter().copied().collect());
        let top = by_name[design.top.as_str()];
        for &control in controls {
            assert!(top
                .inputs
                .iter()
                .any(|input| input.name.rsplit("__").next() == Some(control)));
        }
    }
}
