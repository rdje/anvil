//! Deterministic generated cases for the public config and DUT interfaces.

use anvil::config::{
    knob_catalog, resolve_config, ConfigError, ConstructionStrategy, HierarchyChildSourceMode,
    KnobInfo, Overrides, SvVersion,
};
use anvil::downstream::generate_dut_artifact;
use anvil::Config;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde_json::{json, Value};

const CONFIG_SAMPLE_SEED: u64 = 0x0041_4e56_494c;

fn probability_knobs() -> impl Iterator<Item = KnobInfo> {
    knob_catalog()
        .into_iter()
        .filter(|knob| knob.validation == "[0.0, 1.0]")
}

fn small_config(case: usize, rng: &mut ChaCha8Rng) -> Config {
    let strategies = [
        ConstructionStrategy::Sequential,
        ConstructionStrategy::Shuffled,
        ConstructionStrategy::Interleaved,
    ];
    let targets = [SvVersion::Sv2012, SvVersion::Sv2017, SvVersion::Sv2023];
    let min_inputs = rng.gen_range(1..=3);
    let min_outputs = rng.gen_range(1..=2);
    let min_width = rng.gen_range(1..=4);
    let mut cfg = Config {
        seed: rng.gen(),
        min_inputs,
        max_inputs: min_inputs + rng.gen_range(0..=2),
        min_outputs,
        max_outputs: min_outputs + rng.gen_range(0..=2),
        min_width,
        max_width: [4, 8, 16, 33, 65][case % 5],
        max_depth: rng.gen_range(1..=4),
        max_nodes_per_module: 160,
        max_flops_per_module: 4,
        flop_prob: rng.gen_range(0.0..=0.4),
        share_prob: rng.gen_range(0.0..=1.0),
        constant_prob: rng.gen_range(0.0..=0.25),
        construction_strategy: strategies[case % strategies.len()],
        sv_version: targets[(case / 3) % targets.len()],
        ..Config::default()
    };
    match case % 4 {
        0 => {}
        1 => {
            cfg.hierarchy_depth = 1;
            cfg.num_leaf_modules = 2;
            cfg.num_child_instances = 2;
        }
        mode => {
            cfg.min_hierarchy_depth = 2;
            cfg.max_hierarchy_depth = 2;
            cfg.min_child_instances_per_module = 1;
            cfg.max_child_instances_per_module = 2;
            if mode == 3 {
                cfg.hierarchy_child_source_mode = HierarchyChildSourceMode::OnDemand;
            }
        }
    }
    cfg
}

#[test]
fn generated_configs_round_trip_and_emit_valid_duts() {
    let probabilities: Vec<_> = probability_knobs().collect();
    assert!(
        probabilities.len() >= 12,
        "exercise each shape and strategy"
    );
    let mut rng = ChaCha8Rng::seed_from_u64(CONFIG_SAMPLE_SEED);
    let values = [0.0, 0.25, 0.5, 1.0];
    for (case, knob) in probabilities.iter().enumerate() {
        let cfg = small_config(case, &mut rng);
        let seed = cfg.seed;
        let value = values[(case / 4) % values.len()];
        let context = format!("case {case}, seed {seed}, {}={value}", knob.name);
        let mut original = serde_json::to_value(&cfg).expect("serialize config");
        original[&knob.name] = json!(value);
        let parsed: Config = serde_json::from_str(&original.to_string())
            .unwrap_or_else(|error| panic!("{context}: decode failed: {error}"));
        assert_eq!(
            serde_json::to_value(&parsed).expect("serialize decoded config"),
            original,
            "{context}: round trip"
        );

        let resolved = resolve_config(parsed, None, &Overrides::default(), seed)
            .unwrap_or_else(|error| panic!("{context}: valid configuration rejected: {error}"));
        let (kind, top, rtl) = generate_dut_artifact(&resolved)
            .unwrap_or_else(|error| panic!("{context}: DUT generation failed: {error}"));
        assert_eq!(kind, if case % 4 == 0 { "module" } else { "design" });
        assert!(
            rtl.lines().any(|line| line
                .strip_prefix("module ")
                .and_then(|declaration| declaration.split_whitespace().next())
                == Some(top.as_str())),
            "{context}: top must identify an emitted module"
        );
    }
}

#[test]
fn generated_invalid_configs_fail_before_dut_construction() {
    let defaults = serde_json::to_value(Config::default()).expect("serialize defaults");
    for (field, value) in [
        ("max_inputs", json!(1)),
        ("min_outputs", json!(5)),
        ("min_width", json!(33)),
        ("min_width", json!(0)),
        ("max_depth", json!(0)),
        ("min_gate_arity", json!(1)),
        ("num_child_instances", json!(1)),
    ] {
        let mut json = defaults.clone();
        json[field] = value;
        let cfg: Config = serde_json::from_value(json.clone()).expect("valid JSON shape");
        let Err(error) = generate_dut_artifact(&cfg) else {
            panic!("{field}={}: invalid config accepted", json[field]);
        };
        assert!(error.is::<ConfigError>(), "{field}: {error}");
    }

    for knob in probability_knobs() {
        for value in [-f64::EPSILON, 1.0 + f64::EPSILON] {
            let mut json = defaults.clone();
            json[&knob.name] = json!(value);
            let cfg: Config = serde_json::from_value(json).expect("valid JSON shape");
            let Err(error) = generate_dut_artifact(&cfg) else {
                panic!("{}={value}: invalid probability accepted", knob.name);
            };
            assert!(
                matches!(error.downcast_ref::<ConfigError>(),
                    Some(ConfigError::Probability { name, value: reported })
                    if *name == knob.name && *reported == value),
                "{}={value}: expected a probability error, got {error}",
                knob.name
            );
        }
    }
}

#[test]
fn config_json_rejects_mismatched_field_types() {
    let defaults = serde_json::to_value(Config::default()).expect("serialize defaults");
    for knob in knob_catalog() {
        let mut json = defaults.clone();
        json[&knob.name] = if knob.ty == "boolean" {
            Value::String("invalid boolean".to_string())
        } else {
            Value::Bool(false)
        };
        assert!(
            serde_json::from_str::<Config>(&json.to_string()).is_err(),
            "{} of type {} accepted a mismatched value",
            knob.name,
            knob.ty
        );
    }
}
