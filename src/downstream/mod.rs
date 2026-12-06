//! Hardened downstream-tool invocation surface (`AGENT-INTROSPECTION-MCP.5.1`).
//!
//! This is the **single source of truth** for the acceptance-tool command
//! lines ANVIL runs against its emitted SystemVerilog: `verilator
//! --lint-only`, `yosys synth`, and `iverilog -g2012` compile/elaborate,
//! together with the warning-as-failure detection that makes a noisy-but-
//! exit-0 tool run count as a failure. These invocations were proven across
//! every phase gate (Phases 1–9, the banked `tool_matrix` reports), so they
//! are the *vetted* command lines decision `0004` requires the agent lane to
//! reuse — never a second, drift-prone set.
//!
//! ## Why this lives in the library
//!
//! Until `.5.1` these functions lived inside the `tool_matrix` **binary**, so
//! nothing else could call them. The controlled `validate` / `minimize` MCP
//! tools (`.5.2` / `.5.3`, decision `0004`) must run external tools **only via
//! the existing hardened tool_matrix invocations** — and the library cannot
//! import from a binary. Duplicating the invocations in the lib would create a
//! second source of truth that can drift, which the project's
//! full-factorization doctrine (`feedback_full_factorization.md`) and `0004`
//! ("no second source of truth") forbid. So `.5.1` *moves* them here, exactly
//! as `DIFFERENTIAL-SIMULATION.3a` moved the differential-harness helpers into
//! [`crate::diff_sim`] so the binary could `use anvil::diff_sim::{…}`.
//!
//! This is a pure, behavior-preserving extraction: `src/bin/tool_matrix.rs`
//! now `use`s these symbols instead of defining them, the serialized
//! [`ToolInvocation`] JSON shape is byte-for-byte unchanged (so banked matrix
//! reports and `--resume` checkpoints stay valid), and the matrix's own unit
//! tests plus the snapshot guard prove no drift. The default `anvil` build and
//! the `--artifact dut` byte-identical contract are untouched.
//!
//! ## Scope of `.5.1` vs `.5.2` / `.5.3`
//!
//! `.5.1` landed the *invocation primitives* only. The higher-level
//! `validate(seed, knobs, tools)` orchestration — generate into a sandboxed
//! temp dir, run these tools, ram-guard, audit-log the reproducible command
//! line — is `.5.2` ([`validate`]), and the deterministic, bounded `minimize`
//! delta-debugger ([`minimize`]) is `.5.3`. Both build on this surface, reusing
//! the one hardened invocation set rather than forking a second.

mod bounded;
pub mod netlist_equiv;
use crate::config::Config;
use crate::introspect::content_run_id;
use crate::mem_guard::{AbortReason, MemGuard, MemLimits};
use crate::{emit, Generator};
use anyhow::{anyhow, Context, Result};
pub(crate) use bounded::{bounded_output, run_bounded, signal_of, Bounded};
pub use bounded::{tool_deadline, DEFAULT_TOOL_DEADLINE, TOOL_DEADLINE_ENV};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// Yosys synthesis mode: keep the current no-ABC path, run the warning-clean
/// ABC-enabled harness path, or run both. Carries `clap::ValueEnum` so the
/// `tool_matrix` CLI can still parse `--yosys-mode` directly against this
/// (now library-owned) type.
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum YosysMode {
    WithoutAbc,
    WithAbc,
    Both,
}

/// The stable slug recorded in matrix reports and `--resume` checkpoints for a
/// given [`YosysMode`]. Kept here beside the enum so the wire form has one
/// owner.
pub fn yosys_mode_slug(mode: YosysMode) -> &'static str {
    match mode {
        YosysMode::WithoutAbc => "without-abc",
        YosysMode::WithAbc => "with-abc",
        YosysMode::Both => "both",
    }
}

/// One external-tool run: the tool label, the exact argv (including the
/// binary, so the command line is reproducible), the pass/fail verdict
/// (`success` folds in warning-as-failure), the exit code, optional captured
/// log file names, and the first warning/error string when not clean. This is
/// the structured per-tool report row both `tool_matrix` and the agent
/// `validate` tool return; its serde shape is a stable wire contract.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInvocation {
    pub tool: String,
    pub argv: Vec<String>,
    pub success: bool,
    pub exit_code: Option<i32>,
    pub stdout_log: Option<String>,
    pub stderr_log: Option<String>,
    pub error: Option<String>,
    /// The tool's observed version string (`<binary> --version`, first non-empty
    /// line), captured **only** by the tool-version-vs-version divergence axis
    /// (`ACCEPTANCE-DIVERGENCE-HUNTING.2e`, via [`tool_version`] +
    /// [`validate_tool_specs`]). `None` on every default path — the fixed-binary
    /// `run_*` invocations never run `--version`, so their serialized wire shape
    /// (banked `tool_matrix` reports and `--resume` checkpoints) stays
    /// byte-for-byte unchanged: `#[serde(default, skip_serializing_if)]` keeps the
    /// field off the wire when `None` and lets pre-`.2e` checkpoints deserialize.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    /// The signal that ended the tool, if one did (`TRUST-HARDENING.21`). Off the wire
    /// when `None`, so a banked report of tools that exited normally is byte-identical.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<i32>,
    /// The tool passed its deadline and was killed. Off the wire when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub timed_out: bool,
    /// The tool reported a fault in itself ([`tool_internal_fault`]), whatever it exited
    /// with. Off the wire when false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub internal_fault: bool,
}

/// A tool's own report of a fault in itself, as opposed to a verdict on the input
/// (`TRUST-HARDENING.23`). Exit codes do not show this. Verilator exits 1, which is the
/// same as an ordinary refusal, and Icarus prints `internal error:` and exits 0, which
/// reads as a clean accept.
///
/// Each pattern comes from real output on a reproducer. Yosys has none, because no run
/// has shown what its report looks like, and guessing could turn a real refusal into a
/// false crash.
pub fn tool_internal_fault(tool_name: &str, stdout: &str, stderr: &str) -> Option<String> {
    let mut lines = stdout.lines().chain(stderr.lines()).map(str::trim_start);
    match tool_name {
        "verilator" => lines.find(|line| line.starts_with("%Error: Internal Error")),
        "iverilog-compile" => lines.find(|line| line.contains(": internal error:")),
        _ => None,
    }
    .map(ToOwned::to_owned)
}

/// True for the signals a process gets from its own fault, as opposed to being told
/// to stop by something outside it: illegal instruction, abort, bus error, arithmetic
/// fault, segmentation fault. `SIGBUS` is numbered differently on Linux.
fn is_fault_signal(signal: i32) -> bool {
    let bus = if cfg!(target_os = "linux") { 7 } else { 10 };
    matches!(signal, 4 | 6 | 8 | 11) || signal == bus
}

/// A per-tool **acceptance verdict** — the trinary the downstream tools actually
/// express, derived from one [`ToolInvocation`]. `SCHEMA-DERIVED`: a pure
/// projection of the recorded invocation (no new computed truth, no behavioural
/// oracle — decision `0004`/`0011`).
///
/// A tool that dies on a fault or passes its deadline has not given an opinion on the
/// artifact, so those get verdicts of their own (`TRUST-HARDENING.21`). They were all
/// `Reject` once, which filed a segfault with ordinary rejections.
///
/// This is the **single accept/warn/reject classifier** in ANVIL. The `hunt`
/// loop's finding detection (`BUG-HUNT-ORCHESTRATION`) and the
/// acceptance-divergence detector (`ACCEPTANCE-DIVERGENCE-HUNTING`, decision
/// `0019`) both derive from [`tool_verdict`], so the accept/warn/reject
/// definition lives in exactly one place — never a second, drift-prone classifier
/// (`feedback_full_factorization`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolVerdict {
    /// The tool accepts the artifact: a clean run that succeeded
    /// (`ToolInvocation.success == true`).
    Accept,
    /// The tool exited cleanly (`exit_code == Some(0)`) but did **not** succeed —
    /// a warning fired (`first_tool_warning` folds it into `success == false`).
    /// ANVIL output is warning-clean by construction, so any warning is a finding.
    Warn,
    /// The tool rejects the artifact: a non-zero (or unknown) exit code.
    Reject,
    /// The tool died of its own fault, on a signal such as `SIGSEGV` or `SIGABRT`, exited
    /// `128 + signal` as a wrapper script reports one, or reported an internal fault.
    /// Always a tool bug.
    Crash,
    /// The tool passed its deadline and was killed. A hang, or a tool too slow for the
    /// deadline, which is what `ANVIL_TOOL_DEADLINE_SECS` is for.
    Timeout,
    /// Something outside the tool stopped it, such as `ram_guard` or a user. Says
    /// nothing about the artifact or the tool.
    Interrupted,
    /// It never started, which says nothing about the design: an installation
    /// problem, and not an answer from the tool.
    NotStarted,
}

/// Whether a run never got as far as being a process. A process that ran has an
/// exit code, or on Unix a signal in its place, so having neither means the spawn
/// failed. Read from the result and not from a `PATH` search, which would have to
/// know about `.exe` and would race with the run.
pub fn never_started(inv: &ToolInvocation) -> bool {
    !inv.success && !inv.timed_out && inv.exit_code.is_none() && inv.signal.is_none()
}

/// Classify one [`ToolInvocation`] into its [`ToolVerdict`]. The single source of
/// truth for "what did this tool decide about this artifact?" — reused by the
/// `hunt` loop's finding detection and the acceptance-divergence detector
/// (`ACCEPTANCE-DIVERGENCE-HUNTING`), so the accept/warn/reject definition is not
/// forked. Byte-identical in effect to the prior inline `hunt::classify_detection`
/// for a non-succeeding invocation (`exit_code == Some(0)` ⇒ warn, else reject).
pub fn tool_verdict(inv: &ToolInvocation) -> ToolVerdict {
    let wrapper_fault = inv
        .exit_code
        .is_some_and(|code| code > 128 && is_fault_signal(code - 128));
    if inv.timed_out {
        ToolVerdict::Timeout
    } else if inv.internal_fault || inv.signal.is_some_and(is_fault_signal) || wrapper_fault {
        ToolVerdict::Crash
    } else if inv.signal.is_some() {
        ToolVerdict::Interrupted
    } else if never_started(inv) {
        ToolVerdict::NotStarted
    } else if inv.success {
        ToolVerdict::Accept
    } else if inv.exit_code == Some(0) {
        ToolVerdict::Warn
    } else {
        ToolVerdict::Reject
    }
}

/// Run `verilator --lint-only` on a single emitted module.
///
/// `language` is the optional `SV-VERSION-TARGETING.2b.2` per-version
/// acceptance selector: `Some("1800-2017")` prepends `--language 1800-2017`
/// (Verilator's IEEE 1800 standard selector) so the corpus is checked in its
/// matching standard mode; `None` reproduces today's exact argv byte-for-byte.
pub fn run_verilator(
    bin: &str,
    out_dir: &Path,
    sv_path: &Path,
    stem: &str,
    language: Option<&str>,
) -> Result<ToolInvocation> {
    let mut argv = vec!["--lint-only".to_string()];
    if let Some(lang) = language {
        argv.push("--language".to_string());
        argv.push(lang.to_string());
    }
    argv.push(sv_path.display().to_string());
    run_tool("verilator", bin, argv, out_dir, stem)
}

/// Run `verilator --lint-only --top-module <top>` on a multi-file design.
///
/// See [`run_verilator`] for the `language` per-version selector (`None` =
/// today's exact argv).
pub fn run_verilator_design(
    bin: &str,
    out_dir: &Path,
    sv_paths: &[PathBuf],
    top: &str,
    language: Option<&str>,
) -> Result<ToolInvocation> {
    let mut argv = vec!["--lint-only".to_string()];
    if let Some(lang) = language {
        argv.push("--language".to_string());
        argv.push(lang.to_string());
    }
    argv.push("--top-module".to_string());
    argv.push(top.to_string());
    argv.extend(sv_paths.iter().map(|path| path.display().to_string()));
    run_tool("verilator", bin, argv, out_dir, top)
}

/// Run `iverilog -g2012` compile/elaborate on a single emitted module,
/// removing the produced `.vvp` on success (acceptance check only — no
/// testbench is run).
pub fn run_iverilog_compile(
    bin: &str,
    out_dir: &Path,
    sv_path: &Path,
    stem: &str,
) -> Result<ToolInvocation> {
    let (argv, output) = iverilog_module_argv(out_dir, sv_path, stem);
    let invocation = run_tool("iverilog-compile", bin, argv, out_dir, stem)?;
    if invocation.success {
        let _ = std::fs::remove_file(output);
    }
    Ok(invocation)
}

/// Run `iverilog -g2012 -s <top>` compile/elaborate on a multi-file design,
/// removing the produced `.vvp` on success.
pub fn run_iverilog_compile_design(
    bin: &str,
    out_dir: &Path,
    sv_paths: &[PathBuf],
    top: &str,
) -> Result<ToolInvocation> {
    let (argv, output) = iverilog_design_argv(out_dir, sv_paths, top);
    let invocation = run_tool("iverilog-compile", bin, argv, out_dir, top)?;
    if invocation.success {
        let _ = std::fs::remove_file(output);
    }
    Ok(invocation)
}

/// Run `sv2v <sv>` transpile (SystemVerilog → Verilog-2005) on a single emitted
/// module as a pure **accept/reject** acceptance check
/// (`DOWNSTREAM-ADAPTER-EXPANSION.2b.1`, decision `0020`). A clean exit means
/// sv2v parsed + elaborated + transpiled the module; a non-zero exit (or a
/// warning) is a finding. sv2v writes the transpiled Verilog to stdout, which
/// [`run_tool`] captures into a log only when the run is not clean — this is an
/// acceptance gate, never a behavioural oracle (decision `0004`): ANVIL does not
/// treat the transpiled Verilog as golden semantics.
pub fn run_sv2v(bin: &str, out_dir: &Path, sv_path: &Path, stem: &str) -> Result<ToolInvocation> {
    run_tool(
        "sv2v",
        bin,
        vec![sv_path.display().to_string()],
        out_dir,
        stem,
    )
}

/// Run `sv2v --top=<top> <files...>` transpile on a multi-file design as an
/// accept/reject acceptance check. `--top=<top>` pins the elaboration root,
/// mirroring the `-top` / `--top-module` / `-s <top>` pins the other design
/// adapters use.
pub fn run_sv2v_design(
    bin: &str,
    out_dir: &Path,
    sv_paths: &[PathBuf],
    top: &str,
) -> Result<ToolInvocation> {
    let mut argv = vec![format!("--top={top}")];
    argv.extend(sv_paths.iter().map(|path| path.display().to_string()));
    run_tool("sv2v", bin, argv, out_dir, top)
}

/// The file name slang dumps its `--ast-json` projection into for `<stem>`, beside
/// the artifact in the sandbox. Owned here so [`run_slang`] (which writes it) and
/// [`SlangAdapter::extract_facts`] (which reads it) agree on one path.
pub fn slang_ast_json_name(stem: &str) -> String {
    format!("{stem}.slang.json")
}

/// Run `slang <sv> -q --ast-json <stem>.slang.json` elaboration on a single
/// emitted module (`DOWNSTREAM-ADAPTER-EXPANSION.2c.1`, decision `0020`). slang
/// is a strict, fast, independent SystemVerilog front-end (parser + name
/// resolution + type check + elaboration), so a clean exit is an *acceptance*
/// verdict (parsed + elaborated); a non-zero exit, or a `warning:` line, is a
/// finding. `-q` suppresses non-essential status so the captured streams hold
/// only real diagnostics. The `--ast-json` side-file is the SCHEMA-DERIVED fact
/// source [`SlangAdapter::extract_facts`] projects (top/ports/instances) — never
/// a behavioural oracle (decision `0004`): the AST is the *tool's* report, not
/// ANVIL-computed function.
pub fn run_slang(bin: &str, out_dir: &Path, sv_path: &Path, stem: &str) -> Result<ToolInvocation> {
    let json_path = out_dir.join(slang_ast_json_name(stem));
    let argv = vec![
        sv_path.display().to_string(),
        "-q".to_string(),
        "--ast-json".to_string(),
        json_path.display().to_string(),
    ];
    run_tool("slang", bin, argv, out_dir, stem)
}

/// Run `slang <files...> --top <top> -q --ast-json <top>.slang.json` elaboration
/// on a multi-file design. `--top <top>` pins the elaboration root (slang's
/// top-instantiation selector), mirroring the `--top-module` / `-s <top>` /
/// `--top=<top>` pins the other design adapters use.
pub fn run_slang_design(
    bin: &str,
    out_dir: &Path,
    sv_paths: &[PathBuf],
    top: &str,
) -> Result<ToolInvocation> {
    let json_path = out_dir.join(slang_ast_json_name(top));
    let mut argv: Vec<String> = sv_paths
        .iter()
        .map(|path| path.display().to_string())
        .collect();
    argv.push("--top".to_string());
    argv.push(top.to_string());
    argv.push("-q".to_string());
    argv.push("--ast-json".to_string());
    argv.push(json_path.display().to_string());
    run_tool("slang", bin, argv, out_dir, top)
}

/// Build the `iverilog -g2012 -o <stem>.iverilog.vvp <sv>` argv for a single
/// module and return it with the output `.vvp` path.
pub fn iverilog_module_argv(out_dir: &Path, sv_path: &Path, stem: &str) -> (Vec<String>, PathBuf) {
    let output = out_dir.join(format!("{stem}.iverilog.vvp"));
    (
        vec![
            "-g2012".to_string(),
            "-o".to_string(),
            output.display().to_string(),
            sv_path.display().to_string(),
        ],
        output,
    )
}

/// Build the `iverilog -g2012 -s <top> -o <top>.iverilog.vvp <files...>` argv
/// for a multi-file design and return it with the output `.vvp` path.
pub fn iverilog_design_argv(
    out_dir: &Path,
    sv_paths: &[PathBuf],
    top: &str,
) -> (Vec<String>, PathBuf) {
    let output = out_dir.join(format!("{top}.iverilog.vvp"));
    let mut argv = vec![
        "-g2012".to_string(),
        "-s".to_string(),
        top.to_string(),
        "-o".to_string(),
        output.display().to_string(),
    ];
    argv.extend(sv_paths.iter().map(|path| path.display().to_string()));
    (argv, output)
}

/// Run the Yosys synthesis acceptance script(s) for `mode` on a single module.
pub fn run_yosys(
    mode: YosysMode,
    bin: &str,
    out_dir: &Path,
    sv_path: &Path,
    stem: &str,
) -> Result<Vec<ToolInvocation>> {
    let mut invocations = Vec::new();
    for (tool_label, script) in yosys_invocations(mode, sv_path) {
        invocations.push(run_tool(
            tool_label,
            bin,
            vec!["-p".to_string(), script],
            out_dir,
            stem,
        )?);
    }
    Ok(invocations)
}

/// Run the Yosys synthesis acceptance script(s) for `mode` on a multi-file
/// design.
pub fn run_yosys_design(
    mode: YosysMode,
    bin: &str,
    out_dir: &Path,
    sv_paths: &[PathBuf],
    top: &str,
) -> Result<Vec<ToolInvocation>> {
    let mut invocations = Vec::new();
    for (tool_label, script) in yosys_design_invocations(mode, sv_paths, top) {
        invocations.push(run_tool(
            tool_label,
            bin,
            vec!["-p".to_string(), script],
            out_dir,
            top,
        )?);
    }
    Ok(invocations)
}

