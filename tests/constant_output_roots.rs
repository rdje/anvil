//! A top output is not a literal behind a name, which is what Rule 9 exists to prevent.
//!
//! The repair and the census both used to see only `assign o_N = <literal>;`. A `CaseMux`
//! with a constant selector and a literal arm prints as `assign case_mux_0 = <literal>;`
//! with `assign o_0 = case_mux_0;` after it, and its dependencies came from arms it can
//! never select. Seeds 2, 96 and 171 at default knobs were the three that did this.

use anvil::emit;
use anvil::ir::{GateOp, Node};
use anvil::{Config, Generator};
use std::collections::HashMap;

/// Follow plain `assign a = b;` chains from each output, and return any that end at a literal.
fn outputs_that_are_literals(sv: &str) -> Vec<(String, String)> {
    let mut drives: HashMap<&str, &str> = HashMap::new();
    let mut outputs = Vec::new();
    for line in sv.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("assign ") {
            if let Some((name, value)) = rest.trim_end_matches(';').split_once(" = ") {
                drives.insert(name.trim(), value.trim());
            }
        }
        if line.starts_with("output ") {
            let name = line.trim_end_matches(',').rsplit(' ').next().unwrap();
            outputs.push(name);
        }
    }
    assert!(!outputs.is_empty(), "the outputs were not read:\n{sv}");
    let is_name = |text: &str| text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    // A whole literal: an expression that merely starts with one is not.
    let is_literal = |text: &str| {
        !text.contains(' ')
            && text.split_once('\'').is_some_and(|(width, _)| {
                !width.is_empty() && width.bytes().all(|b| b.is_ascii_digit())
            })
    };
    let mut literal = Vec::new();
    for output in outputs {
        let mut at = output;
        for _ in 0..64 {
            match drives.get(at) {
                Some(next) if is_literal(next) => {
                    literal.push((output.to_string(), (*next).to_string()));
                    break;
                }
                Some(next) if is_name(next) => at = next,
                _ => break,
            }
        }
    }
    literal
}

fn module_text(seed: u64) -> String {
    let mut generator = Generator::new(Config {
        seed,
        ..Config::default()
    });
    emit::to_sv(&generator.generate_module())
}

/// The reader itself must be able to find what it looks for.
#[test]
fn the_reader_finds_a_literal_behind_names() {
    let sv = "output logic [7:0] o_0,\noutput logic o_1\noutput logic [4:0] o_2\nassign a = 8'h5a;\nassign b = a;\nassign o_0 = b;\nassign o_1 = c;\nassign o_2 = 5'hc & d;\n";
    assert_eq!(
        outputs_that_are_literals(sv),
        vec![("o_0".to_string(), "8'h5a".to_string())]
    );
}

/// The three seeds that did this, and a run of others.
#[test]
fn no_default_output_is_a_literal_behind_a_name() {
    for seed in [2, 96, 171].into_iter().chain(0..32) {
        let found = outputs_that_are_literals(&module_text(seed));
        assert!(found.is_empty(), "seed {seed}: {found:?}");
    }
}

#[test]
fn repaired_outputs_keep_the_delayed_candidate_and_replace_the_inactive_one() {
    let mut generator = Generator::new(Config {
        seed: 42,
        comb_mux_prob: 1.0,
        comb_mux_encoding_prob: 1.0,
        min_mux_arms: 2,
        max_mux_arms: 2,
        gate_struct_weight: 8,
        gate_bitwise_weight: 0,
        gate_arith_weight: 0,
        gate_compare_weight: 0,
        gate_reduce_weight: 0,
        gate_shift_weight: 0,
        min_inputs: 1,
        max_inputs: 2,
        min_width: 1,
        max_width: 2,
        constant_prob: 0.0,
        terminal_reuse_prob: 1.0,
        ..Config::default()
    });
    let module = generator.generate_module();
    let root = |name| {
        let output = module
            .outputs
            .iter()
            .find(|port| port.name == name)
            .unwrap();
        let (_, node) = module
            .drives
            .iter()
            .find(|(id, _)| *id == output.id)
            .unwrap();
        &module.nodes[*node as usize]
    };
    let Node::Gate {
        op: GateOp::Slice { hi: 0, lo: 0 },
        operands,
        ..
    } = root("o_2")
    else {
        panic!("the inactive repair candidate should be replaced by an input slice");
    };
    let Node::PrimaryInput { port, .. } = module.nodes[operands[0] as usize] else {
        panic!("the replacement slice should read a primary input");
    };
    assert_eq!(
        module
            .inputs
            .iter()
            .find(|input| input.id == port)
            .unwrap()
            .name,
        "i_0"
    );
    assert!(matches!(
        root("o_3"),
        Node::Gate {
            op: GateOp::Mux,
            ..
        }
    ));
}
