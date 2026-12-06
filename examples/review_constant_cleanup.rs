//! Inspect ANVIL's exact cleanup on the finished graphs in a constant gate census.
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anvil::ir::{compact::fold_proven_gates, Module, Node, NodeId};
use anvil::{Config, Generator};
use anyhow::{ensure, Context, Result};
use serde::Deserialize;

#[derive(Deserialize)]
struct Report {
    designs: Vec<Design>,
}

#[derive(Deserialize)]
struct Design {
    seed: u64,
    signals: BTreeMap<String, Signal>,
}

#[derive(Deserialize)]
struct Signal {
    kind: String,
    width: u32,
    verdict: String,
    value: Option<String>,
}

fn collect_cone(
    module: &Module,
    node: NodeId,
    visited: &mut BTreeSet<NodeId>,
    endpoints: &mut BTreeMap<(bool, u32), u32>,
) {
    if !visited.insert(node) {
        return;
    }
    match &module.nodes[node as usize] {
        Node::Gate { operands, .. } => {
            for &operand in operands {
                collect_cone(module, operand, visited, endpoints);
            }
        }
        Node::PrimaryInput { port, width } => {
            endpoints.insert((false, *port), *width);
        }
        Node::FlopQ { flop, width } => {
            endpoints.insert((true, *flop), *width);
        }
        Node::Constant { .. } => {}
        _ => unreachable!("the census accepts flat modules with ordinary flops"),
    }
}

fn emitted_gate_names<'a>(source: &'a str, signals: &BTreeMap<String, Signal>) -> Vec<&'a str> {
    // Default emission declares gate wires in node order, including procedural gates.
    source
        .lines()
        .filter_map(|line| {
            let mut words = line.trim().strip_suffix(';')?.split_whitespace();
            if !matches!(words.next()?, "logic" | "wire") {
                return None;
            }
            let name = words.last()?;
            signals
                .get(name)
                .filter(|signal| signal.kind != "output")
                .map(|_| name)
        })
        .collect()
}

fn review(design: &Design, directory: &Path) -> Result<()> {
    let seed = design.seed;
    let config = Config {
        seed,
        ..Config::default()
    };
    let module = Generator::new(config.clone()).generate_module();
    let source = anvil::emit::to_sv_versioned(&module, config.sv_version);
    let measured = directory.join(format!("seed-{seed}/input.sv"));
    ensure!(
        source.as_bytes() == std::fs::read(&measured)?,
        "regenerated seed {seed} differs from {}",
        measured.display()
    );

    let gate_names = emitted_gate_names(&source, &design.signals);
    let gates = module
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| matches!(node, Node::Gate { .. }));
    let gate_count = design
        .signals
        .values()
        .filter(|signal| signal.kind != "output")
        .count();
    ensure!(
        gate_names.len() == gate_count
            && gate_names.iter().collect::<BTreeSet<_>>().len() == gate_count
            && gates.clone().count() == gate_count,
        "seed {seed} gate inventories differ"
    );

    let mut cleaned = module.clone();
    let changes = fold_proven_gates(&mut cleaned);
    eprintln!("Seed {seed}: {changes} cleanup simplifications");
    for ((id, node), name) in gates.zip(gate_names) {
        let signal = &design.signals[name];
        ensure!(
            signal.width == node.width(),
            "seed {seed} width mismatch at {name}"
        );
        let mut folded = false;
        if let Node::Constant { value, .. } = cleaned.nodes[id] {
            let proved = signal
                .value
                .as_deref()
                .map(|bits| u128::from_str_radix(bits, 2));
            ensure!(
                signal.verdict == "constant" && proved.transpose()? == Some(value),
                "seed {seed} fold does not match the SAT verdict for {name}"
            );
            folded = true;
        }
        if signal.verdict == "constant" {
            let mut visited = BTreeSet::new();
            let mut endpoints = BTreeMap::new();
            collect_cone(&module, id as NodeId, &mut visited, &mut endpoints);
            let support_bits = endpoints.values().sum::<u32>();
            println!(
                "{seed}\t{name}\t{}\t{}\t{support_bits}\t{}\t{folded}",
                signal.width,
                endpoints.len(),
                visited.len()
            );
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .context("provide the census report.json path")?;
    let path = Path::new(&path);
    let directory = path
        .parent()
        .context("the report needs a parent directory")?;
    let report: Report = serde_json::from_slice(&std::fs::read(path)?)?;
    println!("seed\tgate\twidth\tendpoints\tsupport_bits\tcone_nodes\tliteral_on_rerun");
    for design in &report.designs {
        review(design, directory)?;
    }
    Ok(())
}