/// The Yosys `-p` script(s) for a single module under `mode`. `without-abc`
/// is the stable baseline (`synth -noabc; stat`); `with-abc` is the warning-clean ABC
/// path. Its script is spelled out because Yosys removed `abc -fast`, and this is what
/// that flag ran: `strash; dretime; map`. ABC's current default script took 495 s on a
/// 58-line generated module, in `&fraig -x`, against 0.30 s for this one, so plain `abc`
/// is not an equivalent (`YOSYS-ABC-COMPAT.1`, `.2`).
pub fn yosys_invocations(mode: YosysMode, sv_path: &Path) -> Vec<(&'static str, String)> {
    let escaped = escape_for_double_quotes(sv_path);
    match mode {
        YosysMode::WithoutAbc => vec![(
            "yosys-without-abc",
            format!("read_verilog -sv \"{escaped}\"; synth -noabc; stat"),
        )],
        YosysMode::WithAbc => vec![(
            "yosys-with-abc",
            format!(
                "read_verilog -sv \"{escaped}\"; synth -noabc; abc -script \"+strash;dretime;map\"; opt -fast; stat; check"
            ),
        )],
        YosysMode::Both => vec![
            (
                "yosys-without-abc",
                format!("read_verilog -sv \"{escaped}\"; synth -noabc; stat"),
            ),
            (
                "yosys-with-abc",
                format!(
                    "read_verilog -sv \"{escaped}\"; synth -noabc; abc -script \"+strash;dretime;map\"; opt -fast; stat; check"
                ),
            ),
        ],
    }
}

/// The Yosys `-p` script(s) for a multi-file design under `mode`, pinned to
/// `-top <top>` and closed with `check`.
pub fn yosys_design_invocations(
    mode: YosysMode,
    sv_paths: &[PathBuf],
    top: &str,
) -> Vec<(&'static str, String)> {
    let escaped_files = escape_paths_for_double_quotes(sv_paths);
    match mode {
        YosysMode::WithoutAbc => vec![(
            "yosys-without-abc",
            format!(
                "read_verilog -sv {escaped_files}; synth -top {top} -noabc; stat; check"
            ),
        )],
        YosysMode::WithAbc => vec![(
            "yosys-with-abc",
            format!(
                "read_verilog -sv {escaped_files}; synth -top {top} -noabc; abc -script \"+strash;dretime;map\"; opt -fast; stat; check"
            ),
        )],
        YosysMode::Both => vec![
            (
                "yosys-without-abc",
                format!(
                    "read_verilog -sv {escaped_files}; synth -top {top} -noabc; stat; check"
                ),
            ),
            (
                "yosys-with-abc",
                format!(
                    "read_verilog -sv {escaped_files}; synth -top {top} -noabc; abc -script \"+strash;dretime;map\"; opt -fast; stat; check"
                ),
            ),
        ],
    }
}

/// Spawn one external tool, capture stdout/stderr, fold warning-as-failure
/// into `success`, and persist the streams as `.log` sidecars in `out_dir`
/// when the run is not clean. A spawn failure (tool absent) is reported as a
/// non-`success` [`ToolInvocation`] with the OS error, never a panic — so a
/// missing tool degrades gracefully.
pub fn run_tool(
    tool_name: &str,
    binary: &str,
    mut argv: Vec<String>,
    out_dir: &Path,
    stem: &str,
) -> Result<ToolInvocation> {
    let grouped_dir = out_dir.join(crate::manifest::GROUPED_DESIGN_DIR);
    let grouped = argv.iter().map(Path::new).any(|path| {
        path.extension().is_some_and(|extension| extension == "sv")
            && path.parent() == Some(grouped_dir.as_path())
    });
    let include_dir = if grouped { &grouped_dir } else { out_dir };
    if include_dir.join(emit::OUTPUT_ASSIGNMENT_HEADER).is_file() {
        add_assignment_include_dir(tool_name, &mut argv, include_dir);
    }
    run_tool_within(tool_name, binary, argv, out_dir, stem, tool_deadline())
}

fn add_assignment_include_dir(tool_name: &str, argv: &mut Vec<String>, dir: &Path) {
    match tool_name {
        "verilator" => argv.insert(0, format!("-I{}", dir.display())),
        "iverilog-compile" | "sv2v" | "slang" => {
            argv.splice(..0, ["-I".to_string(), dir.display().to_string()]);
        }
        _ => {}
    }
}

/// A temporary directory for one tool run, inside its output directory, gone when this
/// drops. Tools put their temporary files where `TMPDIR` says, and otherwise those land
/// on the system disk, off this volume (`0031`). A failed or killed Yosys leaves its
/// `yosys-abc` directory behind, and removing the whole root covers that whatever the
/// cause (`YOSYS-ABC-COMPAT.3`).
struct RunTempRoot(PathBuf);

impl RunTempRoot {
    fn create(out_dir: &Path, stem: &str, tool_name: &str) -> Result<Self> {
        let path = out_dir.join(format!(".tmp-{stem}-{tool_name}-{}", std::process::id()));
        std::fs::create_dir_all(&path)?;
        // Absolute, since a tool may change directory before it uses this.
        Ok(Self(path.canonicalize()?))
    }
}

impl Drop for RunTempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run_tool_within(
    tool_name: &str,
    binary: &str,
    argv: Vec<String>,
    out_dir: &Path,
    stem: &str,
    deadline: Duration,
) -> Result<ToolInvocation> {
    let temp_root = RunTempRoot::create(out_dir, stem, tool_name)?;
    let mut command = Command::new(binary);
    command
        .args(&argv)
        .env("TMPDIR", &temp_root.0)
        .env("TMP", &temp_root.0)
        .env("TEMP", &temp_root.0);
    let run = run_bounded(&mut command, deadline);
    drop(temp_root);
    match run {
        Ok(Bounded { output, timed_out }) => {
            let warning = first_tool_warning(
                tool_name,
                String::from_utf8_lossy(&output.stdout).as_ref(),
                String::from_utf8_lossy(&output.stderr).as_ref(),
            );
            let signal = signal_of(&output.status);
            let fault = tool_internal_fault(
                tool_name,
                String::from_utf8_lossy(&output.stdout).as_ref(),
                String::from_utf8_lossy(&output.stderr).as_ref(),
            );
            let internal_fault = fault.is_some();
            let success =
                !timed_out && !internal_fault && output.status.success() && warning.is_none();
            let error = if let Some(fault) = fault {
                Some(fault)
            } else if timed_out {
                Some(format!(
                    "{tool_name} passed its {} s deadline and was killed",
                    deadline.as_secs()
                ))
            } else if let Some(signal) = signal {
                Some(format!("{tool_name} was ended by signal {signal}"))
            } else {
                warning
            };
            let stdout_log = write_tool_log_if_needed(
                out_dir,
                stem,
                tool_name,
                "stdout",
                &output.stdout,
                !success,
            )?;
            let stderr_log = write_tool_log_if_needed(
                out_dir,
                stem,
                tool_name,
                "stderr",
                &output.stderr,
                !success,
            )?;
            Ok(ToolInvocation {
                tool: tool_name.to_string(),
                argv: std::iter::once(binary.to_string()).chain(argv).collect(),
                success,
                exit_code: output.status.code(),
                stdout_log,
                stderr_log,
                error,
                // Version is captured only on the opt-in version-vs-version axis
                // (`validate_tool_specs`); the default path stays byte-identical.
                version: None,
                signal,
                timed_out,
                internal_fault,
            })
        }
        Err(err) => Ok(ToolInvocation {
            signal: None,
            timed_out: false,
            internal_fault: false,
            tool: tool_name.to_string(),
            argv: std::iter::once(binary.to_string()).chain(argv).collect(),
            success: false,
            exit_code: None,
            stdout_log: None,
            stderr_log: None,
            error: Some(err.to_string()),
            version: None,
        }),
    }
}

/// Best-effort capture of a tool binary's observed version string by running
/// `<binary> --version` and returning its first non-empty line (stdout, falling
/// back to stderr — Icarus prints its banner there). Returns `None` if the spawn
/// fails or yields no text.
///
/// Used by the live adapter catalog and the tool-version divergence axis.
/// Fixed-binary validation needs no version probe. A missing version never
/// blocks a validation run.
pub fn tool_version(binary: &str) -> Option<String> {
    // Icarus and vvp refuse `--version`, and printed that refusal as their version.
    let name = Path::new(binary).file_stem().and_then(|stem| stem.to_str());
    let flag = if matches!(name, Some("iverilog" | "vvp")) {
        "-V"
    } else {
        "--version"
    };
    let output = bounded_output(Command::new(binary).arg(flag)).ok()?;
    let first_non_empty = |text: &str| -> Option<String> {
        text.lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(ToOwned::to_owned)
    };
    first_non_empty(String::from_utf8_lossy(&output.stdout).as_ref())
        .or_else(|| first_non_empty(String::from_utf8_lossy(&output.stderr).as_ref()))
}

/// Whether a Yosys warning reports an optimization Yosys chose not to apply, rather than
/// anything about the RTL (`SIGNOFF-AUTOMATION-EXPANSION.4b`). `peepopt`'s `shiftadd` rule
/// declines a rewrite whose padding would exceed its resource limit and says so:
///
/// ```text
/// candiate for shiftadd optimization (shifting 'a' by 'b - 3' bits) was ignored to avoid
/// high resource usage, see help peepopt
/// ```
///
/// Yosys spells it `candiate`, so the match starts after that word and survives a spelling
/// fix. **Both phrases are required**, so this exempts that one sentence and no other
/// shiftadd message. `scripts/yosys_warning_census.py` found no other message of this kind,
/// and `result of shift operation is always constant` is a true statement about generated
/// logic that must stay a failure.
fn is_yosys_ignored_optimization(line: &str) -> bool {
    line.contains("for shiftadd optimization")
        && line.contains("was ignored to avoid high resource usage")
}

/// The first warning line a tool emitted, per-tool. A warning is a *failure*
/// for ANVIL's signoff bar (the generated RTL must be boringly clean), so
/// `run_tool` folds a non-`None` result into `success = false`. Verilator uses
/// `%Warning-…`; Yosys uses `Warning:` / `: Warning:`; iverilog is matched
/// case-insensitively on `warning:`.
///
/// One Yosys message is exempt, by its exact wording: [`is_yosys_ignored_optimization`].
pub fn first_tool_warning(tool_name: &str, stdout: &str, stderr: &str) -> Option<String> {
    match tool_name {
        "verilator" => stdout
            .lines()
            .chain(stderr.lines())
            .map(str::trim_start)
            .find(|line| line.starts_with("%Warning-"))
            .map(ToOwned::to_owned),
        tool_name if tool_name.starts_with("yosys") => stdout
            .lines()
            .chain(stderr.lines())
            .map(str::trim_start)
            .find(|line| {
                (line.starts_with("Warning:") || line.contains(": Warning:"))
                    && !is_yosys_ignored_optimization(line)
            })
            .map(ToOwned::to_owned),
        "iverilog-compile" => stdout
            .lines()
            .chain(stderr.lines())
            .map(str::trim_start)
            .find(|line| line.to_ascii_lowercase().contains("warning:"))
            .map(ToOwned::to_owned),
        // `DOWNSTREAM-ADAPTER-EXPANSION.2b.1` — sv2v transpile warnings are a
        // finding (the RTL must transpile cleanly). Matched case-insensitively on
        // `warning:`, like iverilog; sv2v's transpiled Verilog on stdout uses
        // generated identifiers that never contain the `warning:` token.
        "sv2v" => stdout
            .lines()
            .chain(stderr.lines())
            .map(str::trim_start)
            .find(|line| line.to_ascii_lowercase().contains("warning:"))
            .map(ToOwned::to_owned),
        // `DOWNSTREAM-ADAPTER-EXPANSION.2c.1` — slang elaboration warnings are a
        // finding (the RTL must elaborate cleanly). Matched case-insensitively on
        // `warning:`, like iverilog/sv2v; slang's diagnostics are
        // `file:line:col: warning: …`, while its `0 warnings` build summary has no
        // colon after `warning`, so it is not a false positive.
        "slang" => stdout
            .lines()
            .chain(stderr.lines())
            .map(str::trim_start)
            .find(|line| line.to_ascii_lowercase().contains("warning:"))
            .map(ToOwned::to_owned),
        _ => None,
    }
}

/// Persist a captured stream as `<stem>.<tool>.<stream>.log` in `out_dir`,
/// returning the file name. Skipped (returns `None`) when the stream is empty
/// and the run did not fail; on failure a clean run still writes the (possibly
/// empty) log so the failure is inspectable.
fn write_tool_log_if_needed(
    out_dir: &Path,
    stem: &str,
    tool_name: &str,
    stream: &str,
    bytes: &[u8],
    always_write_on_failure: bool,
) -> Result<Option<String>> {
    if bytes.is_empty() && !always_write_on_failure {
        return Ok(None);
    }
    let file_name = format!("{stem}.{tool_name}.{stream}.log");
    let path = out_dir.join(&file_name);
    std::fs::write(&path, bytes).with_context(|| format!("write {}", path.display()))?;
    Ok(Some(file_name))
}

/// Escape a path for embedding inside a double-quoted Yosys `-p` script
/// argument (backslash and double-quote).
pub fn escape_for_double_quotes(path: &Path) -> String {
    path.display()
        .to_string()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
}

/// Join several paths as space-separated double-quoted, escaped tokens for a
/// Yosys `read_verilog` script.
pub fn escape_paths_for_double_quotes(paths: &[PathBuf]) -> String {
    paths
        .iter()
        .map(|path| format!("\"{}\"", escape_for_double_quotes(path)))
        .collect::<Vec<_>>()
        .join(" ")
}

// ---------------------------------------------------------------------------
// AGENT-INTROSPECTION-MCP.5.2 — the controlled `validate` orchestration.
//
// Generate the DUT artifact for `(seed, knobs)` deterministically into a fresh
// per-run *sandbox* directory, run the selected vetted acceptance tools (the
// `run_*` primitives above), optionally decline before a spawn when a memory
// ceiling is crossed, and return a structured report whose every tool entry
// carries its exact reproducible argv (which the MCP layer audit-logs).
// Guardrails per decision `0004`: no arbitrary shell (a fixed tool allow-list,
// fixed binary names), no arbitrary filesystem write (the sandbox root is fixed
// by the caller, never the agent), and a ram-guard decline path.
// ---------------------------------------------------------------------------

/// One acceptance tool the agent may ask `validate` to run. A fixed
/// allow-list: there is no arbitrary-command tool and no agent-supplied binary
/// path — the binaries are the standard names (decision `0004`: "only fixed,
/// vetted tool invocations").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, clap::ValueEnum)]
pub enum AcceptanceTool {
    Verilator,
    Yosys,
    Iverilog,
    /// `DOWNSTREAM-ADAPTER-EXPANSION.2b.1` — the first *new* adapter beyond the
    /// three originals (decision `0020`): an `sv2v` SystemVerilog→Verilog-2005
    /// transpile accept/reject column. Still on the fixed allow-list (a vetted,
    /// fixed binary name — not agent-supplied).
    Sv2v,
    /// `DOWNSTREAM-ADAPTER-EXPANSION.2c.1` — the second new adapter (decision
    /// `0020`): `slang`, a strict, fast, independent SystemVerilog elaborator. It
    /// is the *richer* adapter — the first to expose the optional
    /// [`Adapter::extract_facts`] hook (a SCHEMA-DERIVED `slang --ast-json`
    /// projection of top/ports/instances). Still on the fixed allow-list.
    Slang,
}

/// Why a selected tool was not run on an artifact, recorded so that a clean result
/// says what it covers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolNotRun {
    pub tool: String,
    pub reason: String,
}

/// Why Yosys and Icarus are recorded as not run on a `union soft` artifact, on the
/// ruling in decision `0010`. Neither has a 1800-2023 mode, and a tool not reading a
/// standard it does not claim is not a bug in that tool.
pub const SOFT_UNION_NOT_READ: &str =
    "the artifact holds union soft, an IEEE 1800-2023 construct this tool cannot parse";

/// Whether this emitted text holds the `union soft` overlay. Read from the artifact
/// and not from the knobs, since a probability below 1 may not fire on a given seed.
pub fn holds_soft_union(sv: &str) -> bool {
    sv.contains("union soft")
}

/// The Verilator `--language` selector for a config's target, or `None` at the
/// default target, which keeps the argv byte-identical to what it has always been.
pub fn verilator_language_for(cfg: &Config) -> Option<&'static str> {
    (cfg.sv_version != crate::config::SvVersion::default()).then(|| cfg.sv_version.ieee_standard())
}

impl AcceptanceTool {
    /// Whether this tool can parse `union soft`. `sv2v` and `slang` are not on this
    /// host and have never been measured on it, so they run, and answer for themselves.
    pub fn reads_soft_union(&self) -> bool {
        !matches!(self, Self::Yosys | Self::Iverilog)
    }

    /// Parse the agent-facing tool name. Returns `None` for anything off the
    /// allow-list — the caller turns that into a clean error, never a spawn.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "verilator" => Some(Self::Verilator),
            "yosys" => Some(Self::Yosys),
            "iverilog" => Some(Self::Iverilog),
            "sv2v" => Some(Self::Sv2v),
            "slang" => Some(Self::Slang),
            _ => None,
        }
    }

    /// The fixed binary name. Not agent-overridable.
    pub fn binary(self) -> &'static str {
        match self {
            Self::Verilator => "verilator",
            Self::Yosys => "yosys",
            Self::Iverilog => "iverilog",
            Self::Sv2v => "sv2v",
            Self::Slang => "slang",
        }
    }

    /// The registered [`Adapter`] for this built-in tool kind
    /// (`DOWNSTREAM-ADAPTER-EXPANSION.2a.1`, decision `0020`). The enum stays the
    /// canonical built-in identity (`feedback_never_retire_strategies`); the
    /// closed [`adapters`] registry is its pluggable home, so `validate`
    /// dispatches through `tool.adapter().run(&cx)` rather than a hard-coded
    /// match — byte-identical, because each built-in adapter's `run` delegates
    /// verbatim to the existing `run_*` primitives.
    pub fn adapter(self) -> &'static dyn Adapter {
        match self {
            Self::Verilator => &VERILATOR_ADAPTER,
            Self::Yosys => &YOSYS_ADAPTER,
            Self::Iverilog => &ICARUS_ADAPTER,
            Self::Sv2v => &SV2V_ADAPTER,
            Self::Slang => &SLANG_ADAPTER,
        }
    }
}

/// The artifact an [`Adapter`] runs against: a single leaf module (one `.sv`) or
/// a multi-file design (several `.sv` + a declared top), mirroring the
/// module-vs-design split the `run_*` / `run_*_design` primitives already draw.
/// All fields are references, so it is `Copy` and built once per `validate` run.
#[derive(Clone, Copy)]
pub enum AdapterTarget<'a> {
    /// A single leaf module: its `.sv` path and the `<stem>` log/name root.
    Module { sv_path: &'a Path, stem: &'a str },
    /// A multi-file design: the emitted `.sv` paths and the declared top name.
    Design {
        sv_paths: &'a [PathBuf],
        top: &'a str,
    },
}

impl AdapterTarget<'_> {
    /// The `<stem>` an adapter uses for per-artifact side files / log roots: a
    /// module's stem, or a design's top name. Lets a fact-bearing adapter (slang)
    /// locate the side file its [`Adapter::run`] wrote (`<stem>.slang.json`) from
    /// the same [`AdapterRunCx`] without re-threading the path.
    pub fn stem(&self) -> &str {
        match self {
            AdapterTarget::Module { stem, .. } => stem,
            AdapterTarget::Design { top, .. } => top,
        }
    }
}

