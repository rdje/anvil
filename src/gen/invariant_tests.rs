use super::Generator;
use crate::config::{Config, ConstructionStrategy, FactorizationLevel, IdentityMode};
use crate::ir::validate::{validate, validate_design};
use crate::ir::{Design, Module};
use std::collections::BTreeMap;
use std::fmt::Display;

impl Generator {
    pub(super) fn check_module_ir(&mut self, boundary: &'static str, module: &Module) {
        self.check_ir(boundary, &module.name, || validate(module));
    }

    pub(super) fn check_design_ir(&mut self, boundary: &'static str, design: &Design) {
        self.check_ir(boundary, &design.top, || validate_design(design));
    }

    fn check_ir<E: Display>(
        &mut self,
        boundary: &'static str,
        name: &str,
        validate: impl FnOnce() -> Result<(), E>,
    ) {
        if let Some(boundaries) = &mut self.checked_ir_boundaries {
            validate().unwrap_or_else(|error| {
                panic!("seed {}, {name}, {boundary}: {error}", self.cfg.seed);
            });
            *boundaries.entry(boundary).or_default() += 1;
        }
    }
}

fn sample_config(seed: u64) -> Config {
    let strategies = [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ];
    let narrow = seed.is_multiple_of(2);
    Config {
        seed,
        min_inputs: 3,
        max_inputs: 5,
        min_outputs: 4,
        max_outputs: 6,
        min_width: 1,
        max_width: if narrow { 1 } else { 6 },
        max_depth: 4,
        max_nodes_per_module: 160,
        max_flops_per_module: 8,
        flop_prob: if narrow { 0.8 } else { 0.2 },
        construction_strategy: strategies[seed as usize % strategies.len()],
        identity_mode: IdentityMode::NodeId,
        factorization_level: FactorizationLevel::EGraph,
        bisimulation_flop_merge: true,
        multi_clock_prob: 0.5,
        aggregate_prob: 0.75,
        soft_union_slice_prob: 0.35,
        function_emit_prob: 0.35,
        generate_loop_emit_prob: 0.35,
        task_emit_prob: 0.35,
        multi_output_task_emit_prob: 0.35,
        cone_function_emit_prob: 0.35,
        mux_if_emit_prob: 0.35,
        case_mux_if_emit_prob: 0.35,
        casez_mux_if_emit_prob: 0.35,
        nested_generate_loop_emit_prob: 0.35,
        unique_case_prob: 0.35,
        priority_case_prob: 0.35,
        ..Config::default()
    }
}

fn combine_checks(total: &mut BTreeMap<&'static str, usize>, generator: Generator) {
    for (boundary, count) in generator.checked_ir_boundaries.expect("checks enabled") {
        *total.entry(boundary).or_default() += count;
    }
}

#[test]
fn generated_ir_validates_at_pass_boundaries() {
    let mut total = BTreeMap::new();
    let mut compacted = 0;
    let mut shared_gates = 0;
    let mut shared_flops = 0;
    let mut clocked = 0;
    let mut packed = 0;
    let mut parameterized = 0;
    let mut functions = 0;
    for seed in 1..=15 {
        let cfg = sample_config(seed);
        let mut generator = Generator::new(cfg.clone());
        generator.checked_ir_boundaries = Some(BTreeMap::new());
        let module = generator.generate_module();
        compacted += module.nodes_compacted;
        shared_gates += module.semantic_gates_merged;
        shared_flops += module.flops_merged;
        clocked += usize::from(module.clock_domains.len() > 1);
        packed += usize::from(module.aggregate_layout.is_some());
        functions += module.function_emit_gates.len();
        combine_checks(&mut total, generator);

        let mut generator = Generator::new(Config {
            min_hierarchy_depth: 2,
            max_hierarchy_depth: 2,
            min_child_instances_per_module: 2,
            max_child_instances_per_module: 2,
            hierarchy_module_dedup: true,
            hierarchy_semantic_module_dedup: true,
            hierarchy_sequential_module_dedup: true,
            width_parameterization_prob: 0.3,
            ..cfg
        });
        generator.checked_ir_boundaries = Some(BTreeMap::new());
        let design = generator.generate_design();
        for module in &design.modules {
            parameterized += usize::from(module.param_env.is_some());
        }
        combine_checks(&mut total, generator);
    }

    for boundary in [
        "completed module construction",
        "initial exact fold",
        "initial associative flattening",
        "initial mixed constant fold",
        "gate sharing",
        "associative flattening after gate sharing",
        "mixed constant fold after gate sharing",
        "state sharing and compaction",
        "final module ports",
        "design hierarchy bindings",
        "design structural deduplication",
        "design semantic deduplication",
        "design sequential deduplication",
        "design parameter widths",
    ] {
        assert!(total.contains_key(boundary), "unchecked {boundary}");
    }
    for lane in ["module", "design"] {
        for phase in [
            "clock domains",
            "aggregate ports",
            "union soft",
            "function emission",
            "generate loop",
            "task emission",
            "multi-output task",
            "cone function",
            "mux if",
            "case mux if",
            "casez mux if",
            "nested generate loop",
            "case qualifiers",
        ] {
            let boundary = format!("{lane} {phase}");
            assert!(
                total.contains_key(boundary.as_str()),
                "unchecked {boundary}"
            );
        }
    }
    assert!(compacted > 0, "node compaction did no work");
    assert!(shared_gates > 0, "combinational sharing did no work");
    assert!(shared_flops > 0, "exact state sharing did no work");
    assert!(clocked > 0, "multi-clock promotion did no work");
    assert!(packed > 0, "packed-port projection did no work");
    assert!(parameterized > 0, "width parameterization did no work");
    assert!(functions > 0, "function projection did no work");
    eprintln!(
        "{} boundaries, {} checks, {shared_gates} shared gates, {shared_flops} shared flops, \
         {compacted} compacted nodes, {clocked} multi-clock modules, \
         {packed} packed modules, {parameterized} parameterized modules, {functions} function marks",
        total.len(),
        total.values().sum::<usize>()
    );
}

#[test]
#[should_panic(expected = "injected drive: output port 0 is driven by undefined node")]
fn boundary_check_reports_a_broken_drive() {
    let mut generator = Generator::new(Config::default());
    generator.checked_ir_boundaries = Some(BTreeMap::new());
    let mut module = Module::default();
    module.drives.push((0, u32::MAX));
    generator.check_module_ir("injected drive", &module);
}
