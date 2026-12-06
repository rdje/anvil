//! BUG-HUNT-ORCHESTRATION — the turnkey downstream bug-hunt loop.
//!
//! Implements the design from decision record
//! `docs/decisions/0018-bug-hunt-orchestration-loop.md`: a **thin
//! orchestrator** (not a new engine) that composes the already-existing
//! `anvil::downstream::validate` / `anvil::downstream::minimize` surfaces into
//! one deterministic fuzz → detect → minimize loop. Both the MCP `hunt` tool
//! (`BUG-HUNT-ORCHESTRATION.2c`) and the `anvil hunt` CLI subcommand (`.2d`)
//! are thin shims over [`run`] — the CLI is a shim over the same API, never a
//! superset (decision `0017`).
//!
//! This module (`.2b.1`) is the **library core**: the request/report types and
//! the loop, with **reject / warning** detection. It adds no detector and no
//! minimizer of its own — detection is `!ValidateReport.ok` (and `validate`'s
//! `first_tool_warning` already folds a warning into `ok == false`, so reject
//! and warning are one unified failure signal). The optional **cross-simulator
//! mismatch** detector (`anvil::diff_sim::run_agreement`, available since
//! `.2a`) and the on-disk **reproducer bundle** are folded in by `.2b.2`.
//!
//! Every field of [`HuntReport`] is a `SCHEMA-DERIVED` projection of
//! `ValidateReport` / `MinimizeReport` / `ToolInvocation` (decision `0017`'s
//! queryable gate) — no new computed truth and no behavioural oracle (decision
//! `0004`'s no-shadow-simulator ceiling).
//!
//! Reproducibility + sandboxing are inherited by composing through
//! `downstream::validate` / `minimize`: seeded ChaCha8 (no wall-clock / no
//! `thread_rng`), the fixed `AcceptanceTool` allow-list, a caller-set sandbox
//! root (never agent-supplied, decision `0004`), and the `MemGuard`
//! decline-under-pressure surfaced as `declined`. The whole sweep is itself
//! reproducible from `(base_seed, seeds, config, validate-options, minimize,
//! max_oracle_calls)`.

use crate::config::Config;
use crate::diff_sim::{run_agreement, DiffSimReport, DIFF_SIM_VECTORS};
use crate::divergence::{classify_report, DivergenceReport};
use crate::downstream::ToolNotRun;
use crate::downstream::{
    escape_for_double_quotes, generate_dut_artifact, introspect_dut_artifact, minimize,
    tool_verdict, validate, InvalidGeneratedArtifact, KnobReduction, MinimizeOptions,
    MinimizeReport, ToolInvocation, ToolVerdict, ValidateOptions, ValidateReport,
};
use crate::emit;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// One bug-hunt request: a deterministic seed sweep over a fixed knob profile,
/// validated against a chosen set of downstream tools, with optional
/// auto-minimization of each failure.
///
/// The per-seed downstream run is configured by [`ValidateOptions`] (the tool
/// allow-list, Yosys mode, memory ceilings, and the **caller-set** sandbox
/// root — never agent-supplied, decision `0004`); the hunt only adds the sweep
/// extent and the minimize policy on top.
#[derive(Debug, Clone)]
pub struct HuntRequest {
    /// First seed in the sweep.
    pub base_seed: u64,
    /// Number of consecutive seeds to fuzz (`base_seed .. base_seed + seeds`).
    pub seeds: u32,
    /// The knob profile every seed is generated under (the DUT `Config`).
    pub config: Config,
    /// How each seed is validated downstream (tools, Yosys mode, memory
    /// ceilings, sandbox root). Reused verbatim as the minimize oracle's
    /// options, so a minimized reproducer is gated by the *same* guardrails.
    pub validate: ValidateOptions,
    /// Auto-minimize each failure to a smaller reproducer (`true`) or report
    /// the failure as-found (`false`).
    pub minimize: bool,
    /// Per-failure ceiling on minimize oracle (`validate`) evaluations.
    pub max_oracle_calls: u32,
    /// Run the optional **cross-simulator agreement** check on each
    /// downstream-clean artifact (iverilog ↔ verilator post-reset trace
    /// compare via [`run_agreement`]). A mismatch is a finding with
    /// `detection == "cross_sim_mismatch"`. Friendly no-op when either
    /// simulator is absent. Default-off behaviour is `false`.
    pub diff_sim: bool,
    /// Classify each **finding** for **acceptance divergence**
    /// (`ACCEPTANCE-DIVERGENCE-HUNTING.2c`): when one selected tool accepted the
    /// same artifact another rejected/warned, the finding is a cross-tool
    /// divergence (`detection == "acceptance_divergence"`, with
    /// [`HuntFailure::divergence`] carrying the report). Computed from the tools
    /// `validate` already ran (no re-validation) via
    /// [`crate::divergence::classify_report`]. Comparison keeps the original
    /// artifact for disagreement and timeout findings. Defaults to `false`.
    pub divergence: bool,
    /// When set, emit a self-contained **reproducer bundle** directory
    /// `<bundle_root>/<run_id>/` per finding (`repro.sv`, `knobs.json`,
    /// `introspection.json`, `tool-logs/`, `hunt-verdict.json`, and a
    /// one-command `repro.sh`), and attach a [`HuntBundle`] ref to the
    /// [`HuntFailure`]. `None` ⇒ no on-disk bundle (the default in-memory
    /// hunt). **Caller-set, never agent-supplied** (decision `0004`): the MCP
    /// shim fixes this to a sandboxed per-run scope; the `anvil hunt` CLI
    /// human may direct it via `--out`.
    pub bundle_root: Option<PathBuf>,
}

/// The per-seed outcome line: clean, declined (memory guard), or a failure
/// (the failure detail is carried separately in [`HuntReport::failures`]).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HuntVerdict {
    pub seed: u64,
    /// Content-addressed `run_id` of the artifact for this `(seed, config)`.
    pub run_id: String,
    /// `true` iff the artifact was downstream-clean (every selected tool
    /// accepted it). A finding is `ok == false` with `declined == None`.
    pub ok: bool,
    /// Set iff the memory guard declined a tool spawn for this seed; the seed
    /// is neither clean nor a confirmed finding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declined: Option<String>,
    /// What `--diff-sim` did for this seed: whether it ran, the reason if not,
    /// and how many tokens it compared and masked. Absent when the check was
    /// not asked for, or the seed never reached it because a tool rejected the
    /// artifact first. `ok` says nothing about this, and a seed where the check
    /// did not run is still `ok`, so this is the only place to read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff_sim: Option<DiffSimReport>,
    /// Selected tools that were not run on this seed's artifact, and why. `ok`
    /// covers only the tools that ran. Off the wire when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools_not_run: Vec<ToolNotRun>,
}

/// The minimize result for one failure, projected from [`MinimizeReport`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HuntMinimized {
    /// Whether the original `(seed, knobs)` reproduced the failure at all.
    pub reproduced_initial: bool,
    /// Each knob the search reduced, in deterministic registry order.
    pub reductions: Vec<KnobReduction>,
    /// How many oracle (`validate`) evaluations the search spent.
    pub oracle_calls: u32,
    /// `true` iff the search stopped on the oracle-call ceiling.
    pub budget_exhausted: bool,
    /// Content-addressed `run_id` of the minimized reproducer.
    pub minimized_run_id: String,
    /// The smallest reproducing config found.
    pub minimized_config: Config,
}

impl HuntMinimized {
    /// Project a [`MinimizeReport`] into the report shape. `fallback_run_id`
    /// is used when the search did not reproduce (so there is no
    /// `final_validation` to read a `run_id` from — the minimized config then
    /// echoes the input, so its `run_id` equals the original).
    fn from_report(m: &MinimizeReport, fallback_run_id: &str) -> Self {
        let minimized_run_id = m
            .final_validation
            .as_ref()
            .map(|v| v.run_id.clone())
            .unwrap_or_else(|| fallback_run_id.to_string());
        Self {
            reproduced_initial: m.reproduced_initial,
            reductions: m.reductions.clone(),
            oracle_calls: m.oracle_calls,
            budget_exhausted: m.budget_exhausted,
            minimized_run_id,
            minimized_config: m.minimized_config.clone(),
        }
    }
}

/// Wire detection kind for a circuit that failed ANVIL's own IR validation.
pub(crate) const GENERATOR_INVALID_ARTIFACT: &str = "generator_invalid_artifact";

/// A classified finding from ANVIL's own validation or from a downstream run.
/// The rule diagnostic or tool verdict supplies the evidence for the finding.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HuntFailure {
    pub seed: u64,
    /// Content-addressed `run_id` of the failing artifact.
    pub run_id: String,
    /// The first failing tool associated with this finding.
    pub failing_tool: String,
    /// The failing tool's command line, with project paths relative to its root.
    pub failing_argv: Vec<String>,
    /// The first warning/error line, when the invocation parsed one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_error: Option<String>,
    /// The observed result, such as `"reject"`, `"warning"`, `"crash"`,
    /// `"timeout"`, `"interrupted"`, `"cross_sim_mismatch"`, or
    /// `"acceptance_divergence"`. An IR validation failure uses
    /// `"generator_invalid_artifact"`.
    pub detection: String,
    /// The auto-minimize result, when `HuntRequest::minimize` was set. Absent
    /// for cross-simulator disagreements, acceptance disagreements, and
    /// timeouts reported with acceptance comparison enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimized: Option<HuntMinimized>,
    /// The cross-simulator agreement report, present on a `cross_sim_mismatch`
    /// finding (carries `ran` / `success` / `n_samples` / `mismatch_excerpt`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff_sim: Option<DiffSimReport>,
    /// The acceptance-divergence report, present on an `acceptance_divergence`
    /// finding (the per-tool accept/warn/reject verdicts + the classified
    /// disagreement). `ACCEPTANCE-DIVERGENCE-HUNTING.2c`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub divergence: Option<DivergenceReport>,
    /// The on-disk reproducer bundle, present iff [`HuntRequest::bundle_root`]
    /// was set (and the bundle wrote). Absent for the default in-memory hunt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle: Option<HuntBundle>,
}