/// The uniform context one [`Adapter`] needs to run an acceptance check over a
/// sandboxed artifact: the resolved binary to spawn, the output directory, the
/// module-vs-design [`AdapterTarget`], and the two per-tool selectors (the Yosys
/// mode and the Verilator IEEE-1800 `--language` bound). It carries everything
/// the existing `run_verilator` / `run_yosys` / `run_iverilog_compile`
/// primitives take, so a built-in adapter's [`Adapter::run`] is a verbatim
/// delegation to them.
pub struct AdapterRunCx<'a> {
    /// The binary to spawn. On the fixed acceptance path this is
    /// [`Adapter::binary`]; the version axis (`.2a.3`) passes a caller-supplied
    /// path for the same allow-listed kind (decision `0019.2f`).
    pub binary: &'a str,
    /// The sandbox directory the artifact lives in and tool logs are written to.
    pub out_dir: &'a Path,
    /// The artifact under test.
    pub target: AdapterTarget<'a>,
    /// Yosys synthesis mode (ignored by non-Yosys adapters).
    pub yosys_mode: YosysMode,
    /// Verilator IEEE-1800 `--language` bound (`None` = byte-identical default
    /// argv; ignored by non-Verilator adapters).
    pub language: Option<&'a str>,
}

/// The richer **structured-fact projection** a fact-bearing [`Adapter`] exposes
/// beyond the accept/warn/reject verdict (`DOWNSTREAM-ADAPTER-EXPANSION.2c.1`,
/// decision `0020`) — the first being `slang`'s `--ast-json`. It is
/// `SCHEMA-DERIVED`: a pure projection of *the tool's own* elaboration output
/// (top / ports / instances), **never** an ANVIL-computed behavioural oracle (the
/// decision-`0004` ceiling). A tool that reports no facts (or whose side file is
/// absent/unparseable) simply yields `None` — the friendly absent-tool no-op.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdapterFacts {
    /// The adapter that produced these facts (its [`Adapter::id`], e.g. `"slang"`).
    pub adapter: String,
    /// The elaborated top instance name the tool reports.
    pub top: String,
    /// The top's ports, as the tool's AST reports them (in AST order).
    pub ports: Vec<AdapterPortFact>,
    /// The top's direct child instances, as the tool's AST reports them.
    pub instances: Vec<AdapterInstanceFact>,
}

/// One port of an [`AdapterFacts`] top, projected verbatim from the tool's AST.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdapterPortFact {
    /// The port name.
    pub name: String,
    /// The port direction, as the tool spells it (e.g. slang's `"In"` / `"Out"` /
    /// `"InOut"`). Kept verbatim — a SCHEMA-DERIVED projection, not renormalized.
    pub direction: String,
    /// The port type, as the tool spells it (e.g. slang's `"logic[3:0]"`).
    #[serde(rename = "type")]
    pub ty: String,
}

/// One direct child instance of an [`AdapterFacts`] top, projected from the AST.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdapterInstanceFact {
    /// The instance name.
    pub name: String,
    /// The instantiated definition (module) name.
    pub definition: String,
}

/// One vetted downstream acceptance tool, behind a **closed, compile-time**
/// registry ([`adapters`]). This is the pluggable seam
/// (`DOWNSTREAM-ADAPTER-EXPANSION`, decision `0020`) that generalizes the fixed
/// Verilator/Yosys/Icarus surface so a new tool is one self-contained descriptor
/// — *not* a runtime plugin and *not* an agent-supplied command, so the
/// decision-`0004` fixed-allow-list still holds (the binary is fixed per
/// adapter; the version axis's caller-supplied binary stays library-only,
/// decision `0019.2f`).
///
/// An adapter owns only what genuinely differs per tool: the argv (via its
/// [`run`](Adapter::run)) and — implicitly — its warning predicate (keyed by the
/// emitted [`ToolInvocation::tool`] label in [`first_tool_warning`]). Every
/// adapter runs through the one [`run_tool`] runner and is classified by the one
/// [`tool_verdict`]; there is no second runner and no second classifier
/// (`feedback_full_factorization`). The optional richer fact-extraction hook
/// (e.g. a JSON-AST projection) lands with the first adapter that needs it
/// (`slang`, `DOWNSTREAM-ADAPTER-EXPANSION.2c`).
pub trait Adapter: Sync {
    /// The stable selector token + report-label root (e.g. `"verilator"`,
    /// `"yosys"`, `"iverilog"`). Distinct from the per-invocation
    /// [`ToolInvocation::tool`] labels a multi-invocation adapter emits (Yosys
    /// emits `yosys-without-abc` / `yosys-with-abc`).
    fn id(&self) -> &'static str;

    /// The fixed, vetted binary name. Not agent-overridable (decision `0004`).
    fn binary(&self) -> &'static str;

    /// Run this adapter's acceptance check, producing one or more
    /// [`ToolInvocation`]s (Yosys `Both` yields two). The built-ins delegate
    /// verbatim to the existing `run_*` primitives, so their reports stay
    /// byte-identical.
    fn run(&self, cx: &AdapterRunCx) -> Result<Vec<ToolInvocation>>;

    /// Whether this adapter exposes a richer structured-fact projection beyond
    /// the accept/warn/reject verdict (e.g. a JSON-AST). Reported by the adapter
    /// catalog (`DOWNSTREAM-ADAPTER-EXPANSION.2a.2`) so an agent can discover the
    /// capability over the API. The three built-ins report `false`; the first
    /// fact-bearing adapter (`slang`, `.2c`) overrides it when it lands the
    /// `extract_facts` hook.
    fn supports_facts(&self) -> bool {
        false
    }

    /// The optional richer fact-extraction hook
    /// (`DOWNSTREAM-ADAPTER-EXPANSION.2c.1`, decision `0020`): after
    /// [`run`](Self::run), project an [`AdapterFacts`] from a side artifact the
    /// tool produced (e.g. a `--ast-json` dump beside the source in
    /// `cx.out_dir`). `SCHEMA-DERIVED` — a pure projection of *the tool's* output,
    /// never an ANVIL behavioural oracle (decision `0004`). The default is `None`
    /// (the accept/warn/reject-only adapters: the three built-ins + `sv2v`); only
    /// adapters whose [`supports_facts`](Self::supports_facts) is `true` override
    /// it. A missing or unparseable side file yields `None` — the friendly
    /// absent-tool no-op, never a hard error.
    fn extract_facts(&self, _cx: &AdapterRunCx, _inv: &ToolInvocation) -> Option<AdapterFacts> {
        None
    }
}

/// The Verilator `--lint-only` acceptance adapter.
struct VerilatorAdapter;
/// The Yosys synthesis acceptance adapter (1–2 invocations per [`YosysMode`]).
struct YosysAdapter;
/// The Icarus Verilog `-g2012` compile/elaborate acceptance adapter.
struct IcarusAdapter;
/// The sv2v SystemVerilog→Verilog-2005 transpile accept/reject adapter
/// (`DOWNSTREAM-ADAPTER-EXPANSION.2b.1`) — the first adapter beyond the three
/// originals. A pure accept/reject column with no fact hook (`supports_facts`
/// stays `false`); the richer JSON-AST path lands with `slang` (`.2c`).
struct Sv2vAdapter;
/// The slang SystemVerilog elaboration adapter
/// (`DOWNSTREAM-ADAPTER-EXPANSION.2c.1`) — the second adapter beyond the three
/// originals and the **first fact-bearing one**: accept/reject **plus** a
/// SCHEMA-DERIVED `--ast-json` projection of top/ports/instances
/// (`supports_facts` ⇒ `true`, [`extract_facts`](Adapter::extract_facts)
/// implemented).
struct SlangAdapter;

impl Adapter for VerilatorAdapter {
    fn id(&self) -> &'static str {
        "verilator"
    }
    fn binary(&self) -> &'static str {
        "verilator"
    }
    fn run(&self, cx: &AdapterRunCx) -> Result<Vec<ToolInvocation>> {
        let inv = match cx.target {
            AdapterTarget::Module { sv_path, stem } => {
                run_verilator(cx.binary, cx.out_dir, sv_path, stem, cx.language)?
            }
            AdapterTarget::Design { sv_paths, top } => {
                run_verilator_design(cx.binary, cx.out_dir, sv_paths, top, cx.language)?
            }
        };
        Ok(vec![inv])
    }
}

impl Adapter for YosysAdapter {
    fn id(&self) -> &'static str {
        "yosys"
    }
    fn binary(&self) -> &'static str {
        "yosys"
    }
    fn run(&self, cx: &AdapterRunCx) -> Result<Vec<ToolInvocation>> {
        match cx.target {
            AdapterTarget::Module { sv_path, stem } => {
                run_yosys(cx.yosys_mode, cx.binary, cx.out_dir, sv_path, stem)
            }
            AdapterTarget::Design { sv_paths, top } => {
                run_yosys_design(cx.yosys_mode, cx.binary, cx.out_dir, sv_paths, top)
            }
        }
    }
}

impl Adapter for IcarusAdapter {
    fn id(&self) -> &'static str {
        "iverilog"
    }
    fn binary(&self) -> &'static str {
        "iverilog"
    }
    fn run(&self, cx: &AdapterRunCx) -> Result<Vec<ToolInvocation>> {
        let inv = match cx.target {
            AdapterTarget::Module { sv_path, stem } => {
                run_iverilog_compile(cx.binary, cx.out_dir, sv_path, stem)?
            }
            AdapterTarget::Design { sv_paths, top } => {
                run_iverilog_compile_design(cx.binary, cx.out_dir, sv_paths, top)?
            }
        };
        Ok(vec![inv])
    }
}

impl Adapter for Sv2vAdapter {
    fn id(&self) -> &'static str {
        "sv2v"
    }
    fn binary(&self) -> &'static str {
        "sv2v"
    }
    fn run(&self, cx: &AdapterRunCx) -> Result<Vec<ToolInvocation>> {
        let inv = match cx.target {
            AdapterTarget::Module { sv_path, stem } => {
                run_sv2v(cx.binary, cx.out_dir, sv_path, stem)?
            }
            AdapterTarget::Design { sv_paths, top } => {
                run_sv2v_design(cx.binary, cx.out_dir, sv_paths, top)?
            }
        };
        Ok(vec![inv])
    }
}

impl Adapter for SlangAdapter {
    fn id(&self) -> &'static str {
        "slang"
    }
    fn binary(&self) -> &'static str {
        "slang"
    }
    fn run(&self, cx: &AdapterRunCx) -> Result<Vec<ToolInvocation>> {
        let inv = match cx.target {
            AdapterTarget::Module { sv_path, stem } => {
                run_slang(cx.binary, cx.out_dir, sv_path, stem)?
            }
            AdapterTarget::Design { sv_paths, top } => {
                run_slang_design(cx.binary, cx.out_dir, sv_paths, top)?
            }
        };
        Ok(vec![inv])
    }
    fn supports_facts(&self) -> bool {
        true
    }
    /// Read the `<stem>.slang.json` AST side file [`run_slang`] wrote into
    /// `cx.out_dir` and project it through [`parse_slang_ast_facts`]. A missing or
    /// unparseable file (e.g. slang absent, or a hard reject that produced no AST)
    /// yields `None` — the friendly absent-tool no-op. The `top` the parser keys
    /// on is the artifact stem ([`AdapterTarget::stem`]).
    fn extract_facts(&self, cx: &AdapterRunCx, _inv: &ToolInvocation) -> Option<AdapterFacts> {
        let stem = cx.target.stem();
        let json_path = cx.out_dir.join(slang_ast_json_name(stem));
        let text = std::fs::read_to_string(&json_path).ok()?;
        let json: Value = serde_json::from_str(&text).ok()?;
        parse_slang_ast_facts(&json, stem)
    }
}

/// Pure projection of a `slang --ast-json` document into [`AdapterFacts`]
/// (`DOWNSTREAM-ADAPTER-EXPANSION.2c.1`, decision `0020`). Walks slang's verified
/// schema — `design.members` → the top `Instance` (preferring the one named
/// `want_top`, else the first instance) → its `body` (an `InstanceBody`) →
/// `members`, projecting each `Port` (`name`/`direction`/`type`) and each direct
/// child `Instance` (`name`, plus its definition name from the child
/// `InstanceBody.definition`, a `"<addr> <name>"` pair). `SCHEMA-DERIVED`: a pure
/// read of the tool's own AST, no behavioural oracle (decision `0004`). Returns
/// `None` only when the document has no recognizable top instance.
pub fn parse_slang_ast_facts(json: &Value, want_top: &str) -> Option<AdapterFacts> {
    let members = json.get("design")?.get("members")?.as_array()?;
    let is_instance = |m: &&Value| m.get("kind").and_then(Value::as_str) == Some("Instance");
    let top_inst = members
        .iter()
        .find(|m| is_instance(m) && m.get("name").and_then(Value::as_str) == Some(want_top))
        .or_else(|| members.iter().find(is_instance))?;

    let top = top_inst
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(want_top)
        .to_string();

    let mut ports = Vec::new();
    let mut instances = Vec::new();
    let body_members = top_inst
        .get("body")
        .and_then(|b| b.get("members"))
        .and_then(Value::as_array);
    for member in body_members.into_iter().flatten() {
        match member.get("kind").and_then(Value::as_str) {
            Some("Port") => ports.push(AdapterPortFact {
                name: slang_str(member, "name"),
                direction: slang_str(member, "direction"),
                ty: slang_str(member, "type"),
            }),
            Some("Instance") => instances.push(AdapterInstanceFact {
                name: slang_str(member, "name"),
                definition: slang_child_definition(member),
            }),
            _ => {}
        }
    }

    Some(AdapterFacts {
        adapter: "slang".to_string(),
        top,
        ports,
        instances,
    })
}

/// A string field of a slang AST node, or `""` when absent (a SCHEMA-DERIVED
/// projection should degrade to empty, never panic).
fn slang_str(node: &Value, key: &str) -> String {
    node.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// The instantiated definition name of a child `Instance` node: the name token of
/// its `body.definition` (`"<addr> <name>"`), falling back to the `InstanceBody`
/// name, then the instance name. slang names the `InstanceBody` after its
/// definition, so both fallbacks recover the module name.
fn slang_child_definition(instance: &Value) -> String {
    let body = instance.get("body");
    body.and_then(|b| b.get("definition"))
        .and_then(Value::as_str)
        .and_then(|d| d.split_whitespace().next_back())
        .map(str::to_string)
        .or_else(|| {
            body.and_then(|b| b.get("name"))
                .and_then(Value::as_str)
                .map(str::to_string)
        })
        .unwrap_or_else(|| slang_str(instance, "name"))
}

static VERILATOR_ADAPTER: VerilatorAdapter = VerilatorAdapter;
static YOSYS_ADAPTER: YosysAdapter = YosysAdapter;
static ICARUS_ADAPTER: IcarusAdapter = IcarusAdapter;
static SV2V_ADAPTER: Sv2vAdapter = Sv2vAdapter;
static SLANG_ADAPTER: SlangAdapter = SlangAdapter;

/// The closed registry table. Adding a tool means adding one entry here. The
/// `Adapter: Sync` supertrait makes `&dyn Adapter` `Sync`, so this array is a
/// valid `static`. The order is the canonical adapter-catalog display order:
/// the three originals (`verilator`/`yosys`/`iverilog`) then the new adapters in
/// landing order (`sv2v`, `DOWNSTREAM-ADAPTER-EXPANSION.2b.1`; `slang`,
/// `DOWNSTREAM-ADAPTER-EXPANSION.2c.1`).
static ADAPTER_REGISTRY: [&dyn Adapter; 5] = [
    &VERILATOR_ADAPTER,
    &YOSYS_ADAPTER,
    &ICARUS_ADAPTER,
    &SV2V_ADAPTER,
    &SLANG_ADAPTER,
];

/// The **closed, compile-time** registry of vetted downstream adapters
/// (`DOWNSTREAM-ADAPTER-EXPANSION`, decision `0020`). Adding a tool means adding
/// one entry to [`ADAPTER_REGISTRY`] — never a runtime plugin or an
/// agent-supplied command, so the decision-`0004` fixed-allow-list holds. Today
/// it holds the three originals (`verilator`, `yosys`, `iverilog`) plus the new
/// adapters `sv2v` (`DOWNSTREAM-ADAPTER-EXPANSION.2b.1`, accept/reject) and
/// `slang` (`DOWNSTREAM-ADAPTER-EXPANSION.2c.1`, accept/reject + the first
/// `extract_facts` JSON-AST hook), each delegating to its vetted `run_*` primitive
/// so the originals' reports stay byte-identical.
pub fn adapters() -> &'static [&'static dyn Adapter] {
    &ADAPTER_REGISTRY
}

/// One row of the adapter catalog (`DOWNSTREAM-ADAPTER-EXPANSION.2a.2`): a
/// `SCHEMA-DERIVED` projection of one registered [`Adapter`] plus its live
/// install state. Serialized into the `anvil://catalog/adapters` MCP resource so
/// an agent can discover which downstream tools exist and which are installed
/// over the API alone (decision `0017`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdapterInfo {
    /// The adapter's stable selector token / report-label root.
    pub id: String,
    /// The fixed, vetted binary name.
    pub binary: String,
    /// Whether the binary resolves and runs on this host right now (a
    /// best-effort `<binary> --version` PATH probe via [`tool_version`]). A
    /// missing tool is a friendly absent-tool no-op everywhere it is used, never
    /// a hard failure.
    pub present: bool,
    /// Whether the adapter exposes richer structured facts beyond
    /// accept/warn/reject (the [`Adapter::supports_facts`] capability).
    pub supports_facts: bool,
}

/// Project the closed [`adapters`] registry into the discoverable catalog
/// (`DOWNSTREAM-ADAPTER-EXPANSION.2a.2`, decision `0017`): one [`AdapterInfo`]
/// per registered adapter, in registry (display) order, each stamped with a live
/// install-state probe. A pure projection of the registry + the live
/// environment — no second source of truth, no behavioural oracle.
pub fn adapter_catalog() -> Vec<AdapterInfo> {
    adapters()
        .iter()
        .map(|adapter| AdapterInfo {
            id: adapter.id().to_string(),
            binary: adapter.binary().to_string(),
            present: tool_version(adapter.binary()).is_some(),
            supports_facts: adapter.supports_facts(),
        })
        .collect()
}

/// One caller-supplied tool spec for the tool-version-vs-version divergence axis
/// (`ACCEPTANCE-DIVERGENCE-HUNTING.2e`, [`validate_tool_specs`]). The **kind**
/// stays allow-listed ([`AcceptanceTool`] — it decides the vetted argv + the
/// warning-as-failure detection, so ANVIL still never runs an off-list tool), but
/// the **binary** is a caller-supplied path or PATH name, so two *versions* of one
/// tool kind can be run side by side and compared. ANVIL never manages installs:
/// the caller supplies the binaries and the distinguishing labels (e.g.
/// `verilator-5.046` vs `verilator-4.228`).
#[derive(Debug, Clone)]
pub struct ToolSpec {
    /// The allow-listed tool kind (decides the argv and warning detection).
    pub kind: AcceptanceTool,
    /// The caller-supplied binary path or PATH name for this version.
    pub binary: String,
    /// The label recorded as the [`ToolInvocation::tool`] of this version's run,
    /// so two versions appear as distinct, comparable report rows.
    pub label: String,
}

/// How `validate` should run. The agent controls *which vetted tools* run and
/// the Yosys mode; it controls neither the sandbox location (fixed to a tmp
/// scope by the caller) nor the tool binaries.
#[derive(Debug, Clone)]
pub struct ValidateOptions {
    /// The vetted tools to run, in order. Empty = generate + sandbox only
    /// (a no-tool smoke; useful on hosts without the tools installed).
    pub tools: Vec<AcceptanceTool>,
    /// Yosys synthesis mode when [`AcceptanceTool::Yosys`] is selected.
    pub yosys_mode: YosysMode,
    /// Abort ceilings checked *before each tool spawn* (decline-to-start-more).
    /// Default off (sentinel `0`), mirroring `mem_guard`. The host-%-used axis
    /// is the meaningful one here — it declines a new heavy tool when the host
    /// is already in the danger zone; a child tool's own RSS balloon is the job
    /// of the external `scripts/ram_guard.sh` wrapper.
    pub mem_limits: MemLimits,
    /// Sandbox root under which a fresh per-run subdirectory is created.
    /// Defaults to [`crate::paths::sandbox_root`] — the project's own volume,
    /// derived at runtime and overridable via `ANVIL_SANDBOX_ROOT`, never the
    /// OS temp dir (`VOLUME-DATA-LOCALITY.2`). Tests pass a controlled path.
    pub sandbox_root: PathBuf,
    /// Keep the sandbox directory after the run (default: remove it).
    pub keep_sandbox: bool,
}

