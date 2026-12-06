//! Resolve a structural request and describe one ordinary DUT generation.

use super::{design_document_at, module_document_at, IntrospectionDocument};
use crate::config::{resolve_config, Config, ConfigError, MemoryForm, Overrides};
use crate::emit;
use crate::gen::Generator;
use crate::ir::{MemKind, Module};
use crate::metrics::Metrics;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use thiserror::Error;

const PREVIEW_NODE_BUDGET: u32 = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FsmOutput {
    Moore,
    Mealy,
}

/// Optional motif, dimensions and measured bounds for one preview.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TargetRequest {
    pub seed: u64,
    pub memory_form: Option<MemoryForm>,
    pub fsm_output: Option<FsmOutput>,
    pub hierarchy: bool,
    pub stateful_logic: bool,
    pub output_width: Option<u32>,
    pub num_outputs: Option<u32>,
    pub max_gates: Option<usize>,
    pub max_gate_depth: Option<u32>,
    pub min_fanout: Option<usize>,
}

#[derive(Debug, Error)]
pub enum TargetError {
    #[error("{0}")]
    IncompatibleShape(&'static str),
    #[error(transparent)]
    Config(#[from] ConfigError),
}

#[derive(Debug, Clone, Serialize)]
pub struct TargetCheck {
    pub property: &'static str,
    pub requested: Value,
    pub observed: Value,
    pub met: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct TargetReport {
    pub target: TargetRequest,
    pub checks: Vec<TargetCheck>,
    pub introspection: IntrospectionDocument,
}

#[derive(Debug, Clone, Serialize)]
pub struct TargetPreview {
    pub report: TargetReport,
    pub systemverilog: String,
}

/// Translate structural goals into a validated ordinary DUT configuration.
pub fn resolve_target(target: &TargetRequest) -> Result<Config, TargetError> {
    let has_motif = target.memory_form.is_some() || target.fsm_output.is_some();
    if target.memory_form.is_some() && target.fsm_output.is_some() {
        return Err(TargetError::IncompatibleShape(
            "A standalone DUT can select one memory or FSM motif. Choose one motif.",
        ));
    }
    if target.hierarchy
        && (has_motif
            || target.stateful_logic
            || target.output_width.is_some()
            || target.num_outputs.is_some()
            || target.max_gates.is_some()
            || target.max_gate_depth.is_some()
            || target.min_fanout.is_some())
    {
        return Err(TargetError::IncompatibleShape(
            "The hierarchy target uses the deep-hierarchy preset. Use a standalone target for motif, dimension and gate bounds.",
        ));
    }
    if target.stateful_logic && !has_motif {
        return Err(TargetError::IncompatibleShape(
            "Stateful logic requires a memory or FSM target.",
        ));
    }

    let base = Config {
        max_nodes_per_module: PREVIEW_NODE_BUDGET,
        ..Config::default()
    };
    let overrides = Overrides {
        min_inputs: (!has_motif && !target.hierarchy).then_some(3),
        max_inputs: (!has_motif && !target.hierarchy).then_some(3),
        min_width: target.output_width,
        max_width: target.output_width,
        min_outputs: target.num_outputs,
        max_outputs: target.num_outputs,
        max_depth: target
            .max_gate_depth
            .map(|depth| depth.clamp(1, base.max_depth)),
        flop_prob: (!target.hierarchy).then_some(0.0),
        memory_prob: target.memory_form.map(|_| 1.0),
        memory_form: target.memory_form,
        fsm_prob: target.fsm_output.map(|_| 1.0),
        fsm_mealy_prob: (target.fsm_output == Some(FsmOutput::Mealy)).then_some(1.0),
        stateful_cone_prob: target.stateful_logic.then_some(1.0),
        ..Overrides::default()
    };
    let profile = target.hierarchy.then_some("deep-hierarchy");
    Ok(resolve_config(base, profile, &overrides, target.seed)?)
}

/// Generate one preview and compare its observed properties with the request.
pub fn preview_target(target: &TargetRequest) -> Result<TargetPreview, TargetError> {
    let cfg = resolve_target(target)?;
    let mut generator = Generator::new(cfg.clone());
    let (introspection, checks, systemverilog) = if target.hierarchy {
        let design = generator.generate_design();
        let sv = emit::to_sv_design_versioned(&design, cfg.sv_version);
        let doc = design_document_at(target.seed, &cfg, &design, 0, sv.len());
        let metrics = doc
            .introspection
            .design_metrics
            .as_ref()
            .expect("design metrics");
        let depth = metrics.realized_max_leaf_depth;
        let check = TargetCheck {
            property: "hierarchy_depth",
            requested: json!({"minimum": 2, "maximum": 3}),
            observed: json!(depth),
            met: (2..=3).contains(&depth),
        };
        (doc, vec![check], sv)
    } else {
        let module = generator.generate_module();
        let sv = emit::to_sv_versioned(&module, cfg.sv_version);
        let doc = module_document_at(target.seed, &cfg, &module, 0, sv.len());
        let metrics = doc
            .introspection
            .module_metrics
            .as_ref()
            .expect("module metrics");
        let checks = flat_checks(target, &module, metrics);
        (doc, checks, sv)
    };
    Ok(TargetPreview {
        report: TargetReport {
            target: target.clone(),
            checks,
            introspection,
        },
        systemverilog,
    })
}

fn flat_checks(target: &TargetRequest, module: &Module, metrics: &Metrics) -> Vec<TargetCheck> {
    let mut checks = Vec::new();
    if let Some(form) = target.memory_form {
        let observed = module.memories.first().map(|memory| match memory.kind {
            MemKind::SinglePort | MemKind::SimpleDualPort => MemoryForm::Legacy,
            MemKind::AsyncRead => MemoryForm::AsyncRead,
            MemKind::ByteWrite => MemoryForm::ByteWrite,
            MemKind::TrueDualPort => MemoryForm::TrueDualPort,
        });
        checks.push(TargetCheck {
            property: "memory_form",
            requested: json!(form),
            observed: json!(observed),
            met: module.memories.len() == 1 && observed == Some(form),
        });
    } else if let Some(output) = target.fsm_output {
        let observed = module.fsms.first().map(|fsm| {
            if fsm.is_mealy() {
                FsmOutput::Mealy
            } else {
                FsmOutput::Moore
            }
        });
        checks.push(TargetCheck {
            property: "fsm_output",
            requested: json!(output),
            observed: json!(observed),
            met: module.fsms.len() == 1 && observed == Some(output),
        });
    } else {
        let stateful_blocks = metrics.num_flops + metrics.num_memories + metrics.num_fsms;
        checks.push(TargetCheck {
            property: "stateful_blocks",
            requested: json!(0),
            observed: json!(stateful_blocks),
            met: stateful_blocks == 0,
        });
    }
    if target.stateful_logic {
        let minimum = match target.memory_form {
            Some(MemoryForm::AsyncRead) => 3,
            Some(MemoryForm::TrueDualPort) => 4,
            _ => 2,
        };
        let observed = metrics
            .gates_by_kind
            .get("xor")
            .copied()
            .unwrap_or_default();
        checks.push(TargetCheck {
            property: "stateful_xor_gates",
            requested: json!({"minimum": minimum}),
            observed: json!(observed),
            met: observed >= minimum,
        });
    }
    if let Some(width) = target.output_width {
        let widths: Vec<_> = module.outputs.iter().map(|port| port.width).collect();
        checks.push(TargetCheck {
            property: "output_width",
            requested: json!(width),
            observed: json!(widths),
            met: !widths.is_empty() && widths.iter().all(|&observed| observed == width),
        });
    }
    if let Some(count) = target.num_outputs {
        checks.push(TargetCheck {
            property: "num_outputs",
            requested: json!(count),
            observed: json!(metrics.num_outputs),
            met: metrics.num_outputs == count as usize,
        });
    }
    for (property, limit, observed) in [
        ("num_gates", target.max_gates, metrics.num_gates),
        (
            "gate_depth",
            target.max_gate_depth.map(|depth| depth as usize),
            metrics.max_gate_depth,
        ),
    ] {
        if let Some(maximum) = limit {
            checks.push(TargetCheck {
                property,
                requested: json!({"maximum": maximum}),
                observed: json!(observed),
                met: observed <= maximum,
            });
        }
    }
    if let Some(minimum) = target.min_fanout {
        checks.push(TargetCheck {
            property: "max_fanout",
            requested: json!({"minimum": minimum}),
            observed: json!(metrics.max_fanout),
            met: metrics.max_fanout >= minimum,
        });
    }
    checks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_recovers_exact_rtl_from_its_effective_config() {
        for request in [
            TargetRequest {
                seed: 7,
                memory_form: Some(MemoryForm::AsyncRead),
                stateful_logic: true,
                ..TargetRequest::default()
            },
            TargetRequest {
                seed: 7,
                fsm_output: Some(FsmOutput::Mealy),
                stateful_logic: true,
                ..TargetRequest::default()
            },
            TargetRequest {
                seed: 7,
                hierarchy: true,
                ..TargetRequest::default()
            },
            TargetRequest {
                seed: 7,
                output_width: Some(4),
                num_outputs: Some(2),
                ..TargetRequest::default()
            },
        ] {
            let preview = preview_target(&request).unwrap();
            assert!(preview.report.checks.iter().all(|check| check.met));
            let cfg = &preview.report.introspection.request.knobs;
            let mut generator = Generator::new(cfg.clone());
            let expected = if request.hierarchy {
                emit::to_sv_design_versioned(&generator.generate_design(), cfg.sv_version)
            } else {
                emit::to_sv_versioned(&generator.generate_module(), cfg.sv_version)
            };
            assert_eq!(preview.systemverilog, expected);
        }
    }

    #[test]
    fn unmet_target_keeps_the_generated_preview() {
        let request = TargetRequest {
            memory_form: Some(MemoryForm::AsyncRead),
            stateful_logic: true,
            max_gates: Some(0),
            ..TargetRequest::default()
        };
        let preview = preview_target(&request).unwrap();
        let limit = preview
            .report
            .checks
            .iter()
            .find(|check| check.property == "num_gates")
            .unwrap();
        assert_eq!(limit.requested, json!({"maximum": 0}));
        assert_eq!(limit.observed, json!(3));
        assert!(!limit.met);
        assert!(preview.systemverilog.contains("address_mix"));
    }

    #[test]
    fn incompatible_memory_and_fsm_targets_fail_during_resolution() {
        let request = TargetRequest {
            memory_form: Some(MemoryForm::AsyncRead),
            fsm_output: Some(FsmOutput::Mealy),
            ..TargetRequest::default()
        };
        assert!(matches!(
            resolve_target(&request),
            Err(TargetError::IncompatibleShape(_))
        ));
    }
}