/// A reference to an emitted **reproducer bundle** directory
/// (`BUG-HUNT-ORCHESTRATION.2b.2b`). The bundle itself is the directory
/// `<bundle_root>/<run_id>/` (see [`HuntRequest::bundle_root`]); this carries
/// its filesystem path plus the `anvil://…` resource URIs an agent fetches the
/// parts through (the MCP artifact-resource scheme — `BUG-HUNT-ORCHESTRATION.2c`
/// populates the cache so those reads resolve). The `run_id` in every URI is the
/// content address of the artifact the bundle reproduces (the minimized
/// reproducer's when minimize shrank it, else the originally-detected one).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HuntBundle {
    /// The bundle directory `<bundle_root>/<run_id>/`, relative to the project root when inside it.
    pub path: String,
    /// `anvil://artifact/<run_id>/sv` — the emitted reproducer SystemVerilog.
    pub sv: String,
    /// `anvil://artifact/<run_id>/introspection` — the construction-truth
    /// `IntrospectionDocument`.
    pub introspection: String,
    /// `anvil://artifact/<run_id>/manifest` — the expected-facts manifest, for
    /// the non-DUT lanes only. Absent for the DUT lane (which has no manifest,
    /// matching the introspect contract); the hunt is DUT-only today.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest: Option<String>,
}

/// What `--diff-sim` did across a sweep (`n_asked == n_ran + n_not_run + n_faulted`).
///
/// A clean sweep can mean the two simulators agreed, or that one was never
/// there, and a caller who asked for the check needs to tell those apart.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HuntDiffSimSummary {
    /// Seeds that reached the check, which are those every tool accepted.
    pub n_asked: usize,
    /// Seeds where both simulators ran and their traces were compared.
    pub n_ran: usize,
    /// Seeds where it could not run. Each verdict's `diff_sim.skip_reason` says why.
    pub n_not_run: usize,
    /// Seeds where a simulator failed on the design. Each is also a finding.
    #[serde(default)]
    pub n_faulted: usize,
    /// Token comparisons performed, over the seeds that ran.
    pub compared_tokens: usize,
    /// Comparisons skipped because one side was unknown. Agreement is only about
    /// what was compared, so a high share here is a weak result.
    pub masked_tokens: usize,
}

impl HuntReport {
    /// One line per selected tool that did not run on every seed, for a person
    /// reading a terminal, since the report goes to stdout and the exit stays 0.
    pub fn tools_not_run_notices(&self) -> Vec<String> {
        self.summary
            .tools_not_run
            .iter()
            .map(|(tool, count)| {
                let reason = self
                    .verdicts
                    .iter()
                    .flat_map(|v| &v.tools_not_run)
                    .find(|n| &n.tool == tool)
                    .map(|n| n.reason.as_str())
                    .unwrap_or("no reason recorded");
                format!(
                    "{tool} did not run on {count} of {} seeds: {reason}",
                    self.summary.n_seeds
                )
            })
            .collect()
    }
}

impl HuntDiffSimSummary {
    /// Tally the per-seed reports.
    pub fn from_verdicts(verdicts: &[HuntVerdict]) -> Self {
        let mut summary = Self::default();
        for report in verdicts.iter().filter_map(|v| v.diff_sim.as_ref()) {
            summary.n_asked += 1;
            if report.fault.is_some() {
                summary.n_faulted += 1;
            } else if report.ran {
                summary.n_ran += 1;
            } else {
                summary.n_not_run += 1;
            }
            summary.compared_tokens += report.compared_tokens;
            summary.masked_tokens += report.masked_tokens;
        }
        summary
    }

    /// The line a person should see when the check they asked for did not run,
    /// or `None` when it ran on every seed that reached it.
    pub fn not_run_notice(&self, verdicts: &[HuntVerdict]) -> Option<String> {
        if self.n_not_run == 0 {
            return None;
        }
        let reason = verdicts
            .iter()
            .filter_map(|v| v.diff_sim.as_ref())
            .find(|d| !d.ran)
            .map(|d| d.skip_reason.as_str())
            .unwrap_or("no reason recorded");
        Some(format!(
            "--diff-sim did not run on {} of {} clean seeds, so they were not compared: {reason}",
            self.n_not_run, self.n_asked
        ))
    }
}

/// Aggregate counts over the sweep (`n_seeds == n_clean + n_failures +
/// n_declined`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HuntSummary {
    pub n_seeds: usize,
    pub n_clean: usize,
    pub n_failures: usize,
    pub n_declined: usize,
    /// Of the failures, how many minimized to a reproducer that still fails.
    pub n_reproduced: usize,
    /// What `--diff-sim` did. Absent when it was not asked for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diff_sim: Option<HuntDiffSimSummary>,
    /// How many seeds each selected tool was not run on. Off the wire when empty.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub tools_not_run: std::collections::BTreeMap<String, usize>,
}

/// The structured result of a [`run`] sweep — entirely `SCHEMA-DERIVED` from
/// `ValidateReport` / `MinimizeReport` / `ToolInvocation`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HuntReport {
    pub base_seed: u64,
    pub seeds: u32,
    /// The artifact lane. `"dut"` for now — `validate` / `minimize` are
    /// DUT-only; non-DUT lanes are a future extension.
    pub lane: String,
    /// One line per seed, in sweep order.
    pub verdicts: Vec<HuntVerdict>,
    /// One entry per confirmed finding, in sweep order.
    pub failures: Vec<HuntFailure>,
    pub summary: HuntSummary,
}

/// The first tool that did not succeed. When reporting a disagreement, use
/// a failing participant so the diagnostic and reproducer describe that result.
fn first_failing_tool<'a>(
    tools: &'a [ToolInvocation],
    divergence: Option<&DivergenceReport>,
) -> Option<&'a ToolInvocation> {
    tools.iter().find(|tool| {
        !tool.success
            && divergence.is_none_or(|report| {
                report
                    .divergences
                    .iter()
                    .any(|group| group.tools.contains(&tool.tool))
            })
    })
}

/// Classify a failing invocation's `detection` string by deriving from the
/// shared `downstream::tool_verdict` classifier (`ACCEPTANCE-DIVERGENCE-HUNTING.2a`
/// — one accept/warn/reject definition, no second classifier): a clean exit
/// (`Some(0)`) that still didn't succeed is a **warning** (warning-clean output is
/// the by-construction contract, so any warning is a finding); a non-zero /
/// unknown exit is a **reject**; a fault signal is a **crash**, a passed deadline a
/// **timeout**, and a stop from outside is **interrupted**, which is no finding about
/// the tool. `first_failing_tool` only yields a non-succeeding
/// invocation, so `Accept` is unreachable here; it is treated as a reject
/// defensively. Byte-identical to the prior inline classification.
fn classify_detection(t: &ToolInvocation) -> &'static str {
    match tool_verdict(t) {
        ToolVerdict::Warn => "warning",
        ToolVerdict::Crash => "crash",
        ToolVerdict::Timeout => "timeout",
        ToolVerdict::Interrupted => "interrupted",
        ToolVerdict::NotStarted => "not_started",
        ToolVerdict::Accept | ToolVerdict::Reject => "reject",
    }
}

/// The per-iteration config for `seed`: the request's knob profile with its
/// `seed` field stamped to the sweep seed. Load-bearing — the generator seeds
/// from `Config::seed`, so without this every sweep position would regenerate
/// the same artifact (see [`run`]).
fn seed_config(req: &HuntRequest, seed: u64) -> Config {
    let mut cfg = req.config.clone();
    cfg.seed = seed;
    cfg
}

/// Run the cross-simulator agreement check on a downstream-clean `(seed, cfg)`
/// artifact. Returns `Some(report)` **only** when both simulators ran and
/// disagreed (a `cross_sim_mismatch` finding); `None` when they agreed or when
/// the check was a no-op (a simulator absent, or the SV port section
/// unparsable — `run_agreement` reports `ran == false`). The DUT SV is
/// regenerated through the shared `downstream::generate_dut_artifact` so the
/// two simulators see exactly the artifact `validate` accepted. The work dir is
/// a per-run sandbox under the caller-set `sandbox_root` (never agent-supplied,
/// decision `0004`), removed after the run unless `keep_sandbox`.
fn cross_sim_report(req: &HuntRequest, cfg: &Config, run_id: &str) -> DiffSimReport {
    // A validate-clean artifact reached this point, so regeneration cannot fail —
    // but it is handled rather than unwrapped, and it is reported as not having
    // run, which is exactly what a generator defect should yield here.
    let (_kind, top, sv) = match generate_dut_artifact(cfg) {
        Ok(artifact) => artifact,
        Err(e) => {
            return DiffSimReport::not_run(format!("could not regenerate the artifact: {e}"));
        }
    };
    // Per-process for the reason `prepare_dut_sandbox` states: `run_id` is a
    // content address, so two concurrent sweeps at one seed derived the same
    // work dir under the same root and one removed it under the other
    // (`CI-GATE-HEALTH.12`).
    let work_dir = req
        .validate
        .sandbox_root
        .join(crate::paths::process_scoped(&format!(
            "anvil-hunt-diffsim-{run_id}"
        )));
    let ds = run_agreement(&work_dir, &top, &sv, DIFF_SIM_VECTORS);
    if !req.validate.keep_sandbox {
        let _ = std::fs::remove_dir_all(&work_dir);
    }
    ds
}