impl Default for ValidateOptions {
    fn default() -> Self {
        Self {
            tools: vec![AcceptanceTool::Verilator, AcceptanceTool::Yosys],
            yosys_mode: YosysMode::WithoutAbc,
            mem_limits: MemLimits {
                max_rss_mb: 0,
                ram_abort_pct: 0,
            },
            // On the project's own volume, derived at runtime — never
            // the OS temp dir (`VOLUME-DATA-LOCALITY.2`).
            sandbox_root: crate::paths::sandbox_root(),
            keep_sandbox: false,
        }
    }
}

/// The structured result of a `validate` run: the deterministic `run_id`, the
/// artifact descriptor, every tool invocation (each carrying its exact
/// reproducible argv), the overall verdict, and any decline reason.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidateReport {
    pub run_id: String,
    pub lane: String,
    pub kind: String,
    pub top: String,
    /// The sandbox directory the artifact was written to (and tools ran in).
    pub sandbox: String,
    /// One entry per tool invocation (Yosys `both` yields two).
    pub tools: Vec<ToolInvocation>,
    /// `true` iff no tool was declined and every run tool succeeded.
    pub ok: bool,
    /// Set when the run stopped before completing all tools (e.g. the memory
    /// guard tripped before a spawn), or when no selected tool can read the
    /// artifact at all. `None` on a complete run.
    pub declined: Option<String>,
    /// Selected tools that were not run on this artifact, and why. `ok` covers
    /// only the tools in [`tools`](Self::tools). Off the wire when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools_not_run: Vec<ToolNotRun>,
}

/// Validate the DUT artifact for `(seed, cfg)` against the selected downstream
/// tools, sandboxed and (optionally) ram-guarded.
///
/// The artifact is generated deterministically into a fresh per-run
/// subdirectory of `opts.sandbox_root` — never an agent-supplied path — so
/// there is no arbitrary filesystem write; only the fixed `run_*` invocations
/// run, with fixed binary names (no arbitrary shell); and the memory guard can
/// decline-to-spawn before the host enters the danger zone. The returned
/// [`ValidateReport`] carries the reproducible `(run_id, argv)` for every call.
/// Generate the DUT artifact for `cfg` deterministically: a hierarchy range ⇒ a
/// `design` (all modules emitted into one SV string), else a leaf `module`.
/// Returns `(kind, top, sv)`.
///
/// This is the single home of the DUT design-vs-module dispatch — shared by
/// [`validate`] and the bug-hunt loop (`anvil::hunt`,
/// `BUG-HUNT-ORCHESTRATION.2b.2a`) so the branch is not copied a third time
/// (full-factorization). The generator seeds from `cfg.seed`; callers that
/// sweep seeds stamp `cfg.seed` accordingly (the `config_from_args` convention).
/// The generator produced an artifact that fails ANVIL's own IR validation.
///
/// `SIGNOFF-AUTOMATION-EXPANSION.4` — a TYPED marker rather than a message, so a
/// sweep can tell a **generator defect** (report it, keep going: the other seeds
/// still have something to say) from a genuine **I/O failure** (abort: the disk is
/// full and nothing further is trustworthy). Classifying on the error *text* would
/// couple the hunt loop to a sentence, which is the second-source-of-truth
/// `0033` removes everywhere else.
#[derive(Debug, thiserror::Error)]
#[error("generated {kind} failed IR validation: {detail}")]
pub struct InvalidGeneratedArtifact {
    pub kind: String,
    pub detail: String,
}

/// Validate the configuration, then generate and validate a DUT before emitting it.
pub fn generate_dut_artifact(cfg: &Config) -> Result<(String, String, String)> {
    crate::request_budget::check()?;
    cfg.validate()?;
    let mut generator = Generator::new(cfg.clone());
    if cfg.effective_hierarchy_depth_range().is_some() {
        let design = generator.generate_design();
        crate::request_budget::check()?;
        // `SIGNOFF-AUTOMATION-EXPANSION.4` — VALIDATE BEFORE EMITTING. The emitter
        // asserts this precondition in its own words (`src/emit/sv.rs`:
        // `.expect("child input is bound by validated design")`), and this function
        // did not establish it — so a generator defect reached the emitter and
        // PANICKED the process with exit 101 instead of being reported.
        //
        // Measured at `CAPABILITY-BREADTH-EXPANSION.5c` by an A/B on ONE seed: the
        // CLI exits 1 with the named `DesignValidateError` because `src/main.rs`
        // validates first, while `anvil hunt` on the SAME seed exits 101. Same
        // input, two behaviours, one of them a crash — on the path `anvil hunt`,
        // `tool_matrix --diff-sim` and the MCP `validate` tool all take, where it
        // read as a dead profile rather than as a finding.
        //
        // The error is returned rather than panicked so a sweep can carry it as
        // DATA: an invalid design is a finding about the generator, and a harness
        // that aborts on one cannot report the other 95 seeds.
        crate::ir::validate::validate_design(&design).map_err(|e| {
            anyhow::Error::new(InvalidGeneratedArtifact {
                kind: "design".to_string(),
                detail: e.to_string(),
            })
        })?;
        crate::request_budget::check()?;
        Ok((
            "design".to_string(),
            design.top.clone(),
            emit::to_sv_design_versioned(&design, cfg.sv_version),
        ))
    } else {
        let module = generator.generate_module();
        crate::request_budget::check()?;
        crate::ir::validate::validate(&module).map_err(|e| {
            anyhow::Error::new(InvalidGeneratedArtifact {
                kind: "module".to_string(),
                detail: e.to_string(),
            })
        })?;
        crate::request_budget::check()?;
        Ok((
            "module".to_string(),
            module.name.clone(),
            emit::to_sv_versioned(&module, cfg.sv_version),
        ))
    }
}

/// Build the introspection document for the DUT artifact for `(seed, cfg)`,
/// dispatching `module` vs `design` exactly like [`generate_dut_artifact`].
///
/// The **introspection analogue** of [`generate_dut_artifact`]: the single
/// shared home for "(seed, cfg) →
/// [`IntrospectionDocument`](crate::introspect::IntrospectionDocument)" with the
/// DUT design-vs-module dispatch, so the bug-hunt reproducer-bundle emitter
/// (`anvil::hunt`, `BUG-HUNT-ORCHESTRATION.2b.2b`) re-projects construction
/// truth without re-copying the branch a fourth time (`generate_dut_artifact`'s
/// full-factorization precedent). Pure: the document builders
/// ([`module_document`](crate::introspect::module_document) /
/// [`design_document`](crate::introspect::design_document)) only re-project an
/// already-generated `Module`/`Design` — they run no tool and emit no RTL.
pub fn introspect_dut_artifact(
    seed: u64,
    cfg: &Config,
) -> crate::introspect::IntrospectionDocument {
    let mut generator = Generator::new(cfg.clone());
    if cfg.effective_hierarchy_depth_range().is_some() {
        let design = generator.generate_design();
        crate::introspect::design_document(seed, cfg, &design)
    } else {
        let module = generator.generate_module();
        crate::introspect::module_document(seed, cfg, &module)
    }
}

/// A generated DUT artifact materialized in a fresh per-run sandbox directory,
/// ready for downstream-tool invocations. The single home of the
/// generate → mkdir → write-`<top>.sv` lifecycle, shared by [`validate`] and the
/// tool-version-vs-version axis [`validate_tool_specs`] so the sandbox plumbing is
/// never forked (full-factorization).
pub struct DutSandbox {
    /// Content-addressed `(seed, knobs)` id (the same one generate/introspect use).
    pub run_id: String,
    /// `"design"` (a hierarchy range) or `"module"` (a leaf).
    pub kind: String,
    /// The artifact's top name (the `.sv` stem).
    pub top: String,
    /// The fresh per-run sandbox directory.
    pub dir: PathBuf,
    /// The written `<top>.sv` inside [`dir`](Self::dir).
    pub sv_path: PathBuf,
    /// Whether the written text holds the `union soft` overlay.
    pub soft_union: bool,
    /// Verilator's `--language` for this config's target.
    pub verilator_language: Option<&'static str>,
}

impl DutSandbox {
    /// Whether this artifact is a multi-file design (vs a single leaf module).
    pub fn is_design(&self) -> bool {
        self.kind == "design"
    }
}

/// Keep caller-selected retention on both successful and early exits.
struct SandboxCleanup<'a>(Option<&'a Path>);

impl Drop for SandboxCleanup<'_> {
    fn drop(&mut self) {
        if let Some(dir) = self.0 {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

/// Generate the DUT for `(seed, cfg)` deterministically into a fresh
/// `<root>/<prefix>-<run_id>-p<pid>` directory and write `<top>.sv` into it. The
/// shared generate → sandbox lifecycle behind [`validate`] (`prefix =
/// "anvil-validate"`) and [`validate_tool_specs`] (`prefix =
/// "anvil-divergence"`). The caller fixes `root` — never the agent (decision
/// `0004`).
///
/// # Why the directory carries a PID and the `run_id` does not
///
/// `run_id` is the **content address** of `(lane, seed, knobs, version)`, so two
/// runs of the same inputs agree on it by design — and therefore agreed on the
/// whole directory, under a root two processes on one clone both resolve. The
/// lifecycle then removes that directory on the way out. `CI-GATE-HEALTH.12`
/// measured what follows: two concurrent `anvil hunt` sweeps at one seed, and
/// **one of them aborts** with an `ENOENT` on a log file, because the other
/// deleted the sandbox from under a tool that was still running. Four rounds,
/// four aborts. The whole sweep's work is lost, and the error names a path
/// rather than the cause.
///
/// [`crate::paths::process_scoped`] keeps the address and separates the
/// directory. The `run_id` a caller sees, resolves resources by, and reproduces
/// from is **unchanged**; only the ephemeral path it is staged in moves.
pub fn prepare_dut_sandbox(
    seed: u64,
    cfg: &Config,
    root: &Path,
    prefix: &str,
) -> Result<DutSandbox> {
    let run_id = content_run_id("dut", seed, cfg);
    // Generate deterministically. Mirrors the CLI / MCP single-artifact
    // dispatch: a hierarchy range ⇒ a design, else a leaf module.
    let (kind, top, sv) = generate_dut_artifact(cfg)?;
    crate::request_budget::check()?;
    let dir = root.join(crate::paths::process_scoped(&format!("{prefix}-{run_id}")));
    std::fs::create_dir_all(&dir).with_context(|| format!("create sandbox {}", dir.display()))?;
    if cfg.output_assignment_include && emit::references_output_assignment_header(&sv) {
        emit::write_output_assignment_header(&dir)?;
    }
    let sv_path = dir.join(format!("{top}.sv"));
    std::fs::write(&sv_path, &sv).with_context(|| format!("write {}", sv_path.display()))?;
    Ok(DutSandbox {
        run_id,
        kind,
        top,
        dir,
        sv_path,
        soft_union: holds_soft_union(&sv),
        verilator_language: verilator_language_for(cfg),
    })
}

pub fn validate(seed: u64, cfg: &Config, opts: &ValidateOptions) -> Result<ValidateReport> {
    validate_inner(seed, cfg, opts, false)
}

/// Include a bounded explanation in the returned report before temporary logs
/// are removed. MCP callers cannot read those logs after the request.
pub(crate) fn validate_for_mcp(
    seed: u64,
    cfg: &Config,
    opts: &ValidateOptions,
) -> Result<ValidateReport> {
    validate_inner(seed, cfg, opts, true)
}

fn validate_inner(
    seed: u64,
    cfg: &Config,
    opts: &ValidateOptions,
    include_failure_diagnostics: bool,
) -> Result<ValidateReport> {
    // Fresh per-run sandbox under the caller-fixed root (shared lifecycle).
    let sb = prepare_dut_sandbox(seed, cfg, &opts.sandbox_root, "anvil-validate")?;
    let _cleanup = SandboxCleanup((!opts.keep_sandbox).then_some(&sb.dir));
    crate::request_budget::progress("SystemVerilog is ready for validation.");

    let guard = MemGuard::from_limits(opts.mem_limits);
    let is_design = sb.is_design();
    let mut tools = Vec::new();
    let mut tools_not_run = Vec::new();
    let mut declined = None;

    // One module-vs-design target for every selected adapter (`Copy`, built once).
    let target = if is_design {
        AdapterTarget::Design {
            sv_paths: std::slice::from_ref(&sb.sv_path),
            top: &sb.top,
        }
    } else {
        AdapterTarget::Module {
            sv_path: &sb.sv_path,
            stem: &sb.top,
        }
    };

    // Dispatch each selected tool through the closed adapter registry
    // (`DOWNSTREAM-ADAPTER-EXPANSION.2a.1`, decision `0020`). Byte-identical to
    // the prior hard-coded match: each built-in adapter's `run` delegates
    // verbatim to the same `run_*` primitive (Yosys still yields 1–2 rows for
    // `Both`), `adapter.binary()` equals the prior `tool.binary()`, and the
    // memory guard is still checked exactly once before each selected tool.
    for tool in &opts.tools {
        crate::request_budget::check()?;
        if let Some(reason) = guard.check() {
            declined = Some(decline_message(&reason));
            break;
        }
        let adapter = tool.adapter();
        if sb.soft_union && !tool.reads_soft_union() {
            tools_not_run.push(ToolNotRun {
                tool: adapter.binary().to_string(),
                reason: SOFT_UNION_NOT_READ.to_string(),
            });
            continue;
        }
        let cx = AdapterRunCx {
            binary: adapter.binary(),
            out_dir: &sb.dir,
            target,
            yosys_mode: opts.yosys_mode,
            language: sb.verilator_language,
        };
        // A tool that never started has said nothing about this design, so it is a
        // recorded absence and not a rejection. `both` modes give one row, not two.
        let (absent, ran): (Vec<_>, Vec<_>) =
            adapter.run(&cx)?.into_iter().partition(never_started);
        if let Some(first) = absent.first() {
            let detail = first.error.as_deref().unwrap_or("no error recorded");
            tools_not_run.push(ToolNotRun {
                tool: adapter.binary().to_string(),
                reason: format!("{} could not start: {detail}", adapter.binary()),
            });
        }
        tools.extend(ran);
    }
    crate::request_budget::check()?;
    if include_failure_diagnostics {
        for invocation in tools
            .iter_mut()
            .filter(|tool| !tool.success && tool.error.is_none())
        {
            invocation.error = [&invocation.stderr_log, &invocation.stdout_log]
                .into_iter()
                .flatten()
                .find_map(|name| validation_diagnostic(&sb.dir.join(name)));
        }
    }

    // Nothing that was asked for could run, so this is neither clean nor a finding.
    if declined.is_none() && tools.is_empty() && !tools_not_run.is_empty() {
        let first = &tools_not_run[0];
        declined = Some(format!(
            "no selected tool could run: {}: {}",
            first.tool, first.reason
        ));
    }

    let ok = declined.is_none() && tools.iter().all(|t| t.success);
    let sandbox_str = sb.dir.display().to_string();

    Ok(ValidateReport {
        run_id: sb.run_id,
        lane: "dut".to_string(),
        kind: sb.kind,
        top: sb.top,
        sandbox: sandbox_str,
        tools,
        ok,
        declined,
        tools_not_run,
    })
}

fn validation_diagnostic(log_path: &Path) -> Option<String> {
    const LIMIT: usize = 4096;
    const TRUNCATED: &str = "\n[diagnostic truncated]";

    if !log_path.symlink_metadata().ok()?.is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    std::fs::File::open(log_path)
        .ok()?
        .take((LIMIT + 1) as u64)
        .read_to_end(&mut bytes)
        .ok()?;

    let decoded = String::from_utf8_lossy(&bytes);
    let text = decoded.trim();
    if text.is_empty() {
        return None;
    }
    if bytes.len() > LIMIT || text.len() > LIMIT {
        let end = text.floor_char_boundary(text.len().min(LIMIT - TRUNCATED.len()));
        return Some(format!("{}{TRUNCATED}", &text[..end]));
    }
    Some(text.to_owned())
}

/// Run a set of caller-supplied [`ToolSpec`]s over the DUT for `(seed, cfg)` in
/// one shared sandbox — the **tool-version-vs-version** orchestration
/// (`ACCEPTANCE-DIVERGENCE-HUNTING.2e`). The sibling of [`validate`]: it reuses
/// the *same* hardened [`prepare_dut_sandbox`] lifecycle, the *same* vetted
/// `run_*` invocation primitives, and the *same* [`MemGuard`] decline-to-spawn
/// discipline — only two things differ per spec, so there is no second invocation
/// set: each run is **relabeled** to its spec's [`ToolSpec::label`] (so two
/// versions of one kind are distinct, comparable rows) and **stamped** with its
/// observed [`tool_version`]. The allow-list still holds — [`ToolSpec::kind`] is
/// an [`AcceptanceTool`] — while [`ToolSpec::binary`] is the caller-supplied
/// version shim. Each spec contributes exactly one [`ToolInvocation`]
/// (`opts.tools` is unused here; Yosys uses a single mode — comparing the two
/// Yosys modes is the cross-tool axis, not the version axis — so `Both` collapses
/// to the `without-abc` baseline). Returns the same [`ValidateReport`] shape;
/// classification into a `version_mismatch` is the caller's
/// ([`crate::divergence`]'s) job.
pub fn validate_tool_specs(
    seed: u64,
    cfg: &Config,
    specs: &[ToolSpec],
    opts: &ValidateOptions,
) -> Result<ValidateReport> {
    let sb = prepare_dut_sandbox(seed, cfg, &opts.sandbox_root, "anvil-divergence")?;
    let _cleanup = SandboxCleanup((!opts.keep_sandbox).then_some(&sb.dir));
    crate::request_budget::progress("SystemVerilog is ready for validation.");

    let guard = MemGuard::from_limits(opts.mem_limits);
    let is_design = sb.is_design();
    let mut tools = Vec::new();
    let mut tools_not_run = Vec::new();
    let mut declined = None;

    for spec in specs {
        crate::request_budget::check()?;
        if let Some(reason) = guard.check() {
            declined = Some(decline_message(&reason));
            break;
        }
        if sb.soft_union && !spec.kind.reads_soft_union() {
            tools_not_run.push(ToolNotRun {
                tool: spec.label.clone(),
                reason: SOFT_UNION_NOT_READ.to_string(),
            });
            continue;
        }
        let mut inv = run_tool_spec(spec, opts.yosys_mode, &sb, is_design)?;
        // Relabel so two versions of one kind are distinct rows, and stamp the
        // observed version (best-effort; never a gate).
        inv.tool = spec.label.clone();
        inv.version = tool_version(&spec.binary);
        tools.push(inv);
    }
    crate::request_budget::check()?;

    let ok = declined.is_none() && tools.iter().all(|t| t.success);
    let sandbox_str = sb.dir.display().to_string();

    Ok(ValidateReport {
        run_id: sb.run_id,
        lane: "dut".to_string(),
        kind: sb.kind,
        top: sb.top,
        sandbox: sandbox_str,
        tools,
        ok,
        declined,
        tools_not_run,
    })
}

/// Run one [`ToolSpec`] (caller-supplied binary, allow-listed kind) over the
/// sandboxed DUT, producing exactly one [`ToolInvocation`] — dispatched through
/// the closed adapter registry (`DOWNSTREAM-ADAPTER-EXPANSION.2a.3`, decision
/// `0020`) via [`AcceptanceTool::adapter`] rather than a hard-coded `match
/// spec.kind`. Byte-identical to the prior per-kind match: each built-in
/// adapter's [`Adapter::run`] delegates verbatim to the same vetted `run_*`
/// primitive, and Yosys runs in a single mode for the version axis (`Both` →
/// `WithoutAbc`) — comparing the two Yosys modes is the cross-tool axis, not the
/// version axis — so it yields exactly one invocation and the defensive fallback
/// stays unreachable in practice. The caller-supplied binary stays library-only
/// (decision `0019.2f`); the allow-listed [`ToolSpec::kind`] still fixes the
/// vetted argv + warning detection.
fn run_tool_spec(
    spec: &ToolSpec,
    yosys_mode: YosysMode,
    sb: &DutSandbox,
    is_design: bool,
) -> Result<ToolInvocation> {
    let single_yosys_mode = match yosys_mode {
        YosysMode::WithAbc => YosysMode::WithAbc,
        YosysMode::WithoutAbc | YosysMode::Both => YosysMode::WithoutAbc,
    };
    let target = if is_design {
        AdapterTarget::Design {
            sv_paths: std::slice::from_ref(&sb.sv_path),
            top: &sb.top,
        }
    } else {
        AdapterTarget::Module {
            sv_path: &sb.sv_path,
            stem: &sb.top,
        }
    };
    let cx = AdapterRunCx {
        binary: &spec.binary,
        out_dir: &sb.dir,
        target,
        yosys_mode: single_yosys_mode,
        language: sb.verilator_language,
    };
    Ok(spec
        .kind
        .adapter()
        .run(&cx)?
        .into_iter()
        .next()
        .unwrap_or_else(|| ToolInvocation {
            signal: None,
            timed_out: false,
            internal_fault: false,
            tool: spec.kind.binary().to_string(),
            argv: vec![spec.binary.clone()],
            success: false,
            exit_code: None,
            stdout_log: None,
            stderr_log: None,
            error: Some(format!("{} produced no invocation", spec.kind.binary())),
            version: None,
        }))
}

fn decline_message(reason: &AbortReason) -> String {
    format!("memory guard declined to spawn the next tool: {reason}")
}

// ---------------------------------------------------------------------------
// AGENT-INTROSPECTION-MCP.5.3 — the controlled `minimize` delta-debugger.
//
// Given a `(seed, knobs)` whose DUT artifact a downstream tool *rejects*,
// search for a smaller, simpler `(seed, knobs)` that — with the same seed —
// still triggers a downstream-tool failure, so a bug filer ships the minimal
// reproducer instead of the original sprawling config. The seed is held fixed
// (it pins the artifact's identity); only the knobs are shrunk.
//
// Doctrine fit (decision `0004`): this is **not** generate-then-filter and it
// never mutates or repairs emitted RTL. It drives a deterministic experiment
// over the *input* `(seed, knobs)` space and re-runs the existing rules-first
// generator + the `.5.2` `validate` oracle on each candidate — exactly the
// "agent drives experiments, ANVIL stays the source of truth" split. Because
// ANVIL output is valid by construction, a real downstream failure is a
// generator bug; on clean output `minimize` honestly reports "did not
// reproduce" and shrinks nothing.
//
// The search is a deterministic coordinate-descent: each structural size bound
// is bisected toward its floor, and each optional-motif probability is tried at
// `0.0` ("feature off"), repeated to a fixpoint. Every candidate is re-checked
// with `Config::validate` before it can reach the generator, and the whole
// search is hard-bounded by a maximum oracle-call budget. No monotonicity is
// assumed, so the result is *a* smaller reproducer, not a proven global
// minimum — the standard delta-debugging trade-off (bounded, deterministic,
// good-enough) rather than an exhaustive search.
// ---------------------------------------------------------------------------

/// How [`minimize`] searches.
#[derive(Debug, Clone)]
pub struct MinimizeOptions {
    /// How the failure oracle ([`validate`]) runs each candidate `(seed,
    /// knobs)`. Reused verbatim from `.5.2`: the tool allow-list, Yosys mode,
    /// memory ceilings, and the fixed sandbox root all come from here, so
    /// `minimize` inherits the same guardrails as a single `validate` call.
    pub validate: ValidateOptions,
    /// Hard ceiling on oracle ([`validate`]) evaluations across the whole
    /// search (including the initial confirmation). The search stops and
    /// returns the best reproducer found so far once it is reached, so a
    /// pathological config can never spawn an unbounded number of tool runs.
    pub max_oracle_calls: u32,
}

impl Default for MinimizeOptions {
    fn default() -> Self {
        Self {
            validate: ValidateOptions::default(),
            max_oracle_calls: 200,
        }
    }
}

/// One knob the search reduced, recorded as `from -> to` (both as `f64` so a
/// single shape carries both integer size bounds and `[0,1]` probabilities).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnobReduction {
    pub knob: String,
    pub from: f64,
    pub to: f64,
}

/// The structured result of a [`minimize`] run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinimizeReport {
    /// The (unchanged) seed that pins the reproducer.
    pub seed: u64,
    /// Whether the *original* `(seed, knobs)` reproduced a downstream-tool
    /// failure at all. `false` ⇒ ANVIL's output was downstream-clean (the
    /// expected, by-construction case), nothing was shrunk, and
    /// `minimized_config` echoes the input.
    pub reproduced_initial: bool,
    /// The smallest reproducing config found (equals the input when
    /// `reproduced_initial` is `false` or no reduction held).
    pub minimized_config: Config,
    /// Each knob the search reduced, in deterministic registry order.
    pub reductions: Vec<KnobReduction>,
    /// How many oracle ([`validate`]) evaluations the search actually spent.
    pub oracle_calls: u32,
    /// `true` iff the search stopped because `max_oracle_calls` was reached
    /// (the reproducer is still valid, just possibly not fully reduced).
    pub budget_exhausted: bool,
    /// Set iff the memory guard declined an oracle run mid-search (only
    /// possible when `validate.mem_limits` is armed); the search stopped early.
    pub declined: Option<String>,
    /// A [`ValidateReport`] proving the *minimized* config still fails. `Some`
    /// only when `reproduced_initial`; it is the report of the final accepted
    /// candidate, so the agent sees exactly which tool still rejects it.
    pub final_validation: Option<ValidateReport>,
}

/// The oracle verdict for one candidate config.
enum Verdict {
    /// The downstream tools rejected it — the failure reproduces.
    Fails,
    /// The downstream tools accepted it (or no tool ran) — clean.
    Passes,
    /// The memory guard declined before a tool spawn; inconclusive, stop.
    Declined(String),
}

/// One reducible integer size bound: a getter, a setter, and a floor (which may
/// depend on a companion `min_*` knob so the range stays valid).
struct IntKnob {
    name: &'static str,
    get: fn(&Config) -> u64,
    set: fn(&mut Config, u64),
    floor: fn(&Config) -> u64,
}

/// One reducible probability knob whose `0.0` value means "this optional
/// structure is absent" (so driving it to `0.0` is an unambiguous
/// simplification). Sharing / reuse / library knobs are deliberately *not*
/// here: `0.0` there is not obviously simpler.
struct ProbKnob {
    name: &'static str,
    get: fn(&Config) -> f64,
    set: fn(&mut Config, f64),
}

/// The fixed, ordered registry of integer size bounds the search shrinks. Order
/// is part of the deterministic contract. Each floor keeps that knob's own
/// `Config::validate` constraint satisfied; cross-knob validity is re-checked
/// on every candidate regardless.
fn int_knobs() -> Vec<IntKnob> {
    vec![
        IntKnob {
            name: "max_depth",
            get: |c| c.max_depth as u64,
            set: |c, v| c.max_depth = v as u32,
            floor: |_| 1,
        },
        IntKnob {
            name: "max_width",
            get: |c| c.max_width as u64,
            set: |c, v| c.max_width = v as u32,
            floor: |c| c.min_width as u64,
        },
        IntKnob {
            name: "max_inputs",
            get: |c| c.max_inputs as u64,
            set: |c, v| c.max_inputs = v as u32,
            floor: |c| c.min_inputs as u64,
        },
        IntKnob {
            name: "max_outputs",
            get: |c| c.max_outputs as u64,
            set: |c, v| c.max_outputs = v as u32,
            floor: |c| c.min_outputs as u64,
        },
        IntKnob {
            name: "max_flops_per_module",
            get: |c| c.max_flops_per_module as u64,
            set: |c, v| c.max_flops_per_module = v as u32,
            floor: |_| 0,
        },
        IntKnob {
            name: "max_mux_arms",
            get: |c| c.max_mux_arms as u64,
            set: |c, v| c.max_mux_arms = v as u32,
            floor: |c| c.min_mux_arms as u64,
        },
        IntKnob {
            name: "max_gate_arity",
            get: |c| c.max_gate_arity as u64,
            set: |c, v| c.max_gate_arity = v as u32,
            floor: |c| c.min_gate_arity as u64,
        },
        IntKnob {
            name: "max_coefficient",
            get: |c| c.max_coefficient as u64,
            set: |c, v| c.max_coefficient = v as u32,
            floor: |c| c.min_coefficient as u64,
        },
        IntKnob {
            name: "max_shift_amount",
            get: |c| c.max_shift_amount as u64,
            set: |c, v| c.max_shift_amount = v as u32,
            floor: |_| 0,
        },
        IntKnob {
            name: "max_comparand",
            get: |c| c.max_comparand as u64,
            set: |c, v| c.max_comparand = v as u32,
            floor: |_| 0,
        },
    ]
}

/// The fixed, ordered registry of optional-motif probability knobs the search
/// drives toward `0.0`. Every entry's `0.0` means the corresponding optional
/// structure is simply not generated.
fn prob_knobs() -> Vec<ProbKnob> {
    vec![
        ProbKnob {
            name: "flop_prob",
            get: |c| c.flop_prob,
            set: |c, v| c.flop_prob = v,
        },
        ProbKnob {
            name: "coefficient_prob",
            get: |c| c.coefficient_prob,
            set: |c, v| c.coefficient_prob = v,
        },
        ProbKnob {
            name: "const_shift_amount_prob",
            get: |c| c.const_shift_amount_prob,
            set: |c, v| c.const_shift_amount_prob = v,
        },
        ProbKnob {
            name: "const_comparand_prob",
            get: |c| c.const_comparand_prob,
            set: |c, v| c.const_comparand_prob = v,
        },
        ProbKnob {
            name: "priority_encoder_prob",
            get: |c| c.priority_encoder_prob,
            set: |c, v| c.priority_encoder_prob = v,
        },
        ProbKnob {
            name: "case_mux_prob",
            get: |c| c.case_mux_prob,
            set: |c, v| c.case_mux_prob = v,
        },
        ProbKnob {
            name: "casez_mux_prob",
            get: |c| c.casez_mux_prob,
            set: |c, v| c.casez_mux_prob = v,
        },
        ProbKnob {
            name: "for_fold_prob",
            get: |c| c.for_fold_prob,
            set: |c, v| c.for_fold_prob = v,
        },
        ProbKnob {
            name: "comb_mux_prob",
            get: |c| c.comb_mux_prob,
            set: |c, v| c.comb_mux_prob = v,
        },
        ProbKnob {
            name: "comb_mux_encoding_prob",
            get: |c| c.comb_mux_encoding_prob,
            set: |c, v| c.comb_mux_encoding_prob = v,
        },
        ProbKnob {
            name: "flop_qfeedback_prob",
            get: |c| c.flop_qfeedback_prob,
            set: |c, v| c.flop_qfeedback_prob = v,
        },
        ProbKnob {
            name: "flop_mux_encoding_prob",
            get: |c| c.flop_mux_encoding_prob,
            set: |c, v| c.flop_mux_encoding_prob = v,
        },
        ProbKnob {
            name: "width_parameterization_prob",
            get: |c| c.width_parameterization_prob,
            set: |c, v| c.width_parameterization_prob = v,
        },
        ProbKnob {
            name: "aggregate_prob",
            get: |c| c.aggregate_prob,
            set: |c, v| c.aggregate_prob = v,
        },
        ProbKnob {
            name: "aggregate_array_prob",
            get: |c| c.aggregate_array_prob,
            set: |c, v| c.aggregate_array_prob = v,
        },
        ProbKnob {
            name: "memory_prob",
            get: |c| c.memory_prob,
            set: |c, v| c.memory_prob = v,
        },
        ProbKnob {
            name: "fsm_prob",
            get: |c| c.fsm_prob,
            set: |c, v| c.fsm_prob = v,
        },
        ProbKnob {
            name: "multi_clock_prob",
            get: |c| c.multi_clock_prob,
            set: |c, v| c.multi_clock_prob = v,
        },
        ProbKnob {
            name: "operand_duplication_rate",
            get: |c| c.operand_duplication_rate,
            set: |c, v| c.operand_duplication_rate = v,
        },
        ProbKnob {
            name: "mux_arm_duplication_rate",
            get: |c| c.mux_arm_duplication_rate,
            set: |c, v| c.mux_arm_duplication_rate = v,
        },
        ProbKnob {
            name: "hierarchy_sibling_route_prob",
            get: |c| c.hierarchy_sibling_route_prob,
            set: |c, v| c.hierarchy_sibling_route_prob = v,
        },
        ProbKnob {
            name: "hierarchy_registered_sibling_route_prob",
            get: |c| c.hierarchy_registered_sibling_route_prob,
            set: |c, v| c.hierarchy_registered_sibling_route_prob = v,
        },
        ProbKnob {
            name: "hierarchy_registered_sibling_mixed_support_prob",
            get: |c| c.hierarchy_registered_sibling_mixed_support_prob,
            set: |c, v| c.hierarchy_registered_sibling_mixed_support_prob = v,
        },
        ProbKnob {
            name: "hierarchy_registered_child_input_cone_prob",
            get: |c| c.hierarchy_registered_child_input_cone_prob,
            set: |c, v| c.hierarchy_registered_child_input_cone_prob = v,
        },
        ProbKnob {
            name: "hierarchy_child_input_cone_prob",
            get: |c| c.hierarchy_child_input_cone_prob,
            set: |c, v| c.hierarchy_child_input_cone_prob = v,
        },
        ProbKnob {
            name: "hierarchy_parent_cone_instance_prob",
            get: |c| c.hierarchy_parent_cone_instance_prob,
            set: |c, v| c.hierarchy_parent_cone_instance_prob = v,
        },
        ProbKnob {
            name: "hierarchy_parent_flop_prob",
            get: |c| c.hierarchy_parent_flop_prob,
            set: |c, v| c.hierarchy_parent_flop_prob = v,
        },
    ]
}

/// Safety bound on fixpoint passes over the knob registries. The search
/// converges in a handful of passes (every accepted move strictly shrinks a
/// well-founded measure), so this only ever caps a pathological non-convergence
/// alongside the real `max_oracle_calls` budget.
const MINIMIZE_MAX_PASSES: u32 = 64;

/// Mutable search state. The oracle is passed in by `&mut` at each call site so
/// it never aliases this state (keeps the borrow checker happy and the state
/// free of the closure's captures).
struct Searcher {
    /// The current smallest known-reproducing config.
    best: Config,
    /// Oracle calls spent so far.
    calls: u32,
    /// Hard ceiling on oracle calls.
    max_calls: u32,
    /// Set once the memory guard declines; the search then unwinds.
    declined: Option<String>,
}

impl Searcher {
    /// True once the search must stop spending oracle calls.
    fn stop(&self) -> bool {
        self.declined.is_some() || self.calls >= self.max_calls
    }

    /// Evaluate one *valid* candidate against the oracle, charging the budget.
    /// Returns `None` when the budget is already spent (caller stops);
    /// `Some(verdict)` otherwise. A `Declined` verdict latches `self.declined`.
    fn eval<O>(&mut self, cand: &Config, oracle: &mut O) -> Result<Option<Verdict>>
    where
        O: FnMut(&Config) -> Result<Verdict>,
    {
        if self.stop() {
            return Ok(None);
        }
        self.calls += 1;
        let verdict = oracle(cand)?;
        if let Verdict::Declined(ref msg) = verdict {
            self.declined = Some(msg.clone());
        }
        Ok(Some(verdict))
    }

    /// Bisect one integer knob toward its floor, keeping any smaller value that
    /// still reproduces. No monotonicity is assumed; this is a bounded
    /// heuristic that returns *a* smaller reproducing value, updating
    /// `self.best` in place. Returns whether it reduced the knob.
    fn shrink_int<O>(&mut self, knob: &IntKnob, oracle: &mut O) -> Result<bool>
    where
        O: FnMut(&Config) -> Result<Verdict>,
    {
        let floor = (knob.floor)(&self.best);
        // Invariant: `self.best` uses `hi` and reproduces.
        let mut hi = (knob.get)(&self.best);
        if hi <= floor {
            return Ok(false);
        }
        let mut lo = floor;
        let mut changed = false;
        while lo < hi {
            if self.stop() {
                break;
            }
            let mid = lo + (hi - lo) / 2; // in [lo, hi-1]
            let mut cand = self.best.clone();
            (knob.set)(&mut cand, mid);
            if cand.validate().is_err() {
                // `mid` violates some cross-knob constraint — never feed it to
                // the generator; raise the floor and keep searching.
                lo = mid + 1;
                continue;
            }
            match self.eval(&cand, oracle)? {
                Some(Verdict::Fails) => {
                    (knob.set)(&mut self.best, mid);
                    changed = true;
                    hi = mid;
                }
                Some(Verdict::Passes) => {
                    lo = mid + 1;
                }
                Some(Verdict::Declined(_)) | None => break,
            }
        }
        Ok(changed)
    }