/// What `tool-logs/NOTE.txt` says: ANVIL's `validate` runs each tool in an
/// ephemeral per-run sandbox that is removed after the run, so the raw stdout/
/// stderr streams cannot be copied post-hoc; the captured failing line lives in
/// `hunt-verdict.json`, and `repro.sh` regenerates the full output on demand.
const TOOL_LOGS_NOTE: &str = "\
The downstream tool's captured stdout/stderr logs are not copied into this
bundle: ANVIL's `validate` runs each tool in an ephemeral per-run sandbox that
is removed after the run, so the streams no longer exist by the time the bundle
is written. The first failing line is recorded in `hunt-verdict.json`
(`first_error`, and `diff_sim.mismatch_excerpt` for a cross-simulator finding).
Run `./repro.sh` to regenerate the exact artifact and re-emit the tool's full
output.
";

/// POSIX single-quote one shell token so an embedded path or Yosys `-p` script
/// survives verbatim through `repro.sh` (handles spaces, `;`, and `"`; an
/// embedded `'` becomes `'\''`). The vetted tool argv has no single quotes
/// today, but quoting unconditionally keeps the script robust.
fn shell_quote(tok: &str) -> String {
    format!("'{}'", tok.replace('\'', "'\\''"))
}

/// Mark `repro.sh` executable on Unix (best-effort; a failure is harmless —
/// `bash repro.sh` still works). A no-op on non-Unix hosts.
fn mark_executable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(path) {
            let mut perms = meta.permissions();
            perms.set_mode(0o755);
            let _ = std::fs::set_permissions(path, perms);
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

/// Render the one-command `repro.sh`: regenerate the exact `.sv` from the
/// recorded `(seed, knobs.json)` (byte-identical by ANVIL's reproducibility
/// contract), then re-run the tool that failed against the regenerated
/// `repro.sv`.
///
/// The script substitutes `repro.sv` for the sandbox source file. Other
/// sandbox paths, including tool outputs, become relative to the bundle.
/// Yosys embeds its input as an escaped path in a `-p` script argument.
/// A `cross_sim_mismatch` finding has no rejecting tool, so step 2 points the
/// filer at the recorded `diff_sim` excerpt instead.
fn repro_script(
    seed: u64,
    repro_validate: &ValidateReport,
    detection: &str,
    divergence: Option<&DivergenceReport>,
) -> String {
    let mut s = String::new();
    s.push_str("#!/usr/bin/env bash\n");
    s.push_str(&format!(
        "# ANVIL hunt reproducer — run_id {}\n",
        repro_validate.run_id
    ));
    s.push_str(&format!("#   seed:      {seed}\n"));
    s.push_str(&format!("#   detection: {detection}\n"));
    s.push_str("# Step 1 regenerates the exact artifact (byte-identical by ANVIL's\n");
    s.push_str("# reproducibility contract); step 2 re-runs the downstream tool that\n");
    s.push_str("# failed. Requires `anvil` and the downstream tool on PATH.\n");
    s.push_str("set -euo pipefail\n");
    s.push_str("cd \"$(dirname \"$0\")\"\n\n");
    s.push_str("# 1. Regenerate the reproducer RTL from the recorded (seed, knobs).\n");
    s.push_str(&format!(
        "anvil --seed {seed} --config knobs.json > repro.sv\n\n"
    ));
    s.push_str("# 2. Re-run the failing tool against repro.sv.\n");

    match first_failing_tool(&repro_validate.tools, divergence) {
        Some(t) => {
            let sandbox = Path::new(&repro_validate.sandbox);
            let sandbox_sv = sandbox.join(format!("{}.sv", repro_validate.top));
            let sv_arg = sandbox_sv.to_string_lossy();
            let quoted_sv_arg = format!("\"{}\"", escape_for_double_quotes(&sandbox_sv));
            let mut argv = t.argv.clone();
            let mut quoted = false;
            for arg in &mut argv {
                if quoted {
                    *arg = arg.replace(&quoted_sv_arg, "\"repro.sv\"");
                } else if arg.as_str() == sv_arg.as_ref() {
                    *arg = "repro.sv".to_owned();
                }
                quoted = is_yosys_script_option(&t.tool, arg);
            }
            let mut prefixes = Vec::new();
            ReportPaths::add_prefix(&mut prefixes, sandbox, Path::new(""));
            ReportPaths::rewrite_argv(&prefixes, &t.tool, &mut argv);
            let cmd = argv
                .iter()
                .map(|tok| shell_quote(tok))
                .collect::<Vec<_>>()
                .join(" ");
            s.push_str("tmp_dir=$(mktemp -d \"$PWD/.repro-tmp.XXXXXX\")\n");
            s.push_str("trap 'rm -rf -- \"$tmp_dir\"' EXIT\n");
            s.push_str("export TMPDIR=\"$tmp_dir\" TMP=\"$tmp_dir\" TEMP=\"$tmp_dir\"\n");
            s.push_str(&cmd);
            s.push('\n');
        }
        None => {
            // No tool in the selected set rejected it, so there is nothing to
            // replay here: the trace disagreement or the failing simulator is in
            // hunt-verdict.json (diff_sim).
            if detection != "cross_sim_mismatch" {
                s.push_str(&format!(
                    "echo 'a simulator failed during the cross-simulator check ({detection}) — see hunt-verdict.json (diff_sim.fault);'\n"
                ));
                s.push_str(
                    "echo 'reproduce by simulating repro.sv under iverilog + verilator (ANVIL --diff-sim).'\n",
                );
                return s;
            }
            s.push_str(
                "echo 'cross-simulator mismatch — see hunt-verdict.json (diff_sim) for the excerpt;'\n",
            );
            s.push_str(
                "echo 'reproduce by simulating repro.sv under iverilog + verilator (ANVIL --diff-sim).'\n",
            );
        }
    }
    s
}

fn is_yosys_script_option(tool: &str, arg: &str) -> bool {
    tool.starts_with("yosys") && arg == "-p"
}

fn regenerate_bundle_script(seed: u64, top: &str, grouped: bool, has_header: bool) -> String {
    let (group_flag, source) = if grouped {
        (
            " --group-design-modules",
            crate::manifest::grouped_design_sv_path(top),
        )
    } else {
        ("", format!("{top}.sv"))
    };
    let source = shell_quote(&source);
    let mut script = format!(
        r#"#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
regen_dir=$(mktemp -d "$PWD/.regenerate.XXXXXX")
trap 'rm -rf -- "$regen_dir"' EXIT
export TMPDIR="$regen_dir" TMP="$regen_dir" TEMP="$regen_dir"
anvil --seed {seed} --config knobs.json --out "$regen_dir"{group_flag}
test -f "$regen_dir"/{source}
"#
    );
    if has_header {
        let header = shell_quote(&crate::manifest::output_assignment_header_path(grouped));
        let destination = shell_quote(emit::OUTPUT_ASSIGNMENT_HEADER);
        script.push_str(&format!("mv \"$regen_dir\"/{header} {destination}\n"));
    }
    script.push_str(&format!("mv \"$regen_dir\"/{source} repro.sv\n"));
    script
}

/// Convert paths at the hunt reporting boundary. Tool invocations and the
/// bundle recipe still use the arguments captured by `validate`.
struct ReportPaths {
    cwd: PathBuf,
    root: PathBuf,
    prefixes: Vec<(String, String)>,
}

impl ReportPaths {
    fn new(sandbox: &Path) -> Self {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let root = crate::paths::find_project_root(&cwd).unwrap_or_else(|| cwd.clone());
        let mut paths = Self {
            cwd,
            root,
            prefixes: Vec::new(),
        };
        if sandbox.is_relative() {
            let relative = paths.relative(sandbox);
            Self::add_prefix(&mut paths.prefixes, sandbox, &relative);
        }
        Self::add_prefix(&mut paths.prefixes, &paths.root, Path::new(""));
        paths
    }

    fn relative(&self, path: &Path) -> PathBuf {
        let absolute = self.cwd.join(path);
        absolute.strip_prefix(&self.root).unwrap_or(path).to_owned()
    }

    fn add_prefix(prefixes: &mut Vec<(String, String)>, from: &Path, to: &Path) {
        fn directory_prefix(path: &Path) -> String {
            let mut prefix = path.display().to_string();
            if !prefix.is_empty() && !prefix.ends_with(std::path::MAIN_SEPARATOR) {
                prefix.push(std::path::MAIN_SEPARATOR);
            }
            prefix
        }

        let from = directory_prefix(from);
        let to = directory_prefix(to);
        if !from.is_empty() && from != to {
            prefixes.push((from, to));
        }
    }

    fn rewrite_text(prefixes: &[(String, String)], text: &mut String, quoted: bool) {
        for (prefix, replacement) in prefixes {
            let (escaped_prefix, escaped_replacement);
            let (prefix, replacement) = if quoted {
                escaped_prefix = escape_for_double_quotes(Path::new(prefix));
                escaped_replacement = escape_for_double_quotes(Path::new(replacement));
                (&escaped_prefix, &escaped_replacement)
            } else {
                (prefix, replacement)
            };
            let offsets: Vec<_> = text
                .match_indices(prefix)
                .filter_map(|(offset, _)| {
                    // A directory may begin an argument, a quoted script path
                    // or a tool diagnostic. Leave occurrences inside another path alone.
                    let previous = text[..offset].chars().next_back();
                    (previous.is_none_or(|c| c.is_whitespace() || "\"'=([:{".contains(c)))
                        .then_some(offset)
                })
                .collect();
            for offset in offsets.into_iter().rev() {
                text.replace_range(offset..offset + prefix.len(), replacement);
            }
        }
    }

    fn rewrite_argv(prefixes: &[(String, String)], tool: &str, argv: &mut [String]) {
        let mut quoted = false;
        for arg in argv {
            if quoted {
                Self::rewrite_text(prefixes, arg, true);
            } else if let Some((prefix, replacement)) =
                prefixes.iter().find(|(prefix, _)| arg.starts_with(prefix))
            {
                arg.replace_range(..prefix.len(), replacement);
            }
            quoted = is_yosys_script_option(tool, arg);
        }
    }

    fn normalize_text(&self, text: &mut String) {
        Self::rewrite_text(&self.prefixes, text, false);
    }

    fn normalize_failure(&self, finding: &mut HuntFailure) {
        Self::rewrite_argv(
            &self.prefixes,
            &finding.failing_tool,
            &mut finding.failing_argv,
        );
        if let Some(error) = &mut finding.first_error {
            self.normalize_text(error);
        }
        if let Some(report) = &mut finding.divergence {
            report.sandbox = self
                .relative(Path::new(&report.sandbox))
                .display()
                .to_string();
            for decision in &mut report.verdicts {
                if let Some(message) = &mut decision.first_message {
                    self.normalize_text(message);
                }
            }
        }
    }

    fn normalize_diff_sim(&self, report: &mut DiffSimReport) {
        self.normalize_text(&mut report.skip_reason);
        if let Some(excerpt) = &mut report.mismatch_excerpt {
            self.normalize_text(excerpt);
        }
        if let Some(fault) = &mut report.fault {
            Self::rewrite_argv(&self.prefixes, &fault.tool, &mut fault.argv);
            if let Some(error) = &mut fault.error {
                self.normalize_text(error);
            }
        }
    }
}

/// Write the self-contained reproducer bundle directory
/// `<bundle_root>/<run_id>/` for one finding and return its [`HuntBundle`] ref.
///
/// `repro_cfg` is the artifact the bundle reproduces (the minimized reproducer's
/// config when minimize shrank it, else the originally-detected one);
/// `repro_validate` is the matching [`ValidateReport`] (its `run_id` names the
/// directory and its failing tool drives `repro.sh`); `verdict` is the finding
/// written to `hunt-verdict.json` (its `bundle` field is `None` at write time —
/// the ref would point back at this very directory). Pure composition over
/// [`generate_dut_artifact`] (the `.sv`) and [`introspect_dut_artifact`] (the
/// document); runs no tool. Returns `Err` only on a genuine filesystem failure.
fn write_bundle(
    paths: &ReportPaths,
    bundle_root: &Path,
    seed: u64,
    repro_cfg: &Config,
    repro_validate: &ValidateReport,
    verdict: &HuntFailure,
) -> Result<HuntBundle> {
    let run_id = &repro_validate.run_id;
    let dir = bundle_root.join(run_id);
    std::fs::create_dir_all(&dir)
        .with_context(|| format!("create bundle dir {}", dir.display()))?;

    // repro.sv — the exact artifact `validate` ran (same `generate_dut_artifact`
    // path, deterministic from `repro_cfg`).
    let (kind, top, sv) = generate_dut_artifact(repro_cfg)?;
    let has_header = emit::references_output_assignment_header(&sv);
    if has_header {
        emit::write_output_assignment_header(&dir)
            .with_context(|| format!("write companion header in {}", dir.display()))?;
    }
    let sv_path = dir.join("repro.sv");
    std::fs::write(&sv_path, &sv).with_context(|| format!("write {}", sv_path.display()))?;

    // knobs.json — the (minimized) effective Config: the exact (seed, knobs).
    let knobs = serde_json::to_string_pretty(repro_cfg)?;
    let knobs_path = dir.join("knobs.json");
    std::fs::write(&knobs_path, format!("{knobs}\n"))
        .with_context(|| format!("write {}", knobs_path.display()))?;

    // introspection.json — construction truth (IntrospectionDocument).
    let mut doc = introspect_dut_artifact(seed, repro_cfg);
    if repro_cfg.output_assignment_include && doc.artifact.grouped_sv_path.take().is_some() {
        let grouped_header = crate::manifest::output_assignment_header_path(true);
        if let Some(header) = doc.artifact.include_files.remove(&grouped_header) {
            doc.artifact
                .include_files
                .insert(emit::OUTPUT_ASSIGNMENT_HEADER.into(), header);
        }
    }
    let doc_path = dir.join("introspection.json");
    std::fs::write(&doc_path, format!("{}\n", doc.to_json_pretty()?))
        .with_context(|| format!("write {}", doc_path.display()))?;

    // hunt-verdict.json — the finding facts (the `bundle` ref is omitted; it
    // would point back here).
    let verdict_json = serde_json::to_string_pretty(verdict)?;
    let verdict_path = dir.join("hunt-verdict.json");
    std::fs::write(&verdict_path, format!("{verdict_json}\n"))
        .with_context(|| format!("write {}", verdict_path.display()))?;

    // tool-logs/ — a note (the sandbox logs are ephemeral; repro.sh re-emits).
    let logs_dir = dir.join("tool-logs");
    std::fs::create_dir_all(&logs_dir).with_context(|| format!("create {}", logs_dir.display()))?;
    let note_path = logs_dir.join("NOTE.txt");
    let (script_name, script, note) = if repro_cfg.output_assignment_include {
        (
            "regenerate.sh",
            regenerate_bundle_script(seed, &top, kind == "design", has_header),
            "See hunt-verdict.json for the recorded diagnostic. Run ./regenerate.sh to rebuild the DUT.\n",
        )
    } else {
        (
            "repro.sh",
            repro_script(
                seed,
                repro_validate,
                &verdict.detection,
                verdict.divergence.as_ref(),
            ),
            TOOL_LOGS_NOTE,
        )
    };
    std::fs::write(&note_path, note).with_context(|| format!("write {}", note_path.display()))?;

    let script_path = dir.join(script_name);
    std::fs::write(&script_path, script)
        .with_context(|| format!("write {}", script_path.display()))?;
    mark_executable(&script_path);

    Ok(HuntBundle {
        path: paths.relative(&dir).display().to_string(),
        sv: crate::introspect::artifact_resource_uri(run_id, crate::introspect::ARTIFACT_PART_SV),
        introspection: crate::introspect::artifact_resource_uri(
            run_id,
            crate::introspect::ARTIFACT_PART_INTROSPECTION,
        ),
        manifest: None,
    })
}

/// Run the bug-hunt loop: fuzz a deterministic seed sweep, detect any
/// reject/warning, auto-minimize each failure (when requested), and return a
/// structured [`HuntReport`].
///
/// This is the single entry point both the MCP `hunt` tool and the `anvil
/// hunt` CLI shim over. It performs no I/O of its own beyond what
/// `downstream::validate` / `minimize` already do (generate into a caller-set
/// sandbox, run the allow-listed tools, audit-log each call). It returns `Err`
/// only on a genuine I/O failure from a `validate` / `minimize` call; a
/// memory-guard decline is a normal per-seed outcome (`HuntVerdict::declined`),
/// not an error.
pub fn run(req: &HuntRequest) -> Result<HuntReport> {
    let paths = ReportPaths::new(&req.validate.sandbox_root);
    let mut verdicts: Vec<HuntVerdict> = Vec::with_capacity(req.seeds as usize);
    let mut failures: Vec<HuntFailure> = Vec::new();

    for k in 0..req.seeds {
        crate::request_budget::check()?;
        let seed = req.base_seed.wrapping_add(k as u64);
        // The generator seeds from `Config::seed` (`Generator::new`), and
        // `validate`/`minimize` follow the caller convention of threading the
        // sweep seed into the config (`config_from_args` sets `cfg.seed = seed`).
        // So the sweep MUST stamp `seed` into the per-iteration config; passing
        // the request config unchanged would regenerate the *same* artifact for
        // every seed under different run_ids.
        let cfg = seed_config(req, seed);
        // `SIGNOFF-AUTOMATION-EXPANSION.4` — A GENERATOR DEFECT IS A FINDING, NOT AN
        // ABORT. `generate_dut_artifact` now validates before emitting, so an
        // invalid design surfaces here as a typed error instead of panicking inside
        // the emitter (exit 101, which a campaign reads as a dead profile). It is
        // recorded as a per-seed finding and the sweep CONTINUES: the point of a
        // sweep is the other seeds. Any other error is still fatal — a full disk is
        // not a finding, and treating it as one would report nonsense for every
        // remaining seed.
        let report = match validate(seed, &cfg, &req.validate) {
            Ok(report) => report,
            Err(e) => {
                let Some(invalid) = e.downcast_ref::<InvalidGeneratedArtifact>() else {
                    return Err(e);
                };
                let run_id = crate::introspect::content_run_id("dut", seed, &cfg);
                verdicts.push(HuntVerdict {
                    seed,
                    run_id: run_id.clone(),
                    ok: false,
                    declined: None,
                    diff_sim: None,
                    tools_not_run: Vec::new(),
                });
                failures.push(HuntFailure {
                    seed,
                    run_id,
                    failing_tool: "anvil".to_string(),
                    failing_argv: Vec::new(),
                    first_error: Some(invalid.to_string()),
                    detection: GENERATOR_INVALID_ARTIFACT.to_string(),
                    // Not minimized and not bundled: both regenerate the artifact,
                    // and the artifact is exactly what cannot be produced. The
                    // reproducer is the (seed, knobs) pair already in the report.
                    minimized: None,
                    diff_sim: None,
                    divergence: None,
                    bundle: None,
                });
                continue;
            }
        };
        let run_id = report.run_id.clone();

        if let Some(reason) = &report.declined {
            verdicts.push(HuntVerdict {
                seed,
                run_id,
                ok: false,
                declined: Some(reason.clone()),
                diff_sim: None,
                tools_not_run: report.tools_not_run.clone(),
            });
            continue;
        }

        if report.ok {
            // Optional cross-simulator agreement on the parse/synth-clean
            // artifact. A mismatch is a *new* kind of finding (a tool accepted
            // it, but two simulators disagree on its semantics); a no-op (a
            // simulator absent) leaves the artifact clean.
            let mut clean_diff_sim = None;
            if req.diff_sim {
                let mut ds = cross_sim_report(req, &cfg, &run_id);
                paths.normalize_diff_sim(&mut ds);
                // The excerpt belongs to the finding, which carries the full report.
                let line = DiffSimReport {
                    mismatch_excerpt: None,
                    ..ds.clone()
                };
                if (ds.ran && !ds.success) || ds.fault.is_some() {
                    verdicts.push(HuntVerdict {
                        seed,
                        run_id: run_id.clone(),
                        ok: false,
                        declined: None,
                        diff_sim: Some(line),
                        tools_not_run: report.tools_not_run.clone(),
                    });
                    // A simulator that failed names itself, in the words a tool run
                    // gets. Only a real disagreement is a mismatch.
                    let (failing_tool, failing_argv, first_error, detection) = match &ds.fault {
                        Some(fault) => (
                            fault.tool.clone(),
                            fault.argv.clone(),
                            fault.error.clone(),
                            classify_detection(fault).to_string(),
                        ),
                        None => (
                            "diff-sim".to_string(),
                            Vec::new(),
                            ds.mismatch_excerpt.clone(),
                            "cross_sim_mismatch".to_string(),
                        ),
                    };
                    let mut failure = HuntFailure {
                        seed,
                        run_id: run_id.clone(),
                        failing_tool,
                        failing_argv,
                        first_error,
                        detection,
                        // The validate-based minimize oracle can't reproduce a
                        // trace disagreement, so cross-sim findings aren't shrunk.
                        minimized: None,
                        diff_sim: Some(ds),
                        divergence: None,
                        bundle: None,
                    };
                    // The bundle reproduces the validate-clean artifact (no
                    // rejecting tool — `repro.sh` points at the diff_sim excerpt).
                    if let Some(root) = &req.bundle_root {
                        failure.bundle =
                            Some(write_bundle(&paths, root, seed, &cfg, &report, &failure)?);
                    }
                    failures.push(failure);
                    continue;
                }
                clean_diff_sim = Some(line);
            }
            verdicts.push(HuntVerdict {
                seed,
                run_id,
                ok: true,
                declined: None,
                diff_sim: clean_diff_sim,
                tools_not_run: report.tools_not_run.clone(),
            });
            continue;
        }

        // An unsuccessful check, with the specific tool result below.
        verdicts.push(HuntVerdict {
            seed,
            run_id: run_id.clone(),
            ok: false,
            declined: None,
            diff_sim: None,
            tools_not_run: report.tools_not_run.clone(),
        });

        let divergence = if req.divergence {
            let dr = classify_report(&report);
            dr.diverged.then_some(dr)
        } else {
            None
        };
        let (failing_tool, failing_argv, first_error, detection) =
            match first_failing_tool(&report.tools, divergence.as_ref()) {
                Some(t) => (
                    t.tool.clone(),
                    t.argv.clone(),
                    t.error.clone(),
                    classify_detection(t).to_string(),
                ),
                // No per-tool row failed but the overall verdict did — defensive
                // (shouldn't happen given `ok == false`); record a bare reject.
                None => (String::new(), Vec::new(), None, "reject".to_string()),
            };

        let detection = if divergence.is_some() {
            "acceptance_divergence".to_string()
        } else {
            detection
        };

        let mut failure = HuntFailure {
            seed,
            run_id: run_id.clone(),
            failing_tool,
            failing_argv,
            first_error,
            detection,
            minimized: None,
            diff_sim: None,
            divergence,
            bundle: None,
        };
        paths.normalize_failure(&mut failure);

        // The bundle reproduces the minimized artifact when minimize confirmed a
        // smaller still-failing reproducer; otherwise the originally-detected one.
        // An acceptance divergence is not minimized: the `validate` oracle only
        // knows "some tool fails", so shrinking can destroy the cross-tool
        // disagreement (the accepting tool may start rejecting the smaller
        // config) — the same reason a `cross_sim_mismatch` is not minimized.
        // With divergence enabled, keep a deadline report focused on the
        // original attempt and leave the minimization budget unused.
        let deadline_report = req.divergence && failure.detection == "timeout";
        let mut bundled_minimized = false;
        if req.minimize && failure.divergence.is_none() && !deadline_report {
            let mopts = MinimizeOptions {
                validate: req.validate.clone(),
                max_oracle_calls: req.max_oracle_calls,
            };
            let m = minimize(seed, &cfg, &mopts)?;
            failure.minimized = Some(HuntMinimized::from_report(&m, &run_id));
            if let (Some(root), true, Some(fv)) =
                (&req.bundle_root, m.reproduced_initial, &m.final_validation)
            {
                failure.bundle = Some(write_bundle(
                    &paths,
                    root,
                    seed,
                    &m.minimized_config,
                    fv,
                    &failure,
                )?);
                bundled_minimized = true;
            }
        }
        if let (Some(root), false) = (&req.bundle_root, bundled_minimized) {
            // No minimize, or it did not produce a confirmed smaller reproducer:
            // bundle the originally-detected `(cfg, report)`.
            failure.bundle = Some(write_bundle(&paths, root, seed, &cfg, &report, &failure)?);
        }

        failures.push(failure);
    }

    let mut tools_not_run = std::collections::BTreeMap::new();
    for not_run in verdicts.iter().flat_map(|v| &v.tools_not_run) {
        *tools_not_run.entry(not_run.tool.clone()).or_insert(0) += 1;
    }
    let summary = HuntSummary {
        tools_not_run,
        diff_sim: req
            .diff_sim
            .then(|| HuntDiffSimSummary::from_verdicts(&verdicts)),
        n_seeds: verdicts.len(),
        n_clean: verdicts.iter().filter(|v| v.ok).count(),
        n_failures: failures.len(),
        n_declined: verdicts.iter().filter(|v| v.declined.is_some()).count(),
        n_reproduced: failures
            .iter()
            .filter(|f| f.minimized.as_ref().is_some_and(|m| m.reproduced_initial))
            .count(),
    };

    Ok(HuntReport {
        base_seed: req.base_seed,
        seeds: req.seeds,
        lane: "dut".to_string(),
        verdicts,
        failures,
        summary,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sandbox root unique to this test **and to this process**, so
    /// neither the suite's own threads nor a second concurrent `cargo test`
    /// run collides on a per-`run_id` subdirectory (`CI-GATE-HEALTH.10`).
    /// Cargo-portable: the sandbox is a fresh temp subtree, removed by
    /// `validate` after each run.
    fn test_validate_opts(tag: &str) -> ValidateOptions {
        ValidateOptions {
            tools: vec![], // no-tool smoke: generate + sandbox only, no real tools
            sandbox_root: crate::paths::process_scratch(&format!("anvil-hunt-test-{tag}")),
            ..ValidateOptions::default()
        }
    }

    fn tool_inv(success: bool, exit_code: Option<i32>) -> ToolInvocation {
        ToolInvocation {
            signal: None,
            timed_out: false,
            internal_fault: false,
            tool: "verilator".to_string(),
            argv: vec!["verilator".to_string(), "--lint-only".to_string()],
            success,
            exit_code,
            stdout_log: None,
            stderr_log: None,
            version: None,
            error: if success {
                None
            } else {
                Some("%Warning-WIDTH: ...".to_string())
            },
        }
    }

    /// With no tools selected, every seed is downstream-clean (vacuously), so
    /// the sweep records all-clean verdicts, zero failures, and a summary whose
    /// counts add up. This proves the loop sweeps seeds + aggregates correctly
    /// without any real downstream tool (cargo-portable).
    /// `SIGNOFF-AUTOMATION-EXPANSION.4` — the acceptance harness returns a typed
    /// error instead of panicking, and the hunt loop can classify it.
    ///
    /// `generate_dut_artifact` used to emit with NO `validate_design` call while
    /// `src/emit/sv.rs` asserted that very precondition, so a generator defect
    /// PANICKED the process (exit 101) on the path `anvil hunt`, `tool_matrix` and
    /// the MCP `validate` tool all take — a campaign read it as a dead profile
    /// rather than as a finding.
    ///
    /// HONEST LIMIT, STATED RATHER THAN PAPERED OVER: this asserts the *contract*
    /// (the function is `Result`-typed, a valid config yields `Ok`, and
    /// `InvalidGeneratedArtifact` is distinguishable by downcast so the sweep can
    /// tell a generator defect from a full disk) — it does NOT reproduce an invalid
    /// artifact, because `PHASE-4-HIERARCHY.4` fixed the only known config that
    /// produced one. A permanent regression test for the error path would require
    /// deliberately keeping a defect alive. The end-to-end proof is therefore a
    /// RECORDED CARRIER EXPERIMENT, re-runnable: delete that leaf's
    /// `instantiated.contains(..)` guard, rebuild, and run
    /// `anvil hunt --seed 47 --seeds 1 --config <all-live>` — before this fix it
    /// exits 101 with a panic; after it, exit 0 with one
    /// `detection: generator_invalid_artifact` finding naming the unbound port.
    #[test]
    fn an_invalid_artifact_is_a_typed_error_not_a_panic() {
        let cfg = Config::default();
        let (kind, _top, sv) = generate_dut_artifact(&cfg).expect("default config is valid");
        assert_eq!(kind, "module");
        assert!(!sv.is_empty());

        // The classification the sweep depends on: a generator defect is
        // distinguishable from any other failure WITHOUT matching on message text.
        let err = anyhow::Error::new(InvalidGeneratedArtifact {
            kind: "design".to_string(),
            detail: "instance `u_0` is missing child input port 8".to_string(),
        });
        assert!(
            err.downcast_ref::<InvalidGeneratedArtifact>().is_some(),
            "hunt::run classifies on the TYPE; string-matching the message would be \
             the second source of truth 0033 removes everywhere else"
        );
        let other = anyhow::anyhow!("disk full");
        assert!(
            other.downcast_ref::<InvalidGeneratedArtifact>().is_none(),
            "a genuine I/O failure must stay fatal — reporting it as a finding would \
             emit nonsense for every remaining seed"
        );
    }

    #[test]
    fn run_no_tool_smoke_is_all_clean() {
        let req = HuntRequest {
            base_seed: 42,
            seeds: 3,
            config: Config::default(),
            validate: test_validate_opts("no-tool-smoke"),
            minimize: false,
            max_oracle_calls: 50,
            diff_sim: false,
            divergence: false,
            bundle_root: None,
        };
        let report = run(&req).expect("hunt run");
        assert_eq!(report.lane, "dut");
        assert_eq!(report.verdicts.len(), 3);
        assert!(report.failures.is_empty());
        assert!(report.verdicts.iter().all(|v| v.ok && v.declined.is_none()));
        assert_eq!(report.summary.n_seeds, 3);
        assert_eq!(report.summary.n_clean, 3);
        assert_eq!(report.summary.n_failures, 0);
        assert_eq!(report.summary.n_declined, 0);
        assert_eq!(report.summary.n_reproduced, 0);
        // Seeds are swept consecutively from base_seed.
        let seeds: Vec<u64> = report.verdicts.iter().map(|v| v.seed).collect();
        assert_eq!(seeds, vec![42, 43, 44]);
    }

    /// The sweep stamps each position's seed into the config the generator
    /// actually seeds from — without this the "sweep" would regenerate one
    /// artifact under N run_ids (the bug `seed_config` fixes).
    #[test]
    fn seed_config_threads_the_swept_seed() {
        let req = HuntRequest {
            base_seed: 100,
            seeds: 4,
            // A profile whose own seed field is deliberately unrelated to the
            // sweep, to prove the sweep — not the profile — sets the seed.
            config: Config {
                seed: 999,
                ..Config::default()
            },
            validate: test_validate_opts("seed-thread"),
            minimize: false,
            max_oracle_calls: 50,
            diff_sim: false,
            divergence: false,
            bundle_root: None,
        };
        assert_eq!(seed_config(&req, 100).seed, 100);
        assert_eq!(seed_config(&req, 103).seed, 103);
        assert_ne!(seed_config(&req, 100).seed, seed_config(&req, 101).seed);
        // The rest of the profile is preserved verbatim (only `seed` changes).
        let base = Config {
            seed: 100,
            ..req.config.clone()
        };
        assert_eq!(
            serde_json::to_string(&seed_config(&req, 100)).unwrap(),
            serde_json::to_string(&base).unwrap(),
        );
    }

    /// The sweep is reproducible: same request ⇒ identical run_ids (content
    /// addressing), so a hunt run is itself deterministic.
    #[test]
    fn run_is_reproducible() {
        let mk = || HuntRequest {
            base_seed: 7,
            seeds: 2,
            config: Config::default(),
            validate: test_validate_opts("reproducible"),
            minimize: false,
            max_oracle_calls: 50,
            diff_sim: false,
            divergence: false,
            bundle_root: None,
        };
        let a = run(&mk()).expect("hunt run a");
        let b = run(&mk()).expect("hunt run b");
        let ids_a: Vec<&str> = a.verdicts.iter().map(|v| v.run_id.as_str()).collect();
        let ids_b: Vec<&str> = b.verdicts.iter().map(|v| v.run_id.as_str()).collect();
        assert_eq!(ids_a, ids_b);
        assert!(ids_a.iter().all(|id| !id.is_empty()));
    }

    /// A clean exit with a warning is a `warning`; a non-zero (or unknown) exit
    /// is a `reject`.
    #[test]
    fn classify_detection_names_a_crash_a_hang_and_a_stop_from_outside() {
        let crashed = ToolInvocation {
            signal: Some(11),
            ..tool_inv(false, None)
        };
        assert_eq!(classify_detection(&crashed), "crash");
        let hung = ToolInvocation {
            signal: Some(9),
            timed_out: true,
            ..tool_inv(false, None)
        };
        assert_eq!(classify_detection(&hung), "timeout");
        let stopped = ToolInvocation {
            signal: Some(15),
            ..tool_inv(false, None)
        };
        assert_eq!(classify_detection(&stopped), "interrupted");
    }

    #[test]
    fn classify_detection_distinguishes_warning_from_reject() {
        assert_eq!(classify_detection(&tool_inv(false, Some(0))), "warning");
        assert_eq!(classify_detection(&tool_inv(false, Some(1))), "reject");
        assert_eq!(classify_detection(&tool_inv(false, None)), "not_started");
    }

    /// `first_failing_tool` returns the first non-success invocation.
    #[test]
    fn first_failing_tool_picks_first_non_success() {
        let tools = vec![
            tool_inv(true, Some(0)),
            tool_inv(false, Some(1)),
            tool_inv(false, Some(0)),
        ];
        let f = first_failing_tool(&tools, None).expect("a failing tool");
        assert_eq!(f.exit_code, Some(1));
        assert!(first_failing_tool(&[tool_inv(true, Some(0))], None).is_none());
    }

    /// The report round-trips through serde (the wire contract the MCP `hunt`
    /// tool and `--introspect` will serve).
    #[test]
    fn report_serializes_and_round_trips() {
        let report = HuntReport {
            base_seed: 1,
            seeds: 1,
            lane: "dut".to_string(),
            verdicts: vec![HuntVerdict {
                seed: 1,
                run_id: "abc".to_string(),
                ok: false,
                declined: None,
                diff_sim: None,
                tools_not_run: Vec::new(),
            }],
            failures: vec![HuntFailure {
                seed: 1,
                run_id: "abc".to_string(),
                failing_tool: "yosys-with-abc".to_string(),
                failing_argv: vec!["yosys".to_string(), "-p".to_string()],
                first_error: Some("Warning: ...".to_string()),
                detection: "warning".to_string(),
                minimized: None,
                diff_sim: None,
                divergence: None,
                bundle: None,
            }],
            summary: HuntSummary {
                n_seeds: 1,
                n_clean: 0,
                n_failures: 1,
                n_declined: 0,
                n_reproduced: 0,
                diff_sim: None,
                tools_not_run: Default::default(),
            },
        };
        let json = serde_json::to_string(&report).expect("serialize");
        let back: HuntReport = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back.failures.len(), 1);
        assert_eq!(back.failures[0].detection, "warning");
        assert_eq!(back.summary.n_failures, 1);
        // `declined`/`first_error`/`minimized`/`diff_sim`/`bundle` use
        // skip_serializing_if, so an absent `declined`/`diff_sim`/`bundle` stays
        // absent (no `null`) in the wire form.
        assert!(!json.contains("\"declined\""));
        assert!(!json.contains("\"diff_sim\""));
        assert!(!json.contains("\"bundle\""));
    }

    /// With `diff_sim` on but no simulators present, the cross-sim check is a
    /// friendly no-op (`run_agreement` reports `ran == false`), so every
    /// validate-clean artifact stays clean — the fold never turns a clean
    /// sweep into a spurious finding. Skipped when both simulators are present
    /// (that path runs the real tools — the `tool_matrix` `#[ignore]` e2e gate
    /// and `tests/diff_sim.rs` own the present-tools case).
    #[test]
    fn diff_sim_on_clean_artifact_no_ops_without_simulators() {
        if crate::diff_sim::tools_present() {
            return;
        }
        let req = HuntRequest {
            base_seed: 5,
            seeds: 2,
            config: Config::default(),
            validate: test_validate_opts("diff-sim-noop"),
            minimize: false,
            max_oracle_calls: 50,
            diff_sim: true,
            divergence: false,
            bundle_root: None,
        };
        let report = run(&req).expect("hunt run");
        assert!(report.failures.is_empty());
        assert!(report.verdicts.iter().all(|v| v.ok));
        assert_eq!(report.summary.n_clean, 2);
        assert_eq!(report.summary.n_failures, 0);
        // A no-op is not silent: `tests/hunt_diff_sim_report.rs` holds this on any host.
        assert_eq!(
            report.summary.diff_sim.as_ref().map(|d| d.n_not_run),
            Some(2)
        );
    }

    fn verdict_with(diff_sim: Option<DiffSimReport>) -> HuntVerdict {
        HuntVerdict {
            seed: 0,
            run_id: String::new(),
            ok: true,
            declined: None,
            diff_sim,
            tools_not_run: Vec::new(),
        }
    }

    fn diff_sim_line(
        ran: bool,
        compared: usize,
        masked: usize,
        skip_reason: &str,
    ) -> DiffSimReport {
        DiffSimReport {
            ran,
            success: ran,
            n_samples: 0,
            skip_reason: skip_reason.to_string(),
            mismatch_excerpt: None,
            masked_tokens: masked,
            compared_tokens: compared,
            fault: None,
        }
    }

    /// A simulator that failed is counted as that, and not as a seed it skipped.
    #[test]
    fn a_failed_simulator_is_counted_apart_from_a_skip() {
        let verdicts = vec![
            verdict_with(Some(DiffSimReport {
                fault: Some(tool_inv(false, Some(1))),
                ..diff_sim_line(false, 0, 0, "verilator failed on this design")
            })),
            verdict_with(Some(diff_sim_line(false, 0, 0, "iverilog absent"))),
            verdict_with(Some(diff_sim_line(true, 8, 0, ""))),
        ];
        let summary = HuntDiffSimSummary::from_verdicts(&verdicts);
        assert_eq!(
            (
                summary.n_asked,
                summary.n_ran,
                summary.n_not_run,
                summary.n_faulted
            ),
            (3, 1, 1, 1)
        );
    }

    /// Each seed lands in exactly one bucket, a seed that never reached the check
    /// lands in none, and the tokens add up over the seeds that ran.
    #[test]
    fn the_diff_sim_summary_tallies_what_each_seed_did() {
        let verdicts = vec![
            verdict_with(Some(diff_sim_line(true, 10, 2, ""))),
            verdict_with(Some(diff_sim_line(true, 5, 1, ""))),
            verdict_with(Some(diff_sim_line(false, 0, 0, "iverilog absent"))),
            verdict_with(None),
        ];
        let summary = HuntDiffSimSummary::from_verdicts(&verdicts);
        assert_eq!(
            summary,
            HuntDiffSimSummary {
                n_asked: 3,
                n_ran: 2,
                n_not_run: 1,
                n_faulted: 0,
                compared_tokens: 15,
                masked_tokens: 3,
            }
        );
    }

    /// The notice appears exactly when a seed went uncompared, and it gives the reason.
    #[test]
    fn the_notice_names_how_many_seeds_went_uncompared_and_why() {
        let partial = vec![
            verdict_with(Some(diff_sim_line(true, 10, 0, ""))),
            verdict_with(Some(diff_sim_line(false, 0, 0, "iverilog absent"))),
        ];
        let notice = HuntDiffSimSummary::from_verdicts(&partial)
            .not_run_notice(&partial)
            .expect("one seed did not run");
        assert!(notice.contains("1 of 2"), "{notice}");
        assert!(notice.contains("iverilog absent"), "{notice}");

        let all_ran = vec![verdict_with(Some(diff_sim_line(true, 10, 0, "")))];
        assert_eq!(
            HuntDiffSimSummary::from_verdicts(&all_ran).not_run_notice(&all_ran),
            None
        );
    }

    /// The `divergence` flag is inert on a clean sweep: with no tools every seed
    /// is vacuously clean, so the finding path (where acceptance divergence is
    /// classified) is never reached and no finding carries a `divergence` report.
    /// Proves the flag is wired into the loop without perturbing the clean path
    /// (cargo-portable; the cross-tool classification itself is proven in
    /// `divergence::tests`).
    #[test]
    fn divergence_flag_is_inert_on_a_clean_sweep() {
        let req = HuntRequest {
            base_seed: 9,
            seeds: 2,
            config: Config::default(),
            validate: test_validate_opts("divergence-inert"),
            minimize: false,
            max_oracle_calls: 50,
            diff_sim: false,
            divergence: true,
            bundle_root: None,
        };
        let report = run(&req).expect("hunt run");
        assert!(report.failures.is_empty());
        assert!(report.verdicts.iter().all(|v| v.ok));
        assert!(report.failures.iter().all(|f| f.divergence.is_none()));
    }

    /// `shell_quote` single-quotes a token and escapes an embedded single quote.
    #[test]
    fn shell_quote_wraps_and_escapes() {
        assert_eq!(shell_quote("repro.sv"), "'repro.sv'");
        assert_eq!(shell_quote("a b;c"), "'a b;c'");
        assert_eq!(shell_quote("it's"), "'it'\\''s'");
    }

    /// A synthetic failing `(seed, cfg, ValidateReport)` exercises the bundle
    /// emitter end-to-end **without any real downstream tool**: it writes the
    /// directory, every file is present, the regenerated `repro.sv` is the real
    /// artifact, `knobs.json`/`introspection.json`/`hunt-verdict.json` round-trip,
    /// `repro.sh` regenerates + replays the failing tool against `repro.sv` (the
    /// ephemeral sandbox path substituted out), and the `HuntBundle` ref carries
    /// the `anvil://` resource URIs. Cargo-portable.
    #[test]
    fn write_bundle_emits_a_self_contained_reproducer_directory() {
        let seed = 1u64;
        let cfg = Config::default();
        let (kind, top, _sv) = generate_dut_artifact(&cfg).expect("valid artifact");
        assert_eq!(kind, "module"); // default config is a combinational leaf
        let run_id = crate::introspect::content_run_id("dut", seed, &cfg);
        // A plausible (now-deleted) sandbox SV path the captured argv references.
        let sandbox = crate::paths::sandbox_root()
            .join(format!("anvil-validate-{run_id}"))
            .display()
            .to_string();
        let sv_in_sandbox = format!("{sandbox}/{top}.sv");
        let failing = ToolInvocation {
            signal: None,
            timed_out: false,
            internal_fault: false,
            tool: "verilator".to_string(),
            argv: vec![
                "verilator".to_string(),
                "--lint-only".to_string(),
                sv_in_sandbox.clone(),
            ],
            success: false,
            exit_code: Some(0),
            stdout_log: None,
            stderr_log: None,
            error: Some("%Warning-WIDTH: trunc".to_string()),
            version: None,
        };
        let report = ValidateReport {
            run_id: run_id.clone(),
            lane: "dut".to_string(),
            kind: "module".to_string(),
            top: top.clone(),
            sandbox,
            tools: vec![failing.clone()],
            ok: false,
            declined: None,
            tools_not_run: Vec::new(),
        };
        let failure = HuntFailure {
            seed,
            run_id: run_id.clone(),
            failing_tool: "verilator".to_string(),
            failing_argv: failing.argv.clone(),
            first_error: failing.error.clone(),
            detection: "warning".to_string(),
            minimized: None,
            diff_sim: None,
            divergence: None,
            bundle: None,
        };

        let root = crate::paths::process_scratch("anvil-hunt-bundle-emit-test");
        let _ = std::fs::remove_dir_all(&root);
        let paths = ReportPaths::new(Path::new(&report.sandbox));
        let bundle =
            write_bundle(&paths, &root, seed, &cfg, &report, &failure).expect("write bundle");

        // The ref points at <root>/<run_id> with the anvil:// resource URIs.
        let dir = root.join(&run_id);
        assert_eq!(paths.root.join(&bundle.path), paths.cwd.join(&dir));
        assert_eq!(bundle.sv, format!("anvil://artifact/{run_id}/sv"));
        assert_eq!(
            bundle.introspection,
            format!("anvil://artifact/{run_id}/introspection")
        );
        assert!(bundle.manifest.is_none()); // DUT has no manifest

        // Every documented bundle file exists.
        for rel in [
            "repro.sv",
            "knobs.json",
            "introspection.json",
            "hunt-verdict.json",
            "repro.sh",
            "tool-logs/NOTE.txt",
        ] {
            assert!(dir.join(rel).exists(), "missing bundle file `{rel}`");
        }

        // repro.sv is the real regenerated artifact (deterministic from cfg):
        // byte-identical to `generate_dut_artifact` and a well-formed module.
        let repro_sv = std::fs::read_to_string(dir.join("repro.sv")).unwrap();
        assert_eq!(
            repro_sv,
            generate_dut_artifact(&cfg).expect("valid artifact").2
        );
        assert!(repro_sv.contains(&format!("module {top}")));
        assert!(repro_sv.contains("endmodule"));

        // knobs.json round-trips to the exact effective Config.
        let knobs: Config =
            serde_json::from_str(&std::fs::read_to_string(dir.join("knobs.json")).unwrap())
                .unwrap();
        assert_eq!(
            serde_json::to_value(&knobs).unwrap(),
            serde_json::to_value(&cfg).unwrap()
        );

        // introspection.json round-trips and echoes the request.
        let doc: crate::introspect::IntrospectionDocument =
            serde_json::from_str(&std::fs::read_to_string(dir.join("introspection.json")).unwrap())
                .unwrap();
        assert_eq!(doc.request.seed, seed);
        assert_eq!(doc.request.run_id, run_id);

        // hunt-verdict.json is the finding, with the self-referential `bundle`
        // ref omitted (skip_serializing_if) — it would point back here.
        let verdict_text = std::fs::read_to_string(dir.join("hunt-verdict.json")).unwrap();
        assert!(!verdict_text.contains("\"bundle\""));
        let verdict: HuntFailure = serde_json::from_str(&verdict_text).unwrap();
        assert_eq!(verdict.detection, "warning");
        assert_eq!(verdict.failing_tool, "verilator");

        // repro.sh regenerates then replays the failing tool against repro.sv,
        // with the ephemeral sandbox path substituted away.
        let script = std::fs::read_to_string(dir.join("repro.sh")).unwrap();
        assert!(script.contains("anvil --seed 1 --config knobs.json > repro.sv"));
        assert!(script.contains("'verilator' '--lint-only' 'repro.sv'"));
        assert!(!script.contains(&sv_in_sandbox)); // the dead sandbox path is gone

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn write_bundle_keeps_assignment_header_next_to_the_dut() {
        let root = crate::paths::process_scratch("anvil-hunt-include-bundle-test");
        for hierarchical in [false, true] {
            let seed = 7;
            let cfg = Config {
                seed,
                output_assignment_include: true,
                hierarchy_depth: u32::from(hierarchical),
                num_leaf_modules: u32::from(hierarchical),
                num_child_instances: u32::from(hierarchical),
                group_design_modules: hierarchical,
                ..Config::default()
            };
            let (kind, top, sv) = generate_dut_artifact(&cfg).expect("valid DUT");
            let run_id = crate::introspect::content_run_id("dut", seed, &cfg);
            let report = ValidateReport {
                run_id: run_id.clone(),
                lane: "dut".into(),
                kind,
                top,
                sandbox: root.join("validation").display().to_string(),
                tools: Vec::new(),
                ok: true,
                declined: None,
                tools_not_run: Vec::new(),
            };
            let record = HuntFailure {
                seed,
                run_id: run_id.clone(),
                failing_tool: String::new(),
                failing_argv: Vec::new(),
                first_error: None,
                detection: "fixture".into(),
                minimized: None,
                diff_sim: None,
                divergence: None,
                bundle: None,
            };
            let paths = ReportPaths::new(Path::new(&report.sandbox));
            let bundle = write_bundle(&paths, &root, seed, &cfg, &report, &record).unwrap();
            let dir = paths.root.join(&bundle.path);
            assert!(emit::references_output_assignment_header(&sv));
            assert_eq!(std::fs::read_to_string(dir.join("repro.sv")).unwrap(), sv);
            assert_eq!(
                std::fs::read_to_string(dir.join(emit::OUTPUT_ASSIGNMENT_HEADER)).unwrap(),
                emit::OUTPUT_ASSIGNMENT_HEADER_SOURCE
            );
            let document: crate::introspect::IntrospectionDocument =
                serde_json::from_slice(&std::fs::read(dir.join("introspection.json")).unwrap())
                    .unwrap();
            assert!(document.artifact.grouped_sv_path.is_none());
            assert_eq!(document.artifact.include_files.len(), 1);
            assert!(document
                .artifact
                .include_files
                .contains_key(emit::OUTPUT_ASSIGNMENT_HEADER));
            let script = std::fs::read_to_string(dir.join("regenerate.sh")).unwrap();
            assert!(script.contains("--out \"$regen_dir\""));
            assert_eq!(script.contains("--group-design-modules"), hierarchical);
        }
        std::fs::remove_dir_all(&root).expect("remove fixture files");
    }

    #[test]
    fn repro_script_uses_bundle_relative_tool_arguments() {
        let sandbox = Path::new("checkout \"before\"").join("sandbox");
        let sv = sandbox.join("dut.sv");
        let (iverilog_args, _) = crate::downstream::iverilog_module_argv(&sandbox, &sv, "dut");
        let yosys =
            crate::downstream::yosys_invocations(crate::downstream::YosysMode::WithoutAbc, &sv);
        let cases = [
            (
                "iverilog-compile",
                "iverilog",
                iverilog_args,
                "'iverilog' '-g2012' '-o' 'dut.iverilog.vvp' 'repro.sv'",
            ),
            (
                "slang",
                "slang",
                vec![
                    sv.display().to_string(),
                    "-q".to_string(),
                    "--ast-json".to_string(),
                    sandbox.join("dut.slang.json").display().to_string(),
                ],
                "'slang' 'repro.sv' '-q' '--ast-json' 'dut.slang.json'",
            ),
            (
                "yosys-without-abc",
                "yosys",
                vec!["-p".to_string(), yosys[0].1.clone()],
                "'yosys' '-p' 'read_verilog -sv \"repro.sv\"; synth -noabc; stat'",
            ),
        ];
        for (label, binary, args, expected) in cases {
            let report = ValidateReport {
                run_id: "fixture".to_string(),
                lane: "dut".to_string(),
                kind: "module".to_string(),
                top: "dut".to_string(),
                sandbox: sandbox.display().to_string(),
                tools: vec![ToolInvocation {
                    tool: label.to_string(),
                    argv: std::iter::once(binary.to_owned()).chain(args).collect(),
                    ..tool_inv(false, Some(1))
                }],
                ok: false,
                declined: None,
                tools_not_run: Vec::new(),
            };
            let script = repro_script(5, &report, "reject", None);
            assert_eq!(script.lines().last(), Some(expected), "{label}");
            assert!(script.contains("mktemp -d \"$PWD/.repro-tmp.XXXXXX\""));
        }
    }

    /// A `cross_sim_mismatch` finding has no rejecting tool, so `repro.sh` step 2
    /// points the filer at the recorded `diff_sim` excerpt instead of replaying a
    /// command. The regenerate line is still present.
    #[test]
    fn repro_script_handles_a_cross_sim_finding_with_no_failing_tool() {
        let clean = ValidateReport {
            run_id: "deadbeef".to_string(),
            lane: "dut".to_string(),
            kind: "module".to_string(),
            top: "mod_x".to_string(),
            sandbox: "anvil-validate-deadbeef".to_string(),
            tools: vec![], // validate-clean: no rejecting tool to replay
            ok: true,
            declined: None,
            tools_not_run: Vec::new(),
        };
        let script = repro_script(9, &clean, "cross_sim_mismatch", None);
        assert!(script.contains("anvil --seed 9 --config knobs.json > repro.sv"));
        assert!(script.contains("cross-simulator mismatch"));
        assert!(script.contains("hunt-verdict.json"));
    }

    /// A simulator that failed has no selected tool to replay, and the script says
    /// what actually happened and not that the two simulators disagreed.
    #[test]
    fn repro_script_names_a_failed_simulator() {
        let clean = ValidateReport {
            run_id: "deadbeef".to_string(),
            lane: "dut".to_string(),
            kind: "module".to_string(),
            top: "mod_x".to_string(),
            sandbox: "anvil-validate-deadbeef".to_string(),
            tools: vec![],
            ok: true,
            declined: None,
            tools_not_run: Vec::new(),
        };
        let script = repro_script(9, &clean, "crash", None);
        assert!(script.contains("a simulator failed"), "{script}");
        assert!(script.contains("(crash)"), "{script}");
        assert!(script.contains("diff_sim.fault"), "{script}");
        assert!(!script.contains("cross-simulator mismatch"), "{script}");
    }

    /// With `bundle_root` set but no tools selected, the sweep is all-clean, so
    /// no finding fires and **no bundle directory is written** — `bundle_root`
    /// never perturbs a clean run. Cargo-portable.
    #[test]
    fn bundle_root_writes_nothing_on_a_clean_sweep() {
        let root = crate::paths::process_scratch("anvil-hunt-bundle-clean-test");
        let _ = std::fs::remove_dir_all(&root);
        let req = HuntRequest {
            base_seed: 70,
            seeds: 2,
            config: Config::default(),
            validate: test_validate_opts("bundle-clean"),
            minimize: false,
            max_oracle_calls: 50,
            diff_sim: false,
            divergence: false,
            bundle_root: Some(root.clone()),
        };
        let report = run(&req).expect("hunt run");
        assert!(report.failures.is_empty());
        assert!(report.failures.iter().all(|f| f.bundle.is_none()));
        // No finding ⇒ the bundle root was never created.
        assert!(!root.exists());
    }
}