    /// Try driving one probability knob to `0.0` (feature off). Accepts the
    /// reduction iff the candidate still reproduces. Returns whether it changed.
    fn try_prob_zero<O>(&mut self, knob: &ProbKnob, oracle: &mut O) -> Result<bool>
    where
        O: FnMut(&Config) -> Result<Verdict>,
    {
        if self.stop() || (knob.get)(&self.best) == 0.0 {
            return Ok(false);
        }
        let mut cand = self.best.clone();
        (knob.set)(&mut cand, 0.0);
        if cand.validate().is_err() {
            return Ok(false);
        }
        match self.eval(&cand, oracle)? {
            Some(Verdict::Fails) => {
                (knob.set)(&mut self.best, 0.0);
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}

/// The config-level outcome of the generic search (no `ValidateReport`, so the
/// search core is testable with a synthetic oracle).
struct SearchOutcome {
    reproduced_initial: bool,
    minimized: Config,
    oracle_calls: u32,
    budget_exhausted: bool,
    declined: Option<String>,
}

/// The deterministic delta-debug search, generic over the failure `oracle` so
/// the shrink logic is unit-testable without external tools. Confirms the
/// initial config reproduces, then runs coordinate-descent (int bisection +
/// prob-to-zero) to a fixpoint under the oracle-call budget. The seed is not a
/// parameter here: it is held fixed inside the caller's `oracle` closure.
fn search_minimal<O>(cfg: &Config, max_calls: u32, mut oracle: O) -> Result<SearchOutcome>
where
    O: FnMut(&Config) -> Result<Verdict>,
{
    let mut s = Searcher {
        best: cfg.clone(),
        calls: 0,
        max_calls,
        declined: None,
    };

    let reproduced_initial = match s.eval(cfg, &mut oracle)? {
        Some(Verdict::Fails) => true,
        Some(Verdict::Passes) | Some(Verdict::Declined(_)) | None => false,
    };

    if reproduced_initial {
        let int_knobs = int_knobs();
        let prob_knobs = prob_knobs();
        let mut pass = 0;
        while pass < MINIMIZE_MAX_PASSES && !s.stop() {
            let mut changed = false;
            for knob in &int_knobs {
                changed |= s.shrink_int(knob, &mut oracle)?;
                if s.stop() {
                    break;
                }
            }
            for knob in &prob_knobs {
                changed |= s.try_prob_zero(knob, &mut oracle)?;
                if s.stop() {
                    break;
                }
            }
            if !changed {
                break;
            }
            pass += 1;
        }
    }

    Ok(SearchOutcome {
        reproduced_initial,
        minimized: s.best,
        oracle_calls: s.calls,
        budget_exhausted: s.calls >= max_calls,
        declined: s.declined,
    })
}

/// Diff two configs across the knob registry, in deterministic order, emitting
/// one [`KnobReduction`] per changed knob.
fn knob_reductions(initial: &Config, minimized: &Config) -> Vec<KnobReduction> {
    let mut out = Vec::new();
    for k in int_knobs() {
        let (a, b) = ((k.get)(initial), (k.get)(minimized));
        if a != b {
            out.push(KnobReduction {
                knob: k.name.to_string(),
                from: a as f64,
                to: b as f64,
            });
        }
    }
    for k in prob_knobs() {
        let (a, b) = ((k.get)(initial), (k.get)(minimized));
        if a != b {
            out.push(KnobReduction {
                knob: k.name.to_string(),
                from: a,
                to: b,
            });
        }
    }
    out
}

/// Delta-debug `(seed, cfg)` to a smaller failing reproducer, using [`validate`]
/// as the failure oracle.
///
/// A candidate "reproduces" iff its `validate` run *completes* (the memory guard
/// did not decline) and its verdict is **not** `ok` — i.e. a downstream tool
/// rejected the regenerated artifact. The seed is held fixed; only knobs shrink.
/// Determinism: same `(seed, cfg, opts)` ⇒ same [`MinimizeReport`], because the
/// generator, the oracle, and the search order are all deterministic. The whole
/// search is bounded by `opts.max_oracle_calls`.
///
/// Returns `reproduced_initial = false` (and shrinks nothing) when the original
/// artifact is downstream-clean — the expected outcome for ANVIL's
/// valid-by-construction output, where a real failure would be a generator bug.
pub fn minimize(seed: u64, cfg: &Config, opts: &MinimizeOptions) -> Result<MinimizeReport> {
    cfg.validate()
        .map_err(|e| anyhow!("initial config is invalid: {e}"))?;

    // The oracle classifies a candidate and stashes the most recent *failing*
    // report. The last `Fails` always lands on the final accepted candidate
    // (later candidates can only `Pass`/`Decline`, which are rejected), so after
    // the search this holds the minimized config's surviving failure — no extra
    // tool run needed.
    let mut last_failing: Option<ValidateReport> = None;
    let outcome = search_minimal(cfg, opts.max_oracle_calls, |cand| {
        let report = validate(seed, cand, &opts.validate)?;
        if let Some(msg) = &report.declined {
            return Ok(Verdict::Declined(msg.clone()));
        }
        if report.ok {
            Ok(Verdict::Passes)
        } else {
            last_failing = Some(report);
            Ok(Verdict::Fails)
        }
    })?;

    let reductions = knob_reductions(cfg, &outcome.minimized);
    let final_validation = if outcome.reproduced_initial {
        last_failing
    } else {
        None
    };

    Ok(MinimizeReport {
        seed,
        reproduced_initial: outcome.reproduced_initial,
        minimized_config: outcome.minimized,
        reductions,
        oracle_calls: outcome.oracle_calls,
        budget_exhausted: outcome.budget_exhausted,
        declined: outcome.declined,
        final_validation,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn soft_union_config() -> Config {
        Config {
            seed: 1,
            sv_version: crate::config::SvVersion::Sv2023,
            soft_union_slice_prob: 1.0,
            ..Config::default()
        }
    }

    /// The shared path emits the version the config asks for. It used to ignore it,
    /// so every caller tested a down-gated file while the CLI wrote the real one.
    #[test]
    fn the_shared_path_emits_the_config_target() {
        let (_, _, sv) = generate_dut_artifact(&soft_union_config()).unwrap();
        assert!(
            holds_soft_union(&sv),
            "the 2023 overlay did not reach the text"
        );
        let below = Config {
            sv_version: crate::config::SvVersion::Sv2017,
            ..soft_union_config()
        };
        let (_, _, sv) = generate_dut_artifact(&below).unwrap();
        assert!(
            !holds_soft_union(&sv),
            "below 2023 the overlay must down-gate"
        );
    }

    /// A run that ended has an exit code or a signal, so only a failed spawn has neither.
    #[test]
    fn only_a_failed_spawn_reads_as_never_started() {
        let run = |exit_code, signal, timed_out, success| ToolInvocation {
            tool: "t".to_string(),
            argv: Vec::new(),
            success,
            exit_code,
            stdout_log: None,
            stderr_log: None,
            error: None,
            version: None,
            signal,
            timed_out,
            internal_fault: false,
        };
        assert!(never_started(&run(None, None, false, false)));
        assert!(
            !never_started(&run(Some(1), None, false, false)),
            "a rejection"
        );
        assert!(
            !never_started(&run(Some(0), None, false, true)),
            "an accept"
        );
        assert!(
            !never_started(&run(None, Some(11), false, false)),
            "a crash"
        );
        assert!(
            !never_started(&run(None, Some(9), true, false)),
            "a timeout"
        );
        assert!(
            !never_started(&run(None, None, true, false)),
            "killed at its deadline"
        );
    }

    /// A tool that cannot read the text is recorded and not run, whether or not it is
    /// installed, and with nothing left to run the seed is neither clean nor a finding.
    #[test]
    fn tools_that_cannot_read_the_overlay_are_recorded_and_not_run() {
        let root = crate::paths::sandbox_root().join(format!("soft-union-{}", std::process::id()));
        let opts = ValidateOptions {
            tools: vec![AcceptanceTool::Yosys, AcceptanceTool::Iverilog],
            sandbox_root: root.clone(),
            ..ValidateOptions::default()
        };
        let report = validate(1, &soft_union_config(), &opts).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert!(report.tools.is_empty(), "{:?}", report.tools);
        let names: Vec<_> = report
            .tools_not_run
            .iter()
            .map(|n| n.tool.as_str())
            .collect();
        assert_eq!(names, vec!["yosys", "iverilog"]);
        assert!(!report.ok, "nothing ran, so this is not clean");
        assert!(report.declined.unwrap().contains("union soft"));
    }

    /// The same tools run as usual on text without the overlay, and the default
    /// target adds no selector, so every banked argv stays as it was.
    #[test]
    fn the_default_target_changes_nothing() {
        assert_eq!(verilator_language_for(&Config::default()), None);
        assert_eq!(
            verilator_language_for(&soft_union_config()),
            Some("1800-2023")
        );
        let (_, _, sv) = generate_dut_artifact(&Config::default()).unwrap();
        assert!(!holds_soft_union(&sv));
        assert!(!AcceptanceTool::Yosys.reads_soft_union());
        assert!(!AcceptanceTool::Iverilog.reads_soft_union());
        assert!(AcceptanceTool::Verilator.reads_soft_union());
    }

    #[test]
    fn a_fault_signal_is_a_crash_and_not_a_reject() {
        for signal in [4, 6, 8, 11] {
            let crashed = ToolInvocation {
                signal: Some(signal),
                ..inv(false, None)
            };
            assert_eq!(
                tool_verdict(&crashed),
                ToolVerdict::Crash,
                "signal {signal}"
            );
        }
        // A wrapper script reports the same crash as 128 + signal.
        assert_eq!(tool_verdict(&inv(false, Some(139))), ToolVerdict::Crash);
        assert_eq!(tool_verdict(&inv(false, Some(134))), ToolVerdict::Crash);
        // An ordinary refusal stays a refusal, including one that exits high.
        assert_eq!(tool_verdict(&inv(false, Some(1))), ToolVerdict::Reject);
        assert_eq!(tool_verdict(&inv(false, Some(127))), ToolVerdict::Reject);
        assert_eq!(tool_verdict(&inv(false, Some(130))), ToolVerdict::Reject);
    }

    /// Being told to stop says nothing about the tool, so `ram_guard` killing a job must
    /// not be filed as a tool bug.
    #[test]
    fn a_stop_from_outside_is_interrupted() {
        for signal in [2, 9, 15] {
            let stopped = ToolInvocation {
                signal: Some(signal),
                ..inv(false, None)
            };
            assert_eq!(
                tool_verdict(&stopped),
                ToolVerdict::Interrupted,
                "signal {signal}"
            );
        }
    }

    /// The deadline kills with `SIGKILL`, and that must read as the timeout it is.
    #[test]
    fn a_passed_deadline_is_a_timeout_whatever_killed_it() {
        let timed_out = ToolInvocation {
            signal: Some(9),
            timed_out: true,
            ..inv(false, None)
        };
        assert_eq!(tool_verdict(&timed_out), ToolVerdict::Timeout);
    }

    /// Banked reports must not move for tools that exited normally.
    #[test]
    fn a_normal_exit_keeps_the_new_fields_off_the_wire() {
        let text = serde_json::to_string(&inv(true, Some(0))).unwrap();
        assert!(!text.contains("signal"), "{text}");
        assert!(!text.contains("timed_out"), "{text}");
        let old = r#"{"tool":"t","argv":[],"success":true,"exit_code":0,"stdout_log":null,"stderr_log":null,"error":null}"#;
        let read: ToolInvocation = serde_json::from_str(old).unwrap();
        assert_eq!(read.signal, None);
        assert!(!read.timed_out);
    }

    #[cfg(unix)]
    fn run_sh(dir: &Path, script: &str, deadline: Duration) -> ToolInvocation {
        run_tool_within(
            "stub",
            "sh",
            vec!["-c".to_string(), script.to_string()],
            dir,
            "m",
            deadline,
        )
        .unwrap()
    }

    /// The patterns come from real output, and a verdict on the input does not match them.
    #[test]
    fn an_internal_fault_is_told_from_a_verdict_on_the_input() {
        let verilator =
            "%Error: Internal Error: x.sv:3:51: ../V3Cfg.cpp:226: Non-convergent branch";
        assert!(tool_internal_fault("verilator", verilator, "").is_some());
        let icarus = "x.sv:3: internal error: NetProc::nex_input not implemented";
        assert!(tool_internal_fault("iverilog-compile", "", icarus).is_some());
        for clean in [
            "%Error: x.sv:3:1: syntax error, unexpected endmodule",
            "%Warning-WIDTH: x.sv:3:1: Operator ASSIGN expects 8 bits",
            "x.sv:3: syntax error",
            "a wire called internal_error_0 is not a report",
        ] {
            assert!(
                tool_internal_fault("verilator", clean, "").is_none(),
                "{clean}"
            );
            assert!(
                tool_internal_fault("iverilog-compile", clean, "").is_none(),
                "{clean}"
            );
        }
        assert!(tool_internal_fault("yosys-with-abc", verilator, icarus).is_none());
    }

    /// Icarus prints its fault and exits 0, which used to read as a clean accept.
    #[cfg(unix)]
    #[test]
    fn a_fault_printed_with_exit_zero_is_a_crash_and_not_an_accept() {
        let dir = crate::paths::process_scratch("anvil-run-tool-fault-test");
        std::fs::create_dir_all(&dir).unwrap();
        let run = run_tool_within(
            "iverilog-compile",
            "sh",
            vec![
                "-c".to_string(),
                "echo 'x.sv:3: internal error: NetProc::nex_input not implemented' >&2; exit 0"
                    .to_string(),
            ],
            &dir,
            "m",
            Duration::from_secs(60),
        )
        .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(run.exit_code, Some(0));
        assert!(!run.success);
        assert!(run.internal_fault);
        assert_eq!(tool_verdict(&run), ToolVerdict::Crash);
        assert!(run.error.unwrap().contains("internal error"));
    }

    /// The real reproducers, on the real tools. Run on demand:
    /// `cargo test --lib -- --ignored real_internal_faults`.
    #[cfg(unix)]
    #[test]
    #[ignore = "needs Verilator and Icarus"]
    fn real_internal_faults_read_as_crashes() {
        let dir = crate::paths::process_scratch("anvil-run-tool-real-fault-test");
        std::fs::create_dir_all(&dir).unwrap();
        let verilator = dir.join("do_while.sv");
        std::fs::write(
            &verilator,
            "module p(input logic [7:0] a, output logic [7:0] y);\n\
             always_comb begin\n y = a;\n do y = y + 8'd1; while (y < 8'd2);\nend\nendmodule\n",
        )
        .unwrap();
        let icarus = dir.join("break.sv");
        std::fs::write(
            &icarus,
            "module p(input logic [7:0] a, input logic [7:0] b, output logic [7:0] y);\n\
             always_comb begin y = a; for (int i = 0; i < 4; i++) begin if (i == 2) break; y = y + b; end end\nendmodule\n",
        )
        .unwrap();
        let v = run_tool_within(
            "verilator",
            "verilator",
            vec!["--lint-only".to_string(), verilator.display().to_string()],
            &dir,
            "v",
            Duration::from_secs(120),
        )
        .unwrap();
        let (argv, _) = iverilog_module_argv(&dir, &icarus, "i");
        let i = run_tool_within(
            "iverilog-compile",
            "iverilog",
            argv,
            &dir,
            "i",
            Duration::from_secs(120),
        )
        .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(tool_verdict(&v), ToolVerdict::Crash, "{v:?}");
        assert_eq!(tool_verdict(&i), ToolVerdict::Crash, "{i:?}");
        assert_eq!(
            i.exit_code,
            Some(0),
            "Icarus exits 0 on this, which is the point"
        );
    }

    /// A real segfault, end to end. This read `Reject` before, with no exit code.
    #[cfg(unix)]
    #[test]
    fn run_tool_reports_a_real_segfault_as_a_crash() {
        let dir = crate::paths::process_scratch("anvil-run-tool-crash-test");
        std::fs::create_dir_all(&dir).unwrap();
        let run = run_sh(&dir, "kill -SEGV $$", Duration::from_secs(60));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(run.signal, Some(11));
        assert_eq!(run.exit_code, None);
        assert!(!run.success);
        assert_eq!(tool_verdict(&run), ToolVerdict::Crash);
        assert!(run.error.unwrap().contains("signal 11"));
    }

    #[cfg(unix)]
    #[test]
    fn run_tool_reports_a_hang_as_a_timeout_and_keeps_its_log() {
        let dir = crate::paths::process_scratch("anvil-run-tool-timeout-test");
        std::fs::create_dir_all(&dir).unwrap();
        let run = run_sh(&dir, "echo partial; sleep 300", Duration::from_millis(300));
        let log = run
            .stdout_log
            .clone()
            .map(|name| std::fs::read_to_string(dir.join(name)));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(run.timed_out);
        assert!(!run.success);
        assert_eq!(tool_verdict(&run), ToolVerdict::Timeout);
        assert!(run.error.unwrap().contains("deadline"));
        assert_eq!(log.unwrap().unwrap(), "partial\n");
    }

    /// `TMPDIR` points inside the output directory, and what a tool leaves there goes
    /// when the run ends: on success, on failure and when it is killed.
    #[cfg(unix)]
    #[test]
    fn a_run_leaves_nothing_in_its_temporary_root() {
        let dir = crate::paths::process_scratch("anvil-run-tool-tmp-test");
        std::fs::create_dir_all(&dir).unwrap();
        let root = dir.canonicalize().unwrap();
        let cases = [
            ("exit 0", Duration::from_secs(60)),
            ("exit 1", Duration::from_secs(60)),
            ("sleep 300", Duration::from_millis(300)),
        ];
        for (ending, deadline) in cases {
            let script = format!(
                "echo \"$TMPDIR\" > where.txt; mkdir \"$TMPDIR/yosys-abc-x\"; \
                 touch \"$TMPDIR/yosys-abc-x/input.blif\"; pwd >> where.txt; {ending}"
            );
            let script = format!("cd {} && {script}", root.display());
            let _ = run_sh(&dir, &script, deadline);
            let recorded = std::fs::read_to_string(root.join("where.txt")).unwrap();
            let tmpdir = recorded.lines().next().unwrap();
            assert!(
                tmpdir.starts_with(root.to_str().unwrap()),
                "{tmpdir} is off the output dir"
            );
            let left: Vec<_> = std::fs::read_dir(&root)
                .unwrap()
                .flatten()
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .filter(|name| name.starts_with(".tmp-"))
                .collect();
            assert!(left.is_empty(), "`{ending}` left {left:?}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The case that opened this: Yosys waiting on an expensive `yosys-abc`. Needs a real
    /// Yosys and takes 5 s, so it runs on demand: `cargo test --lib -- --ignored
    /// a_real_yosys_stall`.
    #[cfg(unix)]
    #[test]
    #[ignore = "needs Yosys"]
    fn a_real_yosys_stall_is_killed_with_abc_and_leaves_nothing() {
        let dir = crate::paths::process_scratch("anvil-run-tool-real-yosys-test");
        std::fs::create_dir_all(&dir).unwrap();
        let sv = dir.join("stall.sv");
        std::fs::write(
            &sv,
            "module stall(input logic [21:0] i_1, output logic [80:0] y);\n\
             wire [87:0] c = {4{i_1}};\n wire [80:0] s = c[80:0];\n\
             assign y = s * 81'he851e6bd676eb97cb38;\nendmodule\n",
        )
        .unwrap();
        let script = format!("read_verilog -sv {}; synth -noabc; abc", sv.display());
        let run = run_tool_within(
            "yosys",
            "yosys",
            vec!["-p".to_string(), script],
            &dir,
            "stall",
            Duration::from_secs(5),
        )
        .unwrap();
        assert!(run.timed_out, "{run:?}");
        assert_eq!(tool_verdict(&run), ToolVerdict::Timeout);
        std::thread::sleep(Duration::from_millis(300));
        let left: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.starts_with(".tmp-"))
            .collect();
        let tmp = dir.canonicalize().unwrap();
        let abc = Command::new("pgrep")
            .args(["-f", &format!("yosys-abc.*{}", tmp.display())])
            .output()
            .unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(left.is_empty(), "left {left:?}");
        assert!(
            abc.stdout.is_empty(),
            "yosys-abc survived: {:?}",
            abc.stdout
        );
    }

    fn inv(success: bool, exit_code: Option<i32>) -> ToolInvocation {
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
            error: if success {
                None
            } else {
                Some("%Warning-WIDTH: ...".to_string())
            },
            version: None,
        }
    }

    /// The shared accept/warn/reject classifier (`ACCEPTANCE-DIVERGENCE-HUNTING.2a`)
    /// projects a `ToolInvocation` into the trinary: success ⇒ Accept, a clean exit
    /// that did not succeed ⇒ Warn, a non-zero/unknown exit ⇒ Reject. This is the
    /// one definition `hunt`'s detection and the divergence detector both derive
    /// from. The snake_case serde form is the stable wire shape.
    #[test]
    fn tool_verdict_classifies_accept_warn_reject() {
        assert_eq!(tool_verdict(&inv(true, Some(0))), ToolVerdict::Accept);
        assert_eq!(tool_verdict(&inv(false, Some(0))), ToolVerdict::Warn);
        assert_eq!(tool_verdict(&inv(false, Some(1))), ToolVerdict::Reject);
        assert_eq!(tool_verdict(&inv(false, None)), ToolVerdict::NotStarted);
        // A non-zero exit that somehow reports success is still treated as accept
        // (the verdict keys on `success`, which already folds warning-as-failure).
        assert_eq!(tool_verdict(&inv(true, Some(2))), ToolVerdict::Accept);
        assert_eq!(
            serde_json::to_string(&ToolVerdict::Warn).unwrap(),
            "\"warn\""
        );
    }

    #[test]
    fn yosys_mode_expands_to_expected_invocations() {
        let path = Path::new(".cache/anvil-sandbox/example.sv");

        let without = yosys_invocations(YosysMode::WithoutAbc, path);
        assert_eq!(without.len(), 1);
        assert_eq!(without[0].0, "yosys-without-abc");
        assert!(without[0].1.contains("synth -noabc; stat"));

        let with = yosys_invocations(YosysMode::WithAbc, path);
        assert_eq!(with.len(), 1);
        assert_eq!(with[0].0, "yosys-with-abc");
        assert!(with[0]
            .1
            .contains("synth -noabc; abc -script \"+strash;dretime;map\"; opt -fast; stat; check"));
        // Yosys removed `abc -fast`, and its default script stalled for over 300 s on a
        // 58-line module, so the plan names the fast script itself (`YOSYS-ABC-COMPAT.1`).
        assert!(!with[0].1.contains("abc -fast"));

        let both = yosys_invocations(YosysMode::Both, path);
        assert_eq!(both.len(), 2);
        assert_eq!(both[0].0, "yosys-without-abc");
        assert_eq!(both[1].0, "yosys-with-abc");
    }

    #[test]
    fn hierarchy_yosys_mode_expands_to_expected_invocations() {
        let paths = vec![
            PathBuf::from(".cache/anvil-sandbox/a.sv"),
            PathBuf::from(".cache/anvil-sandbox/b.sv"),
        ];

        let without = yosys_design_invocations(YosysMode::WithoutAbc, &paths, "top_mod");
        assert_eq!(without.len(), 1);
        assert!(without[0].1.contains("read_verilog -sv"));
        assert!(without[0]
            .1
            .contains("\".cache/anvil-sandbox/a.sv\" \".cache/anvil-sandbox/b.sv\""));
        assert!(without[0]
            .1
            .contains("synth -top top_mod -noabc; stat; check"));

        let with = yosys_design_invocations(YosysMode::WithAbc, &paths, "top_mod");
        assert_eq!(with.len(), 1);
        assert!(with[0]
            .1
            .contains("synth -top top_mod -noabc; abc -script \"+strash;dretime;map\"; opt -fast; stat; check"));
    }

    #[test]
    fn iverilog_compile_invocations_use_sv2012_and_design_top() {
        let out_dir = PathBuf::from("anvil-iverilog-argv");
        let sv_path = PathBuf::from("anvil-iverilog-argv/mod.sv");

        let (module_argv, module_output) = iverilog_module_argv(&out_dir, &sv_path, "mod");
        assert_eq!(
            module_argv,
            vec![
                "-g2012",
                "-o",
                "anvil-iverilog-argv/mod.iverilog.vvp",
                "anvil-iverilog-argv/mod.sv"
            ]
        );
        assert_eq!(
            module_output,
            PathBuf::from("anvil-iverilog-argv/mod.iverilog.vvp")
        );

        let paths = vec![
            PathBuf::from("anvil-iverilog-argv/leaf.sv"),
            PathBuf::from("anvil-iverilog-argv/top.sv"),
        ];
        let (design_argv, design_output) = iverilog_design_argv(&out_dir, &paths, "top_mod");
        assert_eq!(
            design_argv,
            vec![
                "-g2012",
                "-s",
                "top_mod",
                "-o",
                "anvil-iverilog-argv/top_mod.iverilog.vvp",
                "anvil-iverilog-argv/leaf.sv",
                "anvil-iverilog-argv/top.sv"
            ]
        );
        assert_eq!(
            design_output,
            PathBuf::from("anvil-iverilog-argv/top_mod.iverilog.vvp")
        );
    }

    #[cfg(unix)]
    #[test]
    fn assignment_include_search_follows_the_source_directory() {
        let root = crate::paths::process_scratch("anvil-assignment-include-search");
        let grouped = root.join(crate::manifest::GROUPED_DESIGN_DIR);
        std::fs::create_dir_all(&grouped).unwrap();
        std::fs::write(
            root.join(emit::OUTPUT_ASSIGNMENT_HEADER),
            "// stale header\n",
        )
        .unwrap();
        emit::write_output_assignment_header(&grouped).unwrap();

        for directory in [&root, &grouped] {
            let source = directory.join("dut.sv");
            let invocation = run_tool(
                "iverilog-compile",
                "true",
                vec![source.display().to_string()],
                &root,
                "dut",
            )
            .unwrap();
            assert!(invocation.success);
            assert_eq!(invocation.argv[1], "-I");
            assert_eq!(invocation.argv[2], directory.display().to_string());
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn iverilog_compile_warning_detection_is_case_insensitive() {
        assert_eq!(
            first_tool_warning(
                "iverilog-compile",
                "",
                ".cache/anvil-sandbox/m.sv:2: warning: example"
            )
            .as_deref(),
            Some(".cache/anvil-sandbox/m.sv:2: warning: example")
        );
        assert_eq!(
            first_tool_warning("iverilog-compile", "WARNING: noisy stdout", "").as_deref(),
            Some("WARNING: noisy stdout")
        );
        assert!(first_tool_warning("iverilog-compile", "clean", "clean").is_none());
    }

    #[test]
    fn yosys_mode_slug_round_trips_each_variant() {
        assert_eq!(yosys_mode_slug(YosysMode::WithoutAbc), "without-abc");
        assert_eq!(yosys_mode_slug(YosysMode::WithAbc), "with-abc");
        assert_eq!(yosys_mode_slug(YosysMode::Both), "both");
    }

    /// The hint's wording is Yosys 0.68's, read out of its binary. It is exempt on its own and
    /// must not hide a real warning beside it, and its sibling messages stay failures.
    #[test]
    fn yosys_ignored_optimization_hint_is_exempt_and_nothing_else_is() {
        const HINT: &str = "Warning: at x.sv:3.1-3.9: candiate for shiftadd optimization \
                            (shifting 'a' by 'b - 3' bits) was ignored to avoid high resource \
                            usage, see help peepopt";
        assert_eq!(first_tool_warning("yosys-with-abc", HINT, ""), None);
        assert_eq!(
            first_tool_warning(
                "yosys-without-abc",
                &HINT.replace("candiate", "candidate"),
                ""
            ),
            None,
            "a spelling fix in a later Yosys must not turn the hint into a failure"
        );

        let shift = "Warning: at x.sv:4.1-4.9: result of shift operation is always constant \
                     (shifting 'a' by 'b + 31' bits)";
        assert_eq!(
            first_tool_warning("yosys-with-abc", shift, "").as_deref(),
            Some(shift),
            "a true statement about generated logic stays a failure"
        );
        let both = format!("{HINT}\n{shift}");
        assert_eq!(
            first_tool_warning("yosys-with-abc", &both, "").as_deref(),
            Some(shift),
            "the exemption must not hide the real warning after it"
        );
        assert!(
            first_tool_warning(
                "yosys-with-abc",
                "Warning: candiate for shiftadd optimization failed",
                ""
            )
            .is_some(),
            "both phrases are required"
        );
        assert!(
            first_tool_warning("verilator", HINT, "").is_none(),
            "verilator keys on its own form, so this line is not a verilator warning either way"
        );
    }

    #[test]
    fn verilator_and_yosys_warnings_fail_the_clean_check() {
        // A `%Warning-` line is a Verilator failure even with exit 0.
        assert!(first_tool_warning("verilator", "%Warning-WIDTH: trunc", "").is_some());
        assert!(first_tool_warning("verilator", "all clean", "").is_none());
        // Yosys matches `Warning:` and `: Warning:`.
        assert!(first_tool_warning("yosys-without-abc", "Warning: foo", "").is_some());
        assert!(first_tool_warning("yosys-with-abc", "x.v:1: Warning: bar", "").is_some());
        assert!(first_tool_warning("yosys-without-abc", "Number of cells: 3", "").is_none());
        // `DOWNSTREAM-ADAPTER-EXPANSION.2b.1` — sv2v matches `warning:`
        // case-insensitively across stdout + stderr; clean transpile output (the
        // emitted Verilog on stdout) has none.
        assert!(first_tool_warning("sv2v", "", "sv2v: Warning: implicit wire `x'").is_some());
        assert!(first_tool_warning("sv2v", "WARNING: noisy", "").is_some());
        assert!(first_tool_warning("sv2v", "module m; endmodule", "").is_none());
        // `DOWNSTREAM-ADAPTER-EXPANSION.2c.1` — slang matches `warning:`
        // case-insensitively; its `0 warnings` build summary has no colon after
        // `warning`, so a clean run is not a false positive.
        assert!(first_tool_warning("slang", "", "t.sv:3:5: warning: unused [-Wunused]").is_some());
        assert!(first_tool_warning("slang", "WARNING: noisy", "").is_some());
        assert!(first_tool_warning("slang", "Build succeeded: 0 errors, 0 warnings", "").is_none());
    }

    #[test]
    fn escape_paths_quotes_and_joins() {
        let paths = vec![PathBuf::from("/a b/x.sv"), PathBuf::from("/c/y.sv")];
        assert_eq!(
            escape_paths_for_double_quotes(&paths),
            "\"/a b/x.sv\" \"/c/y.sv\""
        );
    }

    // ----- AGENT-INTROSPECTION-MCP.5.2: `validate` -----

    /// A sandbox root unique to this test **and to this process**, so
    /// neither the suite's own threads nor a second concurrent `cargo test`
    /// run collides on it (`CI-GATE-HEALTH.10`).
    fn test_root(tag: &str) -> PathBuf {
        crate::paths::process_scratch(&format!("anvil-validate-test-{tag}"))
    }

    fn no_tools(tag: &str) -> ValidateOptions {
        ValidateOptions {
            tools: vec![],
            sandbox_root: test_root(tag),
            ..Default::default()
        }
    }

    #[test]
    fn acceptance_tool_allow_list_rejects_unknown_names() {
        assert_eq!(
            AcceptanceTool::from_name("verilator"),
            Some(AcceptanceTool::Verilator)
        );
        assert_eq!(
            AcceptanceTool::from_name("yosys"),
            Some(AcceptanceTool::Yosys)
        );
        assert_eq!(
            AcceptanceTool::from_name("iverilog"),
            Some(AcceptanceTool::Iverilog)
        );
        // `DOWNSTREAM-ADAPTER-EXPANSION.2b.1` / `.2c.1` — the new adapters are on
        // the same fixed allow-list (vetted, fixed binary names; not agent-supplied).
        assert_eq!(
            AcceptanceTool::from_name("sv2v"),
            Some(AcceptanceTool::Sv2v)
        );
        assert_eq!(
            AcceptanceTool::from_name("slang"),
            Some(AcceptanceTool::Slang)
        );
        // Anything off the allow-list is rejected — never a spawn.
        assert_eq!(AcceptanceTool::from_name("rm -rf /"), None);
        assert_eq!(AcceptanceTool::from_name("bash"), None);
        assert_eq!(AcceptanceTool::from_name(""), None);
        // Binary names are the fixed standard ones.
        assert_eq!(AcceptanceTool::Verilator.binary(), "verilator");
        assert_eq!(AcceptanceTool::Yosys.binary(), "yosys");
        assert_eq!(AcceptanceTool::Iverilog.binary(), "iverilog");
        assert_eq!(AcceptanceTool::Sv2v.binary(), "sv2v");
        assert_eq!(AcceptanceTool::Slang.binary(), "slang");
    }

    /// `DOWNSTREAM-ADAPTER-EXPANSION.2a.1` + `.2b.1` + `.2c.1` — the closed adapter
    /// registry holds the three originals then the new adapters in landing order
    /// (`sv2v`, then `slang`), in canonical display order, each with the `id`
    /// (selector token) and fixed `binary` matching the `AcceptanceTool`
    /// allow-list. The registry is the pluggable home; the enum stays the canonical
    /// built-in identity (not retired).
    #[test]
    fn adapter_registry_lists_the_originals_then_new_adapters() {
        let ids: Vec<&str> = adapters().iter().map(|a| a.id()).collect();
        assert_eq!(ids, vec!["verilator", "yosys", "iverilog", "sv2v", "slang"]);
        let bins: Vec<&str> = adapters().iter().map(|a| a.binary()).collect();
        assert_eq!(
            bins,
            vec!["verilator", "yosys", "iverilog", "sv2v", "slang"]
        );
        // Every registry `id` is a name `from_name` accepts (one allow-list).
        for id in ids {
            assert!(
                AcceptanceTool::from_name(id).is_some(),
                "registry id {id} must be an allow-listed tool name"
            );
        }
        // The originals + sv2v are pure accept/reject columns (no fact hook); slang
        // is the first fact-bearing adapter (`extract_facts` JSON-AST hook).
        for a in adapters() {
            let expected = a.id() == "slang";
            assert_eq!(
                a.supports_facts(),
                expected,
                "{} supports_facts mismatch",
                a.id()
            );
        }
    }

    /// `DOWNSTREAM-ADAPTER-EXPANSION.2a.2` + `.2b.1` + `.2c.1` — the adapter catalog
    /// projects every registered adapter (now five) in display order with its fixed
    /// binary and fact capability, so an agent discovers `sv2v` and the
    /// fact-bearing `slang` over the API. `present` is a live PATH probe
    /// (host-dependent), so it is not asserted here.
    #[test]
    fn adapter_catalog_projects_every_registered_adapter() {
        let catalog = adapter_catalog();
        let ids: Vec<&str> = catalog.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, vec!["verilator", "yosys", "iverilog", "sv2v", "slang"]);
        let sv2v = catalog.iter().find(|a| a.id == "sv2v").unwrap();
        assert_eq!(sv2v.binary, "sv2v");
        assert!(!sv2v.supports_facts);
        // slang is the first adapter that advertises richer facts.
        let slang = catalog.iter().find(|a| a.id == "slang").unwrap();
        assert_eq!(slang.binary, "slang");
        assert!(slang.supports_facts);
    }

    /// `DOWNSTREAM-ADAPTER-EXPANSION.2a.1` — `AcceptanceTool::adapter()` maps each
    /// built-in kind to the registered adapter whose `id`/`binary` agree with the
    /// enum, so `validate`'s registry dispatch is byte-identical to the prior
    /// hard-coded match (`adapter.binary() == tool.binary()`).
    #[test]
    fn acceptance_tool_maps_to_its_registered_adapter() {
        for tool in [
            AcceptanceTool::Verilator,
            AcceptanceTool::Yosys,
            AcceptanceTool::Iverilog,
            AcceptanceTool::Sv2v,
            AcceptanceTool::Slang,
        ] {
            let adapter = tool.adapter();
            assert_eq!(adapter.binary(), tool.binary());
            assert_eq!(adapter.id(), tool.binary()); // selector id == binary for the built-ins
                                                     // The mapped adapter is the same object the registry exposes.
            assert!(
                adapters().iter().any(|a| a.id() == adapter.id()),
                "{} adapter must be in the registry",
                adapter.id()
            );
        }
    }

    /// A faithful synthetic `slang --ast-json` document (the schema verified at
    /// `.2c.1`: `design.members` → an `Instance` → `body` (an `InstanceBody`) →
    /// `members` with `Port` / `Variable` / nested `Instance` nodes; a child's
    /// definition is the name token of its `InstanceBody.definition`,
    /// `"<addr> <name>"`).
    fn synthetic_slang_ast(top: &str) -> Value {
        serde_json::json!({
            "design": {
                "name": "$root",
                "kind": "Root",
                "addr": 1000,
                "members": [
                    {
                        "name": top,
                        "kind": "Instance",
                        "addr": 1001,
                        "body": {
                            "name": top,
                            "kind": "InstanceBody",
                            "addr": 1002,
                            "definition": format!("900 {top}"),
                            "members": [
                                { "name": "a", "kind": "Port", "addr": 1, "type": "logic[3:0]",
                                  "direction": "In", "internalSymbol": "2 a" },
                                { "name": "y", "kind": "Port", "addr": 3, "type": "logic",
                                  "direction": "Out", "internalSymbol": "4 y" },
                                // A non-port, non-instance sibling the projection skips.
                                { "name": "a", "kind": "Variable", "addr": 2, "type": "logic[3:0]",
                                  "lifetime": "Static" },
                                { "name": "u0", "kind": "Instance", "addr": 5,
                                  "body": { "name": "child", "kind": "InstanceBody", "addr": 6,
                                            "definition": "910 child", "members": [] } }
                            ]
                        }
                    }
                ]
            }
        })
    }

    /// `DOWNSTREAM-ADAPTER-EXPANSION.2c.1` — the pure `parse_slang_ast_facts`
    /// projects slang's `--ast-json` into `AdapterFacts`: the top name, its ports
    /// (name + verbatim direction + verbatim type, in AST order, non-port siblings
    /// skipped), and its direct child instances (name + definition resolved from
    /// the child `InstanceBody.definition`). The serde shape renames `ty` → `type`.
    #[test]
    fn slang_ast_json_parser_projects_top_ports_and_instances() {
        let facts = parse_slang_ast_facts(&synthetic_slang_ast("top_mod"), "top_mod").unwrap();
        assert_eq!(facts.adapter, "slang");
        assert_eq!(facts.top, "top_mod");
        assert_eq!(
            facts.ports,
            vec![
                AdapterPortFact {
                    name: "a".to_string(),
                    direction: "In".to_string(),
                    ty: "logic[3:0]".to_string(),
                },
                AdapterPortFact {
                    name: "y".to_string(),
                    direction: "Out".to_string(),
                    ty: "logic".to_string(),
                },
            ]
        );
        assert_eq!(
            facts.instances,
            vec![AdapterInstanceFact {
                name: "u0".to_string(),
                definition: "child".to_string(),
            }]
        );
        // The SCHEMA-DERIVED wire shape uses slang's own `type` key (serde rename).
        let json = serde_json::to_value(&facts).unwrap();
        assert_eq!(json["ports"][0]["type"], serde_json::json!("logic[3:0]"));
        assert!(json["ports"][0].get("ty").is_none());
    }

    /// `parse_slang_ast_facts` falls back to the first `Instance` when the
    /// requested top name is not present (so a module slang auto-tops still
    /// projects), and returns `None` only when there is no recognizable top.
    #[test]
    fn slang_ast_json_parser_falls_back_and_handles_malformed() {
        // Requested name absent ⇒ first instance is used.
        let facts = parse_slang_ast_facts(&synthetic_slang_ast("actual_top"), "expected").unwrap();
        assert_eq!(facts.top, "actual_top");
        // No design/members ⇒ None (clean, never a panic).
        assert!(parse_slang_ast_facts(&serde_json::json!({}), "x").is_none());
        assert!(
            parse_slang_ast_facts(&serde_json::json!({ "design": { "members": [] } }), "x")
                .is_none()
        );
    }

    /// `DOWNSTREAM-ADAPTER-EXPANSION.2c.1` — `SlangAdapter::extract_facts` reads the
    /// `<stem>.slang.json` side file `run_slang` would have written into
    /// `cx.out_dir` and returns the same projection; a missing/unparseable file is
    /// a clean `None` (the friendly absent-tool no-op — exactly the slang-absent
    /// case on this host). Portable: no real tool is required.
    #[test]
    fn slang_adapter_extract_facts_reads_the_ast_side_file() {
        let dir = test_root("slang-facts");
        std::fs::create_dir_all(&dir).unwrap();
        let stem = "top_mod";
        let sv_path = dir.join(format!("{stem}.sv"));
        let json_path = dir.join(slang_ast_json_name(stem));

        // Missing side file ⇒ clean None.
        let adapter = AcceptanceTool::Slang.adapter();
        let inv = ToolInvocation {
            signal: None,
            timed_out: false,
            internal_fault: false,
            tool: "slang".to_string(),
            argv: vec!["slang".to_string()],
            success: true,
            exit_code: Some(0),
            stdout_log: None,
            stderr_log: None,
            error: None,
            version: None,
        };
        let cx = AdapterRunCx {
            binary: "slang",
            out_dir: &dir,
            target: AdapterTarget::Module {
                sv_path: &sv_path,
                stem,
            },
            yosys_mode: YosysMode::WithoutAbc,
            language: None,
        };
        assert!(adapter.extract_facts(&cx, &inv).is_none());

        // Write the side file ⇒ the same facts the pure parser produces.
        std::fs::write(
            &json_path,
            serde_json::to_string(&synthetic_slang_ast(stem)).unwrap(),
        )
        .unwrap();
        let facts = adapter.extract_facts(&cx, &inv).unwrap();
        assert_eq!(facts.top, "top_mod");
        assert_eq!(facts.ports.len(), 2);
        assert_eq!(facts.instances.len(), 1);

        std::fs::remove_dir_all(&dir).ok();
    }

    /// The version axis (`ACCEPTANCE-DIVERGENCE-HUNTING.2e`) keeps the kind
    /// allow-listed while accepting a caller-supplied binary. `tool_version` of a
    /// binary that does not exist is a clean `None` (best-effort; never a panic),
    /// so a missing version never blocks a divergence run.
    #[test]
    fn tool_version_of_missing_binary_is_none() {
        assert_eq!(
            tool_version("definitely-not-a-real-tool-binary-anvil-2e"),
            None
        );
    }

    /// `validate_tool_specs` runs each caller-supplied `(kind, binary, label)`
    /// spec as exactly one relabeled invocation in a shared sandbox. With two
    /// nonexistent binaries for the same allow-listed kind, both invocations fail
    /// to spawn (so both are unsuccessful and carry no version), the run is not
    /// `ok`, and — crucially for the version axis — the report carries **two**
    /// distinctly-labelled rows. Portable: no real tool is required.
    #[test]
    fn validate_tool_specs_runs_relabeled_per_spec_in_one_sandbox() {
        let cfg = Config {
            seed: 9,
            ..Config::default()
        };
        let opts = ValidateOptions {
            tools: vec![], // ignored on this path — the specs drive the run
            sandbox_root: test_root("specs"),
            ..Default::default()
        };
        let specs = vec![
            ToolSpec {
                kind: AcceptanceTool::Verilator,
                binary: "anvil-missing-verilator-vA".to_string(),
                label: "verilator-vA".to_string(),
            },
            ToolSpec {
                kind: AcceptanceTool::Verilator,
                binary: "anvil-missing-verilator-vB".to_string(),
                label: "verilator-vB".to_string(),
            },
        ];
        let report = validate_tool_specs(9, &cfg, &specs, &opts).unwrap();
        assert_eq!(report.run_id, content_run_id("dut", 9, &cfg));
        assert_eq!(report.tools.len(), 2);
        assert_eq!(report.tools[0].tool, "verilator-vA");
        assert_eq!(report.tools[1].tool, "verilator-vB");
        // Missing binaries can't spawn ⇒ no success, no captured version.
        assert!(report.tools.iter().all(|t| !t.success));
        assert!(report.tools.iter().all(|t| t.version.is_none()));
        assert!(!report.ok);
        assert!(report.declined.is_none());
        // Default keep_sandbox = false ⇒ the shared sandbox is removed.
        assert!(!Path::new(&report.sandbox).exists());
    }

    #[cfg(unix)]
    #[test]
    fn request_deadline_stops_validation_and_releases_the_sandbox() {
        use std::os::unix::fs::PermissionsExt;
        use std::process::Stdio;
        use std::time::Duration;

        let root = test_root("request-deadline");
        std::fs::create_dir_all(&root).unwrap();
        let fixture = root.join("validator");
        std::fs::write(
            &fixture,
            "#!/bin/sh\nprintf '%s\\n' \"$$\" > \"$0.started\"\nexec sleep 5\n",
        )
        .unwrap();
        std::fs::set_permissions(&fixture, std::fs::Permissions::from_mode(0o700)).unwrap();
        let opts = ValidateOptions {
            tools: vec![],
            sandbox_root: root.clone(),
            ..Default::default()
        };
        let spec = ToolSpec {
            kind: AcceptanceTool::Verilator,
            binary: fixture.to_string_lossy().into_owned(),
            label: "deadline-check".to_string(),
        };
        let cfg = Config {
            seed: 42,
            ..Config::default()
        };
        let mut validation = None;
        let result = crate::request_budget::within(Duration::from_secs(2), || {
            validation = Some(validate_tool_specs(42, &cfg, &[spec], &opts));
        });
        assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::TimedOut);
        let error = validation.unwrap().unwrap_err();
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::TimedOut
        );
        let pid = std::fs::read_to_string(root.join("validator.started")).unwrap();
        let alive = Command::new("kill")
            .args(["-0", pid.trim()])
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert!(!alive.success());
        assert!(std::fs::read_dir(&root)
            .unwrap()
            .all(|entry| !entry.unwrap().path().is_dir()));
        assert!(validate(42, &cfg, &opts).unwrap().ok);
        std::fs::remove_dir_all(&root).unwrap();
    }

    /// `CI-GATE-HEALTH.12` — the sandbox directory is scoped to this process,
    /// while the `run_id` it is named after is not.
    ///
    /// The two halves are asserted together because separating them is the
    /// defect: `run_id` is a content address, so two concurrent runs of one
    /// `(seed, knobs)` MUST agree on it and MUST NOT agree on the directory the
    /// artifact is staged in — the lifecycle removes that directory on the way
    /// out, and the loser of the race hit an `ENOENT` mid-run. Asserting the
    /// PID against `std::process::id()` rather than against a recorded number,
    /// which could only ever describe an earlier run.
    #[test]
    fn the_sandbox_directory_is_process_scoped_while_the_run_id_is_not() {
        let cfg = Config {
            seed: 21,
            ..Config::default()
        };
        let root = test_root("process-scoped");
        let sb = prepare_dut_sandbox(21, &cfg, &root, "anvil-validate").unwrap();

        // The address is the content address, untouched by the scoping.
        assert_eq!(sb.run_id, content_run_id("dut", 21, &cfg));
        let leaf = sb.dir.file_name().unwrap().to_string_lossy().to_string();
        assert_eq!(
            leaf,
            format!("anvil-validate-{}-p{}", sb.run_id, std::process::id())
        );
        // The discriminating half: the run_id alone does not determine the
        // directory, which is the whole property.
        assert_ne!(leaf, format!("anvil-validate-{}", sb.run_id));
        assert!(sb.sv_path.starts_with(&sb.dir));
        std::fs::remove_dir_all(&root).ok();
    }

    /// `DOWNSTREAM-ADAPTER-EXPANSION.2a.3` + `.2b.1` — `validate_tool_specs`
    /// dispatches each caller-supplied spec through the closed adapter registry
    /// (`spec.kind.adapter().run(&cx)`), byte-identical to the prior hard-coded
    /// `match spec.kind`: every kind — Verilator, Yosys, Iverilog, **and** the new
    /// `sv2v` — contributes exactly one relabeled row, and the Yosys version axis
    /// collapses `Both` to a single `without-abc` invocation (not the two rows
    /// `YosysAdapter::run` would emit for `Both`), so the row count stays
    /// one-per-spec. This also proves the new `sv2v` kind is wired end-to-end
    /// (`from_name` → `adapter()` → `run_tool`). Portable: missing binaries can't
    /// spawn, so no real tool is required.
    #[test]
    fn validate_tool_specs_routes_each_kind_through_its_adapter_single_row() {
        let cfg = Config {
            seed: 13,
            ..Config::default()
        };
        let opts = ValidateOptions {
            tools: vec![], // ignored on this path — the specs drive the run
            // The version axis must still collapse `Both` to ONE Yosys row.
            yosys_mode: YosysMode::Both,
            sandbox_root: test_root("specs-per-kind"),
            ..Default::default()
        };
        let specs = vec![
            ToolSpec {
                kind: AcceptanceTool::Verilator,
                binary: "anvil-missing-verilator".to_string(),
                label: "verilator-v".to_string(),
            },
            ToolSpec {
                kind: AcceptanceTool::Yosys,
                binary: "anvil-missing-yosys".to_string(),
                label: "yosys-v".to_string(),
            },
            ToolSpec {
                kind: AcceptanceTool::Iverilog,
                binary: "anvil-missing-iverilog".to_string(),
                label: "iverilog-v".to_string(),
            },
            ToolSpec {
                kind: AcceptanceTool::Sv2v,
                binary: "anvil-missing-sv2v".to_string(),
                label: "sv2v-v".to_string(),
            },
            ToolSpec {
                kind: AcceptanceTool::Slang,
                binary: "anvil-missing-slang".to_string(),
                label: "slang-v".to_string(),
            },
        ];
        let report = validate_tool_specs(13, &cfg, &specs, &opts).unwrap();
        // Exactly one relabeled row per spec — including Yosys under `Both` and the
        // new sv2v / slang kinds.
        assert_eq!(report.tools.len(), 5);
        let labels: Vec<&str> = report.tools.iter().map(|t| t.tool.as_str()).collect();
        assert_eq!(
            labels,
            vec!["verilator-v", "yosys-v", "iverilog-v", "sv2v-v", "slang-v"]
        );
        // Missing binaries can't spawn ⇒ no success, no captured version.
        assert!(report.tools.iter().all(|t| !t.success));
        assert!(report.tools.iter().all(|t| t.version.is_none()));
        assert!(!report.ok);
        assert!(report.declined.is_none());
        assert!(!Path::new(&report.sandbox).exists());
    }

    #[test]
    fn validate_no_tools_generates_into_sandbox_and_cleans_up() {
        let cfg = Config {
            seed: 7,
            ..Config::default()
        };
        let report = validate(7, &cfg, &no_tools("notools")).unwrap();

        assert_eq!(report.lane, "dut");
        assert_eq!(report.kind, "module");
        assert!(report.tools.is_empty());
        assert!(report.declined.is_none());
        // No tool ran and none declined ⇒ the run is vacuously ok.
        assert!(report.ok);
        // The run carries the SAME content address generate/introspect use.
        assert_eq!(report.run_id, content_run_id("dut", 7, &cfg));
        // Default keep_sandbox = false ⇒ the sandbox is removed.
        assert!(!Path::new(&report.sandbox).exists());
    }

    #[test]
    fn validate_keeps_sandbox_and_writes_sv_when_requested() {
        let cfg = Config {
            seed: 11,
            ..Config::default()
        };
        let opts = ValidateOptions {
            keep_sandbox: true,
            ..no_tools("keep")
        };
        let report = validate(11, &cfg, &opts).unwrap();
        let dir = Path::new(&report.sandbox);
        assert!(dir.exists(), "kept sandbox must remain");
        let sv = dir.join(format!("{}.sv", report.top));
        assert!(sv.exists(), "the emitted .sv must be in the sandbox");
        let text = std::fs::read_to_string(&sv).unwrap();
        assert!(text.contains("module "));
        // Clean up the kept sandbox so the test leaves no residue.
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn validate_design_artifact_is_recognised() {
        let cfg = Config {
            seed: 3,
            hierarchy_depth: 1,
            num_leaf_modules: 2,
            num_child_instances: 2,
            ..Config::default()
        };
        let opts = ValidateOptions {
            keep_sandbox: true,
            ..no_tools("design")
        };
        let report = validate(3, &cfg, &opts).unwrap();
        assert_eq!(report.kind, "design");
        let dir = Path::new(&report.sandbox);
        assert!(dir.join(format!("{}.sv", report.top)).exists());
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn validate_memory_guard_declines_before_spawning_any_tool() {
        // A 1 MiB RSS ceiling trips immediately (this process is far larger),
        // so validate declines before spawning the first tool — proving the
        // decline-to-start-more guard runs *before* any spawn, with no tool
        // dependency. Best-effort: on a host where RSS is unreadable the guard
        // never trips (mem_guard's documented policy), so skip the assertion.
        if crate::mem_guard::read_process_rss_mb().is_none() {
            return;
        }
        let cfg = Config {
            seed: 5,
            ..Config::default()
        };
        let opts = ValidateOptions {
            tools: vec![AcceptanceTool::Verilator, AcceptanceTool::Yosys],
            mem_limits: MemLimits {
                max_rss_mb: 1,
                ram_abort_pct: 0,
            },
            sandbox_root: test_root("decline"),
            keep_sandbox: false,
            yosys_mode: YosysMode::WithoutAbc,
        };
        let report = validate(5, &cfg, &opts).unwrap();
        assert!(report.declined.is_some(), "guard must decline");
        assert!(report.tools.is_empty(), "no tool may spawn after a decline");
        assert!(!report.ok);
    }

    #[test]
    #[ignore = "requires verilator + yosys on PATH"]
    fn validate_dut_seed_is_downstream_clean_end_to_end() {
        let cfg = Config {
            seed: 42,
            ..Config::default()
        };
        let opts = ValidateOptions {
            tools: vec![AcceptanceTool::Verilator, AcceptanceTool::Yosys],
            sandbox_root: test_root("e2e"),
            ..Default::default()
        };
        let report = validate(42, &cfg, &opts).unwrap();
        assert!(report.declined.is_none());
        assert!(
            report.ok,
            "ANVIL DUT output must be downstream-clean by construction: {report:?}"
        );
        assert!(report.tools.iter().any(|t| t.tool == "verilator"));
        assert!(report.tools.iter().any(|t| t.tool.starts_with("yosys")));
    }

    // ----- AGENT-INTROSPECTION-MCP.5.3: `minimize` -----
    //
    // The shrink logic is exercised with a *synthetic* oracle so the tests are
    // portable (ANVIL output is downstream-clean by construction, so no real
    // tool can manufacture a failing case to delta-debug). The real-oracle path
    // is covered by the no-repro library test below and the tool-gated e2e.

    /// Run `search_minimal` with a pure predicate oracle (`Fails` iff `pred`).
    fn run_search(cfg: &Config, max_calls: u32, pred: fn(&Config) -> bool) -> SearchOutcome {
        search_minimal(cfg, max_calls, |c| {
            Ok(if pred(c) {
                Verdict::Fails
            } else {
                Verdict::Passes
            })
        })
        .unwrap()
    }

    #[test]
    fn search_bisects_int_bounds_and_zeroes_optional_probs() {
        // Predicate depends only on max_depth >= 3: every other size bound is
        // free to bisect to its floor and every optional prob to 0.0.
        let cfg = Config {
            max_depth: 25,
            max_width: 32,
            min_width: 1,
            fsm_prob: 0.5,
            flop_prob: 0.15,
            memory_prob: 0.0,
            ..Config::default()
        };
        let out = run_search(&cfg, 10_000, |c| c.max_depth >= 3);
        assert!(out.reproduced_initial);
        // Bisection finds the exact monotone boundary for the depended-on knob.
        assert_eq!(out.minimized.max_depth, 3);
        // Unconstrained size bounds collapse to their floors.
        assert_eq!(out.minimized.max_width, cfg.min_width);
        assert_eq!(out.minimized.max_inputs, cfg.min_inputs);
        assert_eq!(out.minimized.max_outputs, cfg.min_outputs);
        assert_eq!(out.minimized.max_flops_per_module, 0);
        // Optional-motif probabilities are driven off.
        assert_eq!(out.minimized.fsm_prob, 0.0);
        assert_eq!(out.minimized.flop_prob, 0.0);
        assert!(out.declined.is_none());
        // The minimized config is still a valid config.
        assert!(out.minimized.validate().is_ok());
    }

    #[test]
    fn search_keeps_a_knob_that_the_failure_depends_on() {
        // The failure needs flop_prob > 0, so the search must NOT zero it.
        let cfg = Config {
            max_depth: 8,
            flop_prob: 0.5,
            ..Config::default()
        };
        let out = run_search(&cfg, 10_000, |c| c.flop_prob > 0.0 && c.max_depth >= 2);
        assert!(out.reproduced_initial);
        assert!(
            out.minimized.flop_prob > 0.0,
            "a knob the failure depends on must be preserved"
        );
        assert_eq!(out.minimized.max_depth, 2);
    }

    #[test]
    fn search_reports_no_reproduction_for_a_clean_predicate() {
        let cfg = Config::default();
        let out = run_search(&cfg, 10_000, |_| false);
        assert!(!out.reproduced_initial);
        // Nothing was shrunk and only the one initial confirmation was spent.
        assert_eq!(out.oracle_calls, 1);
        let cfg_json = serde_json::to_value(&cfg).unwrap();
        let min_json = serde_json::to_value(&out.minimized).unwrap();
        assert_eq!(cfg_json, min_json);
    }

    #[test]
    fn search_is_bounded_by_the_oracle_call_budget() {
        let cfg = Config {
            max_depth: 1000,
            ..Config::default()
        };
        // A budget of exactly 1 is spent by the initial confirmation, leaving
        // nothing for the shrink phase.
        let out = run_search(&cfg, 1, |_| true);
        assert!(out.reproduced_initial);
        assert_eq!(out.oracle_calls, 1);
        assert!(out.budget_exhausted);
        assert_eq!(out.minimized.max_depth, 1000, "no budget left to shrink");
    }

    #[test]
    fn search_stops_when_the_guard_declines_mid_search() {
        let cfg = Config {
            max_depth: 16,
            ..Config::default()
        };
        // Reproduce on the initial config, then decline on the first candidate.
        let mut seen = 0u32;
        let out = search_minimal(&cfg, 10_000, |_| {
            seen += 1;
            Ok(if seen == 1 {
                Verdict::Fails
            } else {
                Verdict::Declined("synthetic decline".to_string())
            })
        })
        .unwrap();
        assert!(out.reproduced_initial);
        assert_eq!(out.declined.as_deref(), Some("synthetic decline"));
        // The declined candidate was never accepted.
        assert_eq!(out.minimized.max_depth, 16);
    }

    #[test]
    fn minimize_reports_no_reproduction_on_clean_output() {
        // No tools ⇒ validate is vacuously ok ⇒ nothing reproduces. Portable.
        let cfg = Config {
            seed: 42,
            max_depth: 6,
            ..Config::default()
        };
        let opts = MinimizeOptions {
            validate: no_tools("min-clean"),
            ..Default::default()
        };
        let report = minimize(42, &cfg, &opts).unwrap();
        assert!(!report.reproduced_initial);
        assert!(report.reductions.is_empty());
        assert_eq!(report.oracle_calls, 1);
        assert!(report.final_validation.is_none());
        assert!(report.declined.is_none());
        // The seed is preserved and the config is echoed unchanged.
        assert_eq!(report.seed, 42);
        assert_eq!(report.minimized_config.max_depth, 6);
    }

    #[test]
    fn minimize_is_deterministic() {
        let cfg = Config {
            seed: 7,
            ..Config::default()
        };
        let opts = MinimizeOptions {
            validate: no_tools("min-det"),
            ..Default::default()
        };
        let a = minimize(7, &cfg, &opts).unwrap();
        let b = minimize(7, &cfg, &opts).unwrap();
        assert_eq!(
            serde_json::to_value(&a).unwrap(),
            serde_json::to_value(&b).unwrap()
        );
    }

    #[test]
    fn minimize_rejects_an_invalid_initial_config() {
        let cfg = Config {
            min_width: 9,
            max_width: 1,
            ..Config::default()
        };
        let opts = MinimizeOptions::default();
        assert!(minimize(0, &cfg, &opts).is_err());
    }

    #[test]
    #[ignore = "requires verilator + yosys on PATH"]
    fn minimize_dut_seed_reports_no_reproduction_end_to_end() {
        // ANVIL DUT output is downstream-clean by construction, so a normal
        // seed has no failure to minimize: the honest end-to-end behaviour is
        // `reproduced_initial = false`, shrinking nothing, while still proving
        // the real-tool oracle wiring runs. (A real reproduction would require a
        // genuine generator bug — which would itself be the headline finding.)
        let cfg = Config {
            seed: 42,
            ..Config::default()
        };
        let opts = MinimizeOptions {
            validate: ValidateOptions {
                tools: vec![AcceptanceTool::Verilator, AcceptanceTool::Yosys],
                sandbox_root: test_root("min-e2e"),
                ..Default::default()
            },
            ..Default::default()
        };
        let report = minimize(42, &cfg, &opts).unwrap();
        assert!(
            !report.reproduced_initial,
            "valid-by-construction DUT output must not reproduce a tool failure: {report:?}"
        );
        assert!(report.reductions.is_empty());
        assert!(report.declined.is_none());
        // One oracle call: the initial confirmation against the real tools.
        assert_eq!(report.oracle_calls, 1);
    }
}
