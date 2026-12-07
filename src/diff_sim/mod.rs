//! DIFFERENTIAL-SIMULATION — iverilog↔verilator differential harness.
//!
//! Implements the design from `DEVELOPMENT_NOTES.md` "Single-design
//! differential harness design (2026-05-18, DIFFERENTIAL-SIMULATION.2a)"
//! and the `.2b.2` cycle-accurate-timing + clk/rst_n-inclusion fixes.
//! Per `.3a` (`DEVELOPMENT_NOTES.md` "Tool-matrix `--diff-sim` wiring +
//! representative-subset selector + coverage fact design"), the
//! helpers live here (library module) so `src/bin/tool_matrix.rs` can
//! `use anvil::diff_sim::{…}` — the full-factorization-doctrine choice
//! over duplicating them in the binary. `tests/diff_sim.rs` consumes
//! the same surface and owns the `#[ignore]`-gated focused tests.
//!
//! Every load-bearing decision named in `.2a` is observed here:
//!
//! - **Testbench from IR, not by re-parsing SV.** The harness asks
//!   the in-process `Module` for `inputs`/`outputs`/`clock`/`reset`;
//!   the generic SV testbench is emitted from that typed IR.
//! - **Reset + canonical post-reset sample point** neutralises
//!   `.1`'s pre-reset 4-state divergence. Combinational: hold +
//!   settle + sample (no clock). Sequential: assert each reset for four
//!   clock cycles, release it, then use a fixed warmup and per-cycle sampling.
//! - **Deterministic stimulus baked into the testbench from the
//!   seed.** No `$random` — iverilog and Verilator have different
//!   streams; identical baked vectors guarantee both sims see the
//!   same inputs.
//! - **Dual-simulator orchestration** via `iverilog -g2012 -o
//!   sim.vvp; vvp` and `verilator --binary -j 1 -sv --top-module tb`.
//!   Both display the identical fixed-width-hex trace format; the
//!   harness byte-compares.
//! - **Tool-gated `#[ignore]` test** keeps the portable `cargo test`
//!   green tool-less (Phase-1 doctrine, reaffirmed in
//!   `PHASE-7-ORACLE-MICRODESIGN`'s Decisions and applied throughout
//!   the parity gates). The `#[ignore]` gates live in
//!   `tests/diff_sim.rs`; this module is the library API surface.

use crate::config::IntegerOutputType;
use crate::downstream::{
    bounded_output, run_bounded, signal_of, tool_deadline, tool_internal_fault, tool_version,
    Bounded, ToolInvocation,
};
use crate::ir::{Module, Port};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

/// How many input vectors a check drives through each design.
///
/// Measured on 55 designs across every profile, of which 50 ran: 64 costs 7.1 % more
/// time than 8, since building dominates, and compares 8 times as much. It found no
/// mismatch that 8 missed on those designs. 512 costs 131.3 % more and found none either.
pub const DIFF_SIM_VECTORS: usize = 64;

/// A deterministic input-vector sequence baked into the testbench
/// from the seed. Per `.2a`'s design — never `$random`. The first
/// few vectors are canonical edge cases (all-zeros, all-ones,
/// walking-1); the remainder are seeded ChaCha8 pseudo-random.
pub fn baked_input_vectors(seed: u64, n_inputs: usize, n_vectors: usize) -> Vec<Vec<u128>> {
    let mut out: Vec<Vec<u128>> = Vec::with_capacity(n_vectors);
    // Nothing to drive, but flops still move on the clock, so each vector is one more cycle.
    // Returning none here left such a design with a testbench that printed nothing, and the
    // check reported that it did not run: 7 of 60 designs at `max_inputs: 1`.
    if n_inputs == 0 {
        return vec![Vec::new(); n_vectors];
    }
    out.push(vec![0u128; n_inputs]);
    out.push(vec![u128::MAX; n_inputs]);
    let mut walked = vec![0u128; n_inputs];
    walked[0] = 1;
    out.push(walked);
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    while out.len() < n_vectors {
        let v: Vec<u128> = (0..n_inputs).map(|_| rng.gen::<u128>()).collect();
        out.push(v);
    }
    out
}

/// Mask `v` to `width` bits.
pub fn mask_to_width(v: u128, width: u32) -> u128 {
    if width >= 128 {
        v
    } else {
        v & ((1u128 << width) - 1)
    }
}

/// Format `v` as a fixed-width SV hex literal (`<width>'h<nibbles>`).
pub fn fmt_sv_hex(v: u128, width: u32) -> String {
    let nibbles = width.div_ceil(4) as usize;
    format!(
        "{}'h{:0width$x}",
        width,
        mask_to_width(v, width),
        width = nibbles
    )
}

/// Format a stimulus value for a port, driving every bit of it.
///
/// A vector holds one `u128` per port, so a wider port needs more bits than it has. They
/// come from the value itself, which leaves the low 128 bits and every other port exactly
/// as they were, and both simulators read the same literal. The canonical vectors keep
/// their meaning: all-zeros and walking-1 stay 0 above, and all-ones stays all ones.
pub fn fmt_stimulus(v: u128, width: u32) -> String {
    if width <= 128 {
        return fmt_sv_hex(v, width);
    }
    let bits = width - 128;
    let nibbles = bits.div_ceil(4) as usize;
    let mut high: Vec<u8> = match v {
        0 | 1 => vec![0; nibbles],
        u128::MAX => vec![0xf; nibbles],
        _ => {
            let mut seed = [0u8; 32];
            seed[..16].copy_from_slice(&v.to_le_bytes());
            let mut rng = ChaCha8Rng::from_seed(seed);
            (0..nibbles).map(|_| rng.gen_range(0..16u8)).collect()
        }
    };
    // Only the low bits of the top nibble belong to the port.
    let top_bits = bits - (nibbles as u32 - 1) * 4;
    high[0] &= (1u8 << top_bits) - 1;
    let high: String = high
        .iter()
        .map(|nibble| char::from_digit(u32::from(*nibble), 16).unwrap())
        .collect();
    format!("{width}'h{high}{v:032x}")
}

/// Whether the IR module contains local flops, memories, or FSMs.
/// Modules can reserve clock and reset ports without containing state.
pub fn is_sequential(top: &Module) -> bool {
    top.has_local_flops() || top.has_local_memories() || top.has_local_fsms()
}

#[derive(Default)]
struct TestbenchControls<'a> {
    clocks: Vec<TestbenchClock<'a>>,
    resets: Vec<(&'a str, bool)>,
}

struct TestbenchClock<'a> {
    name: &'a str,
    falling: bool,
}

impl TestbenchClock<'_> {
    fn active_and_inactive_edges(&self) -> (&'static str, &'static str) {
        if self.falling {
            ("negedge", "posedge")
        } else {
            ("posedge", "negedge")
        }
    }
}

impl TestbenchControls<'_> {
    fn includes(&self, name: &str) -> bool {
        self.clocks.iter().any(|clock| clock.name == name)
            || self.resets.iter().any(|&(reset, _)| reset == name)
    }

    fn begin_clocked_stimulus(&self, out: &mut String) {
        for clock in &self.clocks {
            let name = clock.name;
            let inactive_level = u8::from(clock.falling);
            writeln!(out, "    initial {name} = 1'b{inactive_level};").unwrap();
            writeln!(out, "    always #5 {name} = ~{name};").unwrap();
        }
        out.push_str("    initial begin\n");
        self.assign_resets(out, true);
    }

    fn finish_warmup(&self, out: &mut String, clock: &TestbenchClock<'_>) {
        let name = clock.name;
        let (active, inactive) = clock.active_and_inactive_edges();
        for _ in 0..4 {
            writeln!(out, "        @({active} {name});").unwrap();
        }
        writeln!(out, "        @({inactive} {name});").unwrap();
        self.assign_resets(out, false);
        for _ in 0..2 {
            writeln!(out, "        @({active} {name});").unwrap();
        }
    }

    fn assign_resets(&self, out: &mut String, asserted: bool) {
        for &(name, active_high) in &self.resets {
            let level = u8::from(asserted == active_high);
            writeln!(out, "        {name} = 1'b{level};").unwrap();
        }
    }
}

/// Emit a generic SystemVerilog testbench for `top`. Returns the SV
/// text. The testbench is parameter-less and language-portable
/// between iverilog -g2012 and verilator --binary.
///
/// Uses the emitted input list and the module's declared clock and reset
/// roles and edges. Clock domains take their active edges together. The
/// bench drives vectors on an inactive edge and samples after state settles.
pub fn emit_testbench(top: &Module, vectors: &[Vec<u128>]) -> String {
    let testbench_inputs: Vec<_> = top.emitted_input_ports().collect();
    let mut controls = TestbenchControls::default();
    for port in &testbench_inputs {
        if top.is_declared_clock_port(port.id) {
            controls.clocks.push(TestbenchClock {
                name: &port.name,
                falling: top.clock_uses_falling_edge(port.id),
            });
        } else if top.declared_reset_ports().any(|reset| reset == port.id) {
            controls
                .resets
                .push((&port.name, top.reset_is_active_high(port.id)));
        }
    }
    let mut s = String::new();
    s.push_str("// DIFFERENTIAL-SIMULATION.2b — generic Verilator↔iverilog testbench\n");
    s.push_str("module tb;\n");

    // Declare reg/wire for every port the testbench connects.
    for p in &testbench_inputs {
        if p.width == 1 {
            s.push_str(&format!("    reg {};\n", p.name));
        } else {
            s.push_str(&format!("    reg [{}:0] {};\n", p.width - 1, p.name));
        }
    }
    for p in &top.outputs {
        if p.width == 1 {
            s.push_str(&format!("    wire {};\n", p.name));
        } else {
            s.push_str(&format!("    wire [{}:0] {};\n", p.width - 1, p.name));
        }
    }

    // Instantiate the DUT by named port map — matches the testbench's
    // filtered port set.
    s.push_str(&format!("    {} dut (\n", top.name));
    let all_ports: Vec<&Port> = testbench_inputs
        .iter()
        .copied()
        .chain(top.outputs.iter())
        .collect();
    for (i, p) in all_ports.iter().enumerate() {
        let comma = if i + 1 < all_ports.len() { "," } else { "" };
        s.push_str(&format!("        .{}({}){}\n", p.name, p.name, comma));
    }
    s.push_str("    );\n");

    // Data inputs are the non-clock/non-reset input ports.
    let data_inputs: Vec<&Port> = testbench_inputs
        .iter()
        .copied()
        .filter(|p| !controls.includes(&p.name))
        .collect();

    if let Some(clock) = controls.clocks.first() {
        let name = clock.name;
        let (active, inactive) = clock.active_and_inactive_edges();
        controls.begin_clocked_stimulus(&mut s);
        for p in &data_inputs {
            s.push_str(&format!(
                "        {} = {};\n",
                p.name,
                fmt_sv_hex(0, p.width)
            ));
        }
        controls.finish_warmup(&mut s, clock);
        // Drive on the inactive edge and sample on the next inactive edge,
        // after the active edge has updated state.
        for v in vectors {
            writeln!(s, "        @({inactive} {name});").unwrap();
            for (i, p) in data_inputs.iter().enumerate() {
                let val = v.get(i).copied().unwrap_or(0);
                s.push_str(&format!(
                    "        {} = {};\n",
                    p.name,
                    fmt_stimulus(val, p.width)
                ));
            }
            writeln!(s, "        @({active} {name});").unwrap();
            writeln!(s, "        @({inactive} {name});").unwrap();
            emit_display_outputs(&mut s, &top.outputs);
        }
        s.push_str("        $finish;\n");
        s.push_str("    end\n");
    } else {
        // Pure combinational: hold + settle + sample.
        s.push_str("    initial begin\n");
        for v in vectors {
            for (i, p) in data_inputs.iter().enumerate() {
                let val = v.get(i).copied().unwrap_or(0);
                s.push_str(&format!(
                    "        {} = {};\n",
                    p.name,
                    fmt_stimulus(val, p.width)
                ));
            }
            s.push_str("        #1;\n");
            emit_display_outputs(&mut s, &top.outputs);
        }
        s.push_str("        $finish;\n");
        s.push_str("    end\n");
    }

    s.push_str("endmodule\n");
    s
}

/// `$display` each output as `%h` joined by spaces (one per port
/// per sample). Stable across iverilog -g2012 and verilator
/// --binary; the harness's `normalize_trace` filters to the
/// hex-only lines.
fn emit_display_outputs(s: &mut String, outputs: &[Port]) {
    if outputs.is_empty() {
        // No outputs — emit a marker line so the trace still has
        // one line per sample. (`%d 0` is benign and stable.)
        s.push_str("        $display(\"NO_OUT\");\n");
        return;
    }
    let fmt = (0..outputs.len())
        .map(|_| "%h")
        .collect::<Vec<_>>()
        .join(" ");
    s.push_str(&format!("        $display(\"{}\",\n", fmt));
    for (i, p) in outputs.iter().enumerate() {
        let comma = if i + 1 < outputs.len() { "," } else { "" };
        s.push_str(&format!("            {}{}\n", p.name, comma));
    }
    s.push_str("        );\n");
}

/// Run iverilog: compile + run + capture stdout. Returns `None`
/// when either step fails (caller logs the diagnostic via
/// `eprintln!` already attached to stderr).
pub fn run_iverilog(dir: &Path) -> Option<String> {
    simulate_iverilog(dir).ok()
}

/// Run verilator --binary: build + run + capture stdout. Returns
/// `None` when either step fails (caller logs via `eprintln!`).
pub fn run_verilator(dir: &Path) -> Option<String> {
    simulate_verilator(dir).ok()
}

/// Why a simulator step did not give a trace. The two are different facts, and
/// reading them as one is how a simulator that crashed could look like one that
/// was never installed.
enum SimFailure {
    /// It could not be started at all, which says nothing about the design.
    NotRun(String),
    /// It started and failed on this design, which is a finding.
    Fault(Box<ToolInvocation>),
}

/// Run one simulator step under the tool deadline, and describe a failure with the
/// same [`ToolInvocation`] a tool run gets, so [`crate::downstream::tool_verdict`]
/// names it and there is no second classifier. `tool` picks the internal-fault
/// patterns, which come from real output only, and `binary` is what to ask for a
/// version, since a report on a known bug is only useful with that.
fn simulator_step(tool: &str, command: &mut Command, binary: &str) -> Result<String, SimFailure> {
    let program = command.get_program().to_string_lossy().into_owned();
    let argv: Vec<String> = std::iter::once(program.clone())
        .chain(command.get_args().map(|a| a.to_string_lossy().into_owned()))
        .collect();
    let deadline = tool_deadline();
    let Bounded { output, timed_out } = run_bounded(command, deadline)
        .map_err(|e| SimFailure::NotRun(format!("{program} could not start: {e}")))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let fault = tool_internal_fault(tool, &stdout, &stderr);
    if output.status.success() && !timed_out && fault.is_none() {
        return Ok(stdout);
    }
    let signal = signal_of(&output.status);
    let error = if let Some(fault) = &fault {
        Some(fault.clone())
    } else if timed_out {
        Some(format!(
            "{tool} passed its {} s deadline and was killed",
            deadline.as_secs()
        ))
    } else if let Some(signal) = signal {
        Some(format!("{tool} was ended by signal {signal}"))
    } else {
        stderr
            .lines()
            .chain(stdout.lines())
            .map(str::trim)
            .find(|line| !line.is_empty())
            .map(|line| line.chars().take(300).collect())
    };
    eprintln!("{tool} failed: stderr=\n{stderr}");
    Err(SimFailure::Fault(Box::new(ToolInvocation {
        tool: tool.to_string(),
        argv,
        success: false,
        exit_code: output.status.code(),
        stdout_log: None,
        stderr_log: None,
        error,
        version: tool_version(binary),
        signal,
        timed_out,
        internal_fault: fault.is_some(),
    })))
}

/// A copy of emitted RTL with memories and resetless registers started at zero, for Icarus.
///
/// **Two simulators cannot be compared from unknown state, and masking does not fix it.**
/// A memory has no reset, so its first reads are unknown in a 4-state simulator, and a
/// 2-state one reads a value. Where that reaches a condition the unknown does not stay
/// unknown: `case (x)` takes `default` and prints a defined value, while the other
/// simulator takes a real arm. Both are legal, and no masking can see it. Measured on
/// `all-live`: seed 10 printed no unknown digit at all and differed on 54 of 64 rows,
/// and with memories zeroed it agreed on 64 of 64. So both simulators start from the
/// same defined state: Verilator by `--x-initial 0`, and Icarus by this, in its own copy
/// of the text. A resetless flop feeding a procedural selector needs the same treatment.
pub fn zero_unreset_state(sv: &str) -> String {
    let mut out = String::with_capacity(sv.len());
    let mut lines = sv.lines();
    while let Some(line) = lines.next() {
        if is_clock_only_block(line) {
            // Resetless blocks start with plain or guarded flop updates.
            // A synchronous reset block starts with a separate `if (...) begin`.
            let updates = lines.clone().map_while(resetless_flop_update);
            for name in updates {
                writeln!(out, "    initial {name} = '0;").unwrap();
            }
        }
        out.push_str(line);
        out.push('\n');
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let Some((&"logic", rest)) = tokens.split_first() else {
            continue;
        };
        // An optional packed range comes first, and the name is what the emitter writes.
        let rest = match rest.first() {
            Some(range) if range.starts_with('[') => &rest[1..],
            _ => rest,
        };
        match rest {
            [name, dimension] if is_numbered(name, "mem_") => {
                let bounds = dimension
                    .strip_prefix('[')
                    .and_then(|d| d.strip_suffix("];"))
                    .and_then(|d| d.split_once(':'));
                if let Some((low, high)) = bounds {
                    out.push_str(&format!(
                        "    initial for (int i = {low}; i <= {high}; i++) {name}[i] = '0;\n"
                    ));
                }
            }
            [name] if is_numbered(name.trim_end_matches(';'), "memrd_") => {
                let name = name.trim_end_matches(';');
                out.push_str(&format!("    initial {name} = '0;\n"));
            }
            _ => {}
        }
    }
    out
}

fn resetless_flop_update(line: &str) -> Option<&str> {
    let (target, _) = line.trim().split_once(" <= ")?;
    let name = match target.strip_prefix("if (") {
        Some(guarded) => guarded.rsplit_once(") ")?.1,
        None => target,
    };
    is_numbered(name, "flop_").then_some(name)
}

fn is_clock_only_block(line: &str) -> bool {
    let Some(event) = line
        .trim()
        .strip_prefix("always_ff @(")
        .and_then(|event| event.strip_suffix(") begin"))
    else {
        return false;
    };
    let mut tokens = event.split_whitespace();
    matches!(tokens.next(), Some("posedge" | "negedge"))
        && tokens.next().is_some()
        && tokens.next().is_none()
}

/// Accepts the emitter's numeric suffix, such as `mem_12` for `mem_`.
fn is_numbered(name: &str, prefix: &str) -> bool {
    name.strip_prefix(prefix)
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Icarus reads its zero-started copy when one is written, and `dut.sv` otherwise, so
/// the plain helpers still work on a directory holding only the text under test.
fn simulate_iverilog(dir: &Path) -> Result<String, SimFailure> {
    let vvp_out = dir.join("sim.vvp");
    let zeroed = dir.join("dut_zeroed.sv");
    let dut = if zeroed.exists() {
        zeroed
    } else {
        dir.join("dut.sv")
    };
    let mut command = Command::new("iverilog");
    if dir.join(crate::emit::OUTPUT_ASSIGNMENT_HEADER).is_file() {
        command.arg("-I").arg(dir);
    }
    command
        .arg("-g2012")
        .arg("-o")
        .arg(&vvp_out)
        .arg(dut)
        .arg(dir.join("tb.sv"));
    simulator_step("iverilog-compile", &mut command, "iverilog")?;
    simulator_step("vvp", Command::new("vvp").arg(&vvp_out), "vvp")
}

fn simulate_verilator(dir: &Path) -> Result<String, SimFailure> {
    simulator_step(
        "verilator",
        Command::new("verilator")
            .args([
                "--binary",
                "-j",
                "1",
                "-sv",
                "--x-initial",
                "0",
                "--top-module",
                "tb",
                "--Mdir",
            ])
            .arg(dir.join("obj_dir"))
            .arg(dir.join("dut.sv"))
            .arg(dir.join("tb.sv"))
            .current_dir(dir),
        "verilator",
    )?;
    simulator_step(
        "verilator-model",
        &mut Command::new(dir.join("obj_dir").join("Vtb")),
        // The model that just failed is not asked its version: it would run again.
        "verilator",
    )
}

/// Is `c` a character `$display("%h", …)` can put in a sample value?
///
/// `SIGNOFF-AUTOMATION-EXPANSION.3` — hex digits **and the 4-state metavalues**.
/// A 4-state simulator prints `x` / `z` for undriven or unknown bits, and those
/// lines are trace samples exactly like `00` is.
fn is_sample_char(c: char) -> bool {
    c.is_ascii_hexdigit() || matches!(c, 'x' | 'X' | 'z' | 'Z')
}

/// Does this token carry a 4-state metavalue, i.e. is it unconstrained?
fn is_unknown_token(tok: &str) -> bool {
    tok.chars().any(|c| matches!(c, 'x' | 'X' | 'z' | 'Z'))
}

/// Normalize a trace to its sample lines (the `$display` output).
/// Both simulators may emit timing / version / config preamble
/// lines that aren't part of the trace.
///
/// **`SIGNOFF-AUTOMATION-EXPANSION.3` — 4-STATE LINES ARE KEPT, and dropping them
/// was a defect that manufactured findings.** This filter accepted only
/// all-hex-digit tokens, so a 4-state simulator's `xx` sample was **discarded**
/// while the 2-state simulator's `00` for the same sample was **kept** — and
/// [`run_agreement`] then compared the survivors **positionally**. Every sample
/// after the first `x` was therefore compared against the wrong one, producing
/// both a length difference and a content difference out of nothing. Any DUT that
/// reads uninitialized state — i.e. **every inferrable memory** — reported a false
/// `cross_sim_mismatch`. Measured at `CAPABILITY-BREADTH-EXPANSION.5a` on a 4×8 RAM:
/// iverilog `xx xx xx xx 01 01 05 05`, Verilator `00 00 00 00 01 01 05 05` — the two
/// simulators **agree on every written location** and differ only where the LRM
/// lets them.
pub fn normalize_trace(s: &str) -> Vec<String> {
    s.lines()
        .map(|l| l.trim())
        .filter(|l| {
            !l.is_empty()
                && l.split_whitespace()
                    .all(|tok| tok.chars().all(is_sample_char))
        })
        .map(|l| l.to_string())
        .collect()
}

/// The outcome of comparing two normalized traces: whether they agree, and how
/// many token comparisons were **masked** because one side was unconstrained.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TraceAgreement {
    pub agree: bool,
    pub masked_tokens: usize,
    pub compared_tokens: usize,
}

/// Compare two normalized traces **position-preserving**, treating a 4-state
/// metavalue on either side as unconstrained.
///
/// **Why x/z matches anything rather than counting as a mismatch.** `verilator
/// --binary` is 2-state: it *cannot represent* `x`, so comparing a raw value
/// against a 4-state simulator's `x` is not a semantic disagreement, it is a
/// modelling difference the LRM permits. Treating it as a mismatch would make
/// **every** inferrable-memory DUT a permanent finding, since reading before
/// writing is inherent to memory inference — which would delete the motif's whole
/// coverage rather than test it.
///
/// **The masking is REPORTED, not silent.** A run in which most tokens were masked
/// is weak evidence of agreement, and a caller cannot tell that from a bare
/// `success: true`. `TraceAgreement::masked_tokens` is what makes that visible —
/// the same choice `measure_km_evidence.py` makes when it "prints a 0 and tells
/// you the 0 is worthless".
///
/// A **length** difference is still a genuine disagreement: the emitted testbench
/// issues exactly `n_vectors` `$display` calls before `$finish` for both
/// simulators, and a run that did not complete cannot reach this comparison at all
/// (`run_iverilog` / `run_verilator` return `None` on a non-zero exit).
pub fn compare_traces(iv: &[String], vl: &[String]) -> TraceAgreement {
    if iv.len() != vl.len() {
        return TraceAgreement {
            agree: false,
            masked_tokens: 0,
            compared_tokens: 0,
        };
    }
    let (mut masked, mut compared, mut agree) = (0usize, 0usize, true);
    for (a, b) in iv.iter().zip(vl.iter()) {
        let (mut ta, mut tb) = (a.split_whitespace(), b.split_whitespace());
        loop {
            match (ta.next(), tb.next()) {
                (None, None) => break,
                (Some(x), Some(y)) => {
                    if is_unknown_token(x) || is_unknown_token(y) {
                        masked += 1;
                    } else {
                        compared += 1;
                        if x != y {
                            agree = false;
                        }
                    }
                }
                // Different token counts on one line: a real disagreement.
                (None, Some(_)) | (Some(_), None) => {
                    agree = false;
                    break;
                }
            }
        }
    }
    TraceAgreement {
        agree,
        masked_tokens: masked,
        compared_tokens: compared,
    }
}

/// Probe whether both iverilog and verilator are on `$PATH`. Used
/// by gated tests (`tests/diff_sim.rs`) and the upcoming
/// `tool_matrix --diff-sim` mode (`.3b.2`) to no-op gracefully when
/// either is absent.
pub fn tools_present() -> bool {
    let iv = bounded_output(Command::new("iverilog").arg("-V"))
        .map(|o| o.status.success())
        .unwrap_or(false);
    let vl = bounded_output(Command::new("verilator").arg("--version"))
        .map(|o| o.status.success())
        .unwrap_or(false);
    iv && vl
}

/// A single cross-simulator agreement outcome — the result of driving
/// one DUT through iverilog **and** verilator and byte-comparing the
/// normalized post-reset traces.
///
/// `BUG-HUNT-ORCHESTRATION.2a` lifted this struct + the run+compare
/// pipeline below out of `src/bin/tool_matrix.rs` (where it lived as
/// `DIFFERENTIAL-SIMULATION.3b.2`) into this library module, so the
/// turnkey bug-hunt loop (`BUG-HUNT-ORCHESTRATION`, decision `0018`)
/// and the acceptance-divergence lane can detect a cross-simulator
/// mismatch through the same hardened surface instead of duplicating
/// the harness. `tool_matrix`'s per-module `diff_sim` column is now a
/// thin wrapper over [`run_agreement`]; the serde shape is unchanged,
/// so `tool_matrix_report.json` stays byte-identical.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffSimReport {
    /// Was the diff-sim gate actually invoked for this module?
    /// `false` when simulators were absent (`tools_present()`
    /// returned false) — the caller still exits clean; the column
    /// just records the reason it didn't run.
    pub ran: bool,
    /// `true` iff `normalize_trace(iverilog) == normalize_trace(verilator)`
    /// (byte-equal post-reset traces) — drives the
    /// `saw_design_with_cross_simulator_agreement` coverage fact.
    pub success: bool,
    /// Number of post-reset sample lines compared (the length of
    /// the normalized trace). Zero when `ran=false`.
    pub n_samples: usize,
    /// Free-form skip reason when `ran=false` (e.g., "iverilog or
    /// verilator absent from $PATH", "verilator pre-step failed",
    /// "yosys pre-step failed"). Empty when `ran=true`.
    pub skip_reason: String,
    /// First-mismatch counterexample excerpt (up to 10 lines from
    /// each side, side-by-side) when `success=false` and `ran=true`.
    /// Per the Phase-7 doctrine — every mismatch is a retained
    /// counterexample, never a silent pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mismatch_excerpt: Option<String>,
    /// `SIGNOFF-AUTOMATION-EXPANSION.3` — token comparisons SKIPPED because one
    /// side carried a 4-state metavalue (`x`/`z`) the other cannot represent.
    /// **A high count means a weak verdict**: `success: true` with most tokens
    /// masked is agreement about very little, and a caller cannot see that from
    /// the boolean. Reported rather than folded away, the same choice
    /// `measure_km_evidence.py` makes when it prints a 0 and says the 0 is worthless.
    #[serde(default)]
    pub masked_tokens: usize,
    /// Token comparisons actually performed — the denominator for the above.
    #[serde(default)]
    pub compared_tokens: usize,
    /// The simulator step that failed on this design, when one did. `ran` is then
    /// `false`, and unlike a skip this is a finding: a crash, a hang or a refusal of
    /// legal RTL. Off the wire otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fault: Option<ToolInvocation>,
}

impl DiffSimReport {
    /// The check did not run, for a reason that says nothing about the design.
    pub fn not_run(skip_reason: String) -> Self {
        Self {
            ran: false,
            success: false,
            n_samples: 0,
            skip_reason,
            mismatch_excerpt: None,
            masked_tokens: 0,
            compared_tokens: 0,
            fault: None,
        }
    }

    /// A simulator failed on this design.
    fn from_failure(failure: SimFailure) -> Self {
        match failure {
            SimFailure::NotRun(reason) => Self::not_run(reason),
            SimFailure::Fault(fault) => Self {
                skip_reason: format!("{} failed on this design", fault.tool),
                fault: Some(*fault),
                ..Self::not_run(String::new())
            },
        }
    }
}

/// A port declaration parsed from an ANVIL-emitted SV header.
#[derive(Debug, Clone)]
pub struct DutPort {
    pub name: String,
    pub width: u32,
    pub is_input: bool,
}

/// Parse the port section of an ANVIL-emitted DUT module, or `None` if it cannot
/// be read. [`read_dut_ports`] says why, and that reason is what a report carries.
pub fn parse_dut_ports(sv: &str, top_name: &str) -> Option<Vec<DutPort>> {
    read_dut_ports(sv, top_name).ok()
}

/// Read the port section of an ANVIL-emitted DUT module
/// (`BUG-HUNT-ORCHESTRATION.2a`, lifted from `tool_matrix`'s
/// `DIFFERENTIAL-SIMULATION.3b.2` path), flattening every port to a width.
///
/// The testbench only ever drives a flat vector, which SystemVerilog lets a
/// packed port take, so a width is all it needs. It reads:
///
/// - `input logic name`, `input logic [7:0] name` and adjacent packed ranges,
/// - `output bit name` and `output bit [7:0] name`,
/// - `output byte unsigned name` and the other native integer output types,
/// - `input logic [W-1:0] name`, sized from the default of an emitted width
///   parameter (int, untyped or signed 32-bit logic),
/// - `input some_t name`, sized from the packed array or struct typedef.
///
/// Non-ANSI headers use the corresponding body declarations in header order.
///
/// Anything else is an `Err` naming what stopped it, and the caller reports that
/// as the reason the check did not run. Lines are whitespace-normalised with
/// `split_whitespace` rather than matched by prefix.
pub fn read_dut_ports(sv: &str, top_name: &str) -> Result<Vec<DutPort>, String> {
    let mut lines = sv.lines().map(str::trim).skip_while(|line| {
        let mut tokens = line.split_whitespace();
        !(tokens.next() == Some("module")
            && tokens
                .next()
                .is_some_and(|name| name.trim_end_matches(['(', '#']) == top_name))
    });
    let module_line = lines
        .next()
        .ok_or_else(|| format!("no module named `{top_name}`"))?;
    let mut params: Vec<(String, i64)> = Vec::new();
    if module_line.contains('#') {
        loop {
            let line = lines
                .next()
                .ok_or_else(|| format!("parameter list of `{top_name}` never ends"))?;
            if line.starts_with(')') {
                break;
            }
            params.push(read_parameter(line)?);
        }
    } else if !module_line.contains('(') {
        // `module top` with the port list opening on a later line.
        lines
            .next()
            .ok_or_else(|| format!("port list of `{top_name}` never opens"))?;
    }
    let mut header = Vec::new();
    for line in lines.by_ref() {
        if line.starts_with(");") || line == ")" {
            return read_port_declarations(sv, &header, &params, lines);
        }
        let stripped = line.trim_start_matches('(').trim();
        if !stripped.is_empty() {
            header.push(stripped);
        }
    }
    Err(format!("port list of `{top_name}` never closes"))
}

fn read_port_declarations<'a>(
    sv: &str,
    header: &[&str],
    params: &[(String, i64)],
    mut body: impl Iterator<Item = &'a str>,
) -> Result<Vec<DutPort>, String> {
    let is_name = |line: &&str| line.trim_end_matches(',').split_whitespace().count() == 1;
    if header.iter().all(is_name) {
        return header
            .iter()
            .map(|name| {
                let name = name.trim_end_matches(',');
                let declaration = body
                    .next()
                    .and_then(|line| line.strip_suffix(';'))
                    .ok_or_else(|| format!("no body declaration for port `{name}`"))?;
                let port = read_port(sv, declaration, params)?;
                if port.name != name {
                    return Err(format!("expected the body declaration for port `{name}`"));
                }
                Ok(port)
            })
            .collect();
    }
    header
        .iter()
        .map(|line| read_port(sv, line, params))
        .collect()
}

/// Read the default value of one emitted width parameter.
fn read_parameter(line: &str) -> Result<(String, i64), String> {
    let tokens: Vec<&str> = line.trim_end_matches(',').split_whitespace().collect();
    if let ["parameter", "int", name, "=", value]
    | ["parameter", name, "=", value]
    | ["parameter", "logic", "signed", "[31:0]", name, "=", value] = tokens.as_slice()
    {
        if let Ok(value) = value.parse() {
            return Ok(((*name).to_string(), value));
        }
    }
    Err(format!("a parameter it cannot read: `{line}`"))
}

/// One port line, without its trailing whitespace.
fn read_port(sv: &str, line: &str, params: &[(String, i64)]) -> Result<DutPort, String> {
    let tokens: Vec<&str> = line.trim_end_matches(',').split_whitespace().collect();
    let cannot_read = || format!("a port it cannot read: `{line}`");
    let (is_input, rest) = match tokens.split_first() {
        Some((&"input", rest)) => (true, rest),
        Some((&"output", rest)) => (false, rest),
        _ => return Err(cannot_read()),
    };
    let (width, name) = match rest {
        ["logic" | "bit", name] => (1, *name),
        ["logic" | "bit", ranges, name] => {
            (packed_width(ranges, params).ok_or_else(cannot_read)?, *name)
        }
        [keyword, "unsigned", name] if !is_input => (
            IntegerOutputType::width_for_keyword(keyword).ok_or_else(cannot_read)?,
            *name,
        ),
        [type_name, name] => (aggregate_typedef_width(sv, type_name)?, *name),
        _ => return Err(cannot_read()),
    };
    Ok(DutPort {
        name: name.to_string(),
        width,
        is_input,
    })
}

/// The flattened width of one or more adjacent packed ranges.
fn packed_width(ranges: &str, params: &[(String, i64)]) -> Option<u32> {
    if !ranges.starts_with('[') {
        return None;
    }
    ranges.split_inclusive(']').try_fold(1u32, |width, range| {
        width.checked_mul(range_width(range, params)?)
    })
}

/// The width of `[msb:lsb]`, whose bounds may name a parameter.
fn range_width(range: &str, params: &[(String, i64)]) -> Option<u32> {
    let inner = range.strip_prefix('[')?.strip_suffix(']')?;
    let (msb, lsb) = inner.split_once(':')?;
    let width = bound_value(msb, params)?
        .checked_sub(bound_value(lsb, params)?)?
        .checked_add(1)?;
    u32::try_from(width).ok().filter(|width| *width > 0)
}

/// A range bound: `7`, `W` or `W-1`.
fn bound_value(bound: &str, params: &[(String, i64)]) -> Option<i64> {
    let bound = bound.trim();
    if let Ok(value) = bound.parse() {
        return Some(value);
    }
    let (name, less) = match bound.split_once('-') {
        Some((name, less)) => (name.trim(), less.trim().parse::<i64>().ok()?),
        None => (bound, 0),
    };
    let value = params.iter().find(|(p, _)| p == name)?.1;
    value.checked_sub(less)
}

fn aggregate_typedef_width(sv: &str, type_name: &str) -> Result<u32, String> {
    let suffix = format!(" {type_name};");
    if let Some(ranges) = sv
        .lines()
        .filter_map(|line| line.trim().strip_prefix("typedef logic "))
        .find_map(|declaration| declaration.strip_suffix(&suffix))
    {
        return packed_width(ranges, &[])
            .ok_or_else(|| format!("a packed array typedef it cannot size: `{type_name}`"));
    }
    struct_width(sv, type_name)
}

/// The total width of `typedef struct packed { logic ...; } type_name;`.
fn struct_width(sv: &str, type_name: &str) -> Result<u32, String> {
    let end = sv
        .find(&format!("}} {type_name};"))
        .ok_or_else(|| format!("a port type with no packed struct to size it: `{type_name}`"))?;
    let start = sv[..end]
        .rfind("typedef struct packed {")
        .ok_or_else(|| format!("a port type that is not a packed struct: `{type_name}`"))?;
    let body = &sv[start + "typedef struct packed {".len()..end];
    let mut total = 0;
    for field in body.lines().map(str::trim).filter(|f| !f.is_empty()) {
        let tokens: Vec<&str> = field.trim_end_matches(';').split_whitespace().collect();
        total += match tokens.as_slice() {
            ["logic", _] => 1,
            ["logic", range, _] => range_width(range, &[])
                .ok_or_else(|| format!("a field of `{type_name}` it cannot size: `{field}`"))?,
            _ => {
                return Err(format!(
                    "a field of `{type_name}` it cannot size: `{field}`"
                ))
            }
        };
    }
    if total == 0 {
        return Err(format!("a port type with no fields: `{type_name}`"));
    }
    Ok(total)
}

/// Emit a parameter-less SV testbench from a `Vec<DutPort>` (the
/// strict-subset parser's output). The shape mirrors
/// [`emit_testbench`]'s IR-driven version, but is driven from parsed
/// ports — this is the path the SV-text consumer (`tool_matrix`'s
/// `--diff-sim` column, and now the bug-hunt loop) uses when it has
/// no live `Module` in scope. One-bit `clk_n` and `clk_n_*` inputs are
/// falling-edge clocks. Other one-bit `clk` and `clk_*` inputs use rising edges.
/// One-bit `rst_n` and `rst_n_*` inputs are active-low resets, and one-bit
/// `rst` and other `rst_*` inputs are active-high resets.
pub fn emit_testbench_for_ports(top_name: &str, ports: &[DutPort], n_vectors: usize) -> String {
    let inputs: Vec<&DutPort> = ports.iter().filter(|p| p.is_input).collect();
    let outputs: Vec<&DutPort> = ports.iter().filter(|p| !p.is_input).collect();
    let mut controls = TestbenchControls::default();
    for port in inputs.iter().filter(|port| port.width == 1) {
        let name = port.name.as_str();
        if name == "clk" || name.starts_with("clk_") {
            controls.clocks.push(TestbenchClock {
                name,
                falling: name == "clk_n" || name.starts_with("clk_n_"),
            });
        } else if name == "rst_n" || name.starts_with("rst_n_") {
            controls.resets.push((name, false));
        } else if name == "rst" || name.starts_with("rst_") {
            controls.resets.push((name, true));
        }
    }
    if controls.clocks.is_empty() {
        controls.resets.clear();
    }
    let data_inputs: Vec<&DutPort> = inputs
        .iter()
        .copied()
        .filter(|p| !controls.includes(&p.name))
        .collect();
    let n_data = data_inputs.len();
    let vectors = baked_input_vectors(0, n_data, n_vectors);
    let mut s = String::new();
    s.push_str("// DIFFERENTIAL-SIMULATION.3b.2 — tool_matrix --diff-sim testbench\n");
    s.push_str("module tb;\n");
    for p in &inputs {
        if p.width == 1 {
            s.push_str(&format!("    reg {};\n", p.name));
        } else {
            s.push_str(&format!("    reg [{}:0] {};\n", p.width - 1, p.name));
        }
    }
    for p in &outputs {
        if p.width == 1 {
            s.push_str(&format!("    wire {};\n", p.name));
        } else {
            s.push_str(&format!("    wire [{}:0] {};\n", p.width - 1, p.name));
        }
    }
    s.push_str(&format!("    {top_name} dut (\n"));
    let all_ports: Vec<&DutPort> = inputs
        .iter()
        .copied()
        .chain(outputs.iter().copied())
        .collect();
    for (i, p) in all_ports.iter().enumerate() {
        let comma = if i + 1 < all_ports.len() { "," } else { "" };
        s.push_str(&format!("        .{}({}){}\n", p.name, p.name, comma));
    }
    s.push_str("    );\n");

    if let Some(clock) = controls.clocks.first() {
        let name = clock.name;
        let (active, inactive) = clock.active_and_inactive_edges();
        controls.begin_clocked_stimulus(&mut s);
        for p in &data_inputs {
            s.push_str(&format!(
                "        {} = {};\n",
                p.name,
                fmt_sv_hex(0, p.width)
            ));
        }
        controls.finish_warmup(&mut s, clock);
        for v in &vectors {
            writeln!(s, "        @({inactive} {name});").unwrap();
            for (i, p) in data_inputs.iter().enumerate() {
                let val = v.get(i).copied().unwrap_or(0);
                s.push_str(&format!(
                    "        {} = {};\n",
                    p.name,
                    fmt_stimulus(val, p.width)
                ));
            }
            writeln!(s, "        @({active} {name});").unwrap();
            writeln!(s, "        @({inactive} {name});").unwrap();
            push_display_for_ports(&mut s, &outputs);
        }
        s.push_str("        $finish;\n");
        s.push_str("    end\n");
    } else {
        s.push_str("    initial begin\n");
        for v in &vectors {
            for (i, p) in data_inputs.iter().enumerate() {
                let val = v.get(i).copied().unwrap_or(0);
                s.push_str(&format!(
                    "        {} = {};\n",
                    p.name,
                    fmt_stimulus(val, p.width)
                ));
            }
            s.push_str("        #1;\n");
            push_display_for_ports(&mut s, &outputs);
        }
        s.push_str("        $finish;\n");
        s.push_str("    end\n");
    }
    s.push_str("endmodule\n");
    s
}

fn push_display_for_ports(s: &mut String, outputs: &[&DutPort]) {
    if outputs.is_empty() {
        s.push_str("        $display(\"NO_OUT\");\n");
        return;
    }
    let fmt = (0..outputs.len())
        .map(|_| "%h")
        .collect::<Vec<_>>()
        .join(" ");
    s.push_str(&format!("        $display(\"{fmt}\",\n"));
    for (i, p) in outputs.iter().enumerate() {
        let comma = if i + 1 < outputs.len() { "," } else { "" };
        s.push_str(&format!("            {}{}\n", p.name, comma));
    }
    s.push_str("        );\n");
}

/// Drive one DUT through both simulators and byte-compare the
/// normalized post-reset traces, returning a [`DiffSimReport`]
/// (`BUG-HUNT-ORCHESTRATION.2a`, lifted verbatim from `tool_matrix`'s
/// `run_diff_sim_for_module`). `work_dir` is the (caller-chosen)
/// sandbox directory for the run's `dut.sv` / `tb.sv` / sim artifacts
/// — never agent-supplied (decision `0004`); the caller computes it.
/// `sv_text` is the already-emitted DUT SystemVerilog (held verbatim
/// for byte-stability); `top_name` is its top module; `n_vectors` is
/// the baked input-vector count. The harness is friendly when tools
/// are absent: it returns a `ran: false` report with a skip reason
/// rather than failing. It only parses the DUT's port section (a
/// stable strict subset of SV) to build the testbench; the full
/// testbench-from-IR path stays in [`emit_testbench`].
pub fn run_agreement(
    work_dir: &Path,
    top_name: &str,
    sv_text: &str,
    n_vectors: usize,
) -> DiffSimReport {
    if crate::downstream::holds_soft_union(sv_text) {
        return DiffSimReport::not_run(format!(
            "iverilog cannot compare this: {}",
            crate::downstream::SOFT_UNION_NOT_READ
        ));
    }
    if !tools_present() {
        return DiffSimReport::not_run("iverilog and/or verilator absent from $PATH".to_string());
    }
    let ports = match read_dut_ports(sv_text, top_name) {
        Ok(ports) => ports,
        Err(why) => {
            return DiffSimReport::not_run(format!(
                "could not read the ports of `{top_name}`: {why}"
            ));
        }
    };

    if let Err(e) = std::fs::create_dir_all(work_dir) {
        return DiffSimReport::not_run(format!("create diff-sim work dir failed: {e}"));
    }
    // Verilator builds from inside this directory, so a relative path would be
    // resolved twice and find nothing. `tool_matrix --out ./x` reached this, where
    // every row read `ran: false` and the run still exited clean.
    let work_dir = match std::fs::canonicalize(work_dir) {
        Ok(path) => path,
        Err(e) => {
            return DiffSimReport::not_run(format!("resolve diff-sim work dir failed: {e}"));
        }
    };
    let work_dir = work_dir.as_path();
    if crate::emit::references_output_assignment_header(sv_text) {
        if let Err(e) = crate::emit::write_output_assignment_header(work_dir) {
            return DiffSimReport::not_run(format!("write DUT assignment header failed: {e}"));
        }
    }
    let dut_path = work_dir.join("dut.sv");
    let tb_path = work_dir.join("tb.sv");
    let tb_text = emit_testbench_for_ports(top_name, &ports, n_vectors);
    let zeroed_path = work_dir.join("dut_zeroed.sv");
    if std::fs::write(&dut_path, sv_text).is_err()
        || std::fs::write(&zeroed_path, zero_unreset_state(sv_text)).is_err()
        || std::fs::write(&tb_path, &tb_text).is_err()
    {
        return DiffSimReport::not_run("write dut.sv / tb.sv failed".to_string());
    }
    let iv = match simulate_iverilog(work_dir) {
        Ok(trace) => trace,
        Err(failure) => return DiffSimReport::from_failure(failure),
    };
    let vl = match simulate_verilator(work_dir) {
        Ok(trace) => trace,
        Err(failure) => return DiffSimReport::from_failure(failure),
    };
    let norm_iv = normalize_trace(&iv);
    let norm_vl = normalize_trace(&vl);
    if norm_iv.is_empty() {
        return DiffSimReport::not_run("iverilog produced no hex trace lines".to_string());
    }
    // `SIGNOFF-AUTOMATION-EXPANSION.3` — position-preserving, 4-state-aware.
    // A raw `norm_iv == norm_vl` byte-compare cannot express "these agree wherever
    // both are defined", which is the only claim a 2-state / 4-state pair supports.
    let agreement = compare_traces(&norm_iv, &norm_vl);
    if agreement.agree {
        DiffSimReport {
            ran: true,
            success: true,
            n_samples: norm_iv.len(),
            skip_reason: String::new(),
            mismatch_excerpt: None,
            masked_tokens: agreement.masked_tokens,
            compared_tokens: agreement.compared_tokens,
            fault: None,
        }
    } else {
        // Retained counterexample per the Phase-7 doctrine. First
        // 10 sample lines from each side, side-by-side.
        let mut excerpt = String::new();
        excerpt.push_str("iverilog | verilator\n");
        let n = norm_iv.len().min(norm_vl.len()).min(10);
        for i in 0..n {
            excerpt.push_str(&format!("{} | {}\n", norm_iv[i], norm_vl[i]));
        }
        if norm_iv.len() != norm_vl.len() {
            excerpt.push_str(&format!(
                "(traces differ in length: iverilog={} vs verilator={})\n",
                norm_iv.len(),
                norm_vl.len()
            ));
        }
        // State the evidential weight beside the counterexample: a comparison in
        // which most tokens were masked is weak, and a reader cannot tell that
        // from the excerpt alone.
        excerpt.push_str(&format!(
            "({} token(s) compared, {} masked as 4-state x/z)\n",
            agreement.compared_tokens, agreement.masked_tokens
        ));
        DiffSimReport {
            ran: true,
            success: false,
            n_samples: norm_iv.len(),
            skip_reason: String::new(),
            mismatch_excerpt: Some(excerpt),
            masked_tokens: agreement.masked_tokens,
            compared_tokens: agreement.compared_tokens,
            fault: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `parse_dut_ports` recognises ANVIL's emitter port shape
    /// (moved here with the function in `BUG-HUNT-ORCHESTRATION.2a`).
    #[test]
    fn parse_dut_ports_recognises_anvil_emitter_shape() {
        // Synthetic ANVIL-shape SV header. The strict-subset
        // parser only needs the port declarations between `(` and
        // `);` after `module <top> (`.
        let sv = "\
module dummy_top (\n\
    input logic clk,\n\
    input logic rst_n,\n\
    input logic [7:0] i_a,\n\
    input logic [0:0] i_b,\n\
    output logic [15:0] o_x,\n\
    output logic o_y\n\
);\n\
endmodule\n";
        let ports = parse_dut_ports(sv, "dummy_top").expect("parse should succeed");
        assert_eq!(ports.len(), 6);
        let names: Vec<_> = ports.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["clk", "rst_n", "i_a", "i_b", "o_x", "o_y"]);
        assert_eq!(ports[0].width, 1);
        assert_eq!(ports[2].width, 8);
        assert_eq!(ports[4].width, 16);
        assert!(ports[0].is_input);
        assert!(!ports[4].is_input);
    }

    /// Each memory and read register starts at zero, in either declared form, and
    /// nothing else in the text moves.
    #[test]
    fn every_memory_starts_at_zero_and_nothing_else_moves() {
        let sv = "\
module top (\n\
    input logic clk\n\
);\n\
    logic [12:0] mem_0 [0:3];\n\
    logic [12:0] memrd_0;\n\
    logic mem_1 [0:7];\n\
    logic memrd_1;\n\
    logic [12:0] mem_a [0:3];\n\
    logic [12:0] other;\n\
    logic [7:0] memrd_x;\n\
endmodule\n";
        let out = zero_unreset_state(sv);
        assert!(out.contains("logic [12:0] mem_0 [0:3];\n    initial for (int i = 0; i <= 3; i++) mem_0[i] = '0;\n"), "{out}");
        assert!(
            out.contains("logic [12:0] memrd_0;\n    initial memrd_0 = '0;\n"),
            "{out}"
        );
        assert!(
            out.contains(
                "logic mem_1 [0:7];\n    initial for (int i = 0; i <= 7; i++) mem_1[i] = '0;\n"
            ),
            "{out}"
        );
        assert!(
            out.contains("logic memrd_1;\n    initial memrd_1 = '0;\n"),
            "{out}"
        );
        assert_eq!(out.matches("initial").count(), 4, "{out}");
        // The original lines are all still there, in order.
        let kept: String = out
            .lines()
            .filter(|l| !l.contains("initial"))
            .map(|l| format!("{l}\n"))
            .collect();
        assert_eq!(kept, sv);
    }

    #[test]
    fn initializes_only_resetless_flops_in_each_module() {
        let sv =
            "module mixed(input logic clk_n, input logic rst_n, input logic en, input logic d);
    logic flop_0;
    logic flop_1;
    logic flop_2;
    logic flop_3;
    logic flop_4;
    always_ff @(negedge clk_n or negedge rst_n) begin
        if (!rst_n) begin
            flop_0 <= 1'b0;
        end else begin
            flop_0 <= d;
        end
    end
    always_ff @(negedge clk_n) begin
        if (!rst_n) begin
            flop_1 <= 1'b0;
        end else begin
            if (en) flop_1 <= d;
        end
    end
    always_ff @(negedge clk_n) begin
        if (en) flop_2 <= d;
        flop_3 <= d;
        if ((en) == 1'b1) flop_4 <= d;
    end
endmodule
module clock_only(input logic clk, input logic d);
    logic flop_0;
    always_ff @(posedge clk) begin
        flop_0 <= d;
    end
endmodule
";
        let text = zero_unreset_state(sv);
        assert!(text.contains(concat!(
            "    initial flop_2 = '0;\n",
            "    initial flop_3 = '0;\n",
            "    initial flop_4 = '0;\n",
            "    always_ff @(negedge clk_n)"
        )));
        assert!(text.contains("    initial flop_0 = '0;\n    always_ff @(posedge clk)"));
        assert_eq!(text.matches("initial flop_").count(), 4);
        let original: String = text
            .split_inclusive('\n')
            .filter(|line| !line.trim_start().starts_with("initial "))
            .collect();
        assert_eq!(original, sv);
    }

    /// A width named by a parameter is read at the parameter's default, which is
    /// what the testbench leaves it at.
    #[test]
    fn a_parameterised_port_is_sized_from_the_header() {
        let sv = "\
module top #(\n\
    parameter int W = 32\n\
) (\n\
    input  logic [W-1:0] i_0,\n\
    input  logic  i_1,\n\
    output bit [W-1:0] o_0\n\
);\n\
endmodule\n";
        for declaration_type in ["int ", "", "logic signed [31:0] "] {
            let source = sv.replace("parameter int ", &format!("parameter {declaration_type}"));
            let ports = read_dut_ports(&source, "top").expect("parse should succeed");
            let widths: Vec<_> = ports.iter().map(|p| (p.name.as_str(), p.width)).collect();
            assert_eq!(widths, vec![("i_0", 32), ("i_1", 1), ("o_0", 32)]);
        }
    }

    #[test]
    fn a_non_ansi_port_is_sized_from_its_body_declaration() {
        let sv = "\
module top #(\n\
    parameter int W = 8\n\
) (\n\
    i_0,\n\
    o_0,\n\
    o_1\n\
);\n\
    input logic [W-1:0] i_0;\n\
    output bit [W-1:0] o_0;\n\
    output bit o_1;\n\
endmodule\n";
        let ports = read_dut_ports(sv, "top").expect("read non-ANSI declarations");
        let signature: Vec<_> = ports
            .iter()
            .map(|port| (port.name.as_str(), port.width, port.is_input))
            .collect();
        assert_eq!(
            signature,
            [("i_0", 8, true), ("o_0", 8, false), ("o_1", 1, false)]
        );
        let wrong_name = sv.replace("output bit o_1;", "output bit wrong;");
        assert!(read_dut_ports(&wrong_name, "top").is_err());
    }

    #[test]
    fn native_integer_output_ports_use_their_intrinsic_widths() {
        let sv = "\
module top (\n\
    output byte unsigned b,\n\
    output shortint unsigned s,\n\
    output int unsigned i,\n\
    output longint unsigned l,\n\
    output integer unsigned legacy\n\
);\n\
endmodule\n";
        let ports = read_dut_ports(sv, "top").expect("read native output widths");
        let widths: Vec<_> = ports.iter().map(|port| port.width).collect();
        assert_eq!(widths, [8, 16, 32, 64, 32]);
        assert!(ports.iter().all(|port| !port.is_input));
    }

    #[test]
    fn packed_array_ports_use_the_product_of_their_dimensions() {
        let sv = "\
typedef logic [2:0][4:0] array_t;\n\
module top (\n\
    input logic [2:0][4:0] a,\n\
    output array_t q\n\
);\n\
endmodule\n";
        let ports = read_dut_ports(sv, "top").expect("read both packed array forms");
        assert_eq!(ports[0].width, 15);
        assert_eq!(ports[1].width, 15);
        assert!(
            read_dut_ports(&sv.replace("[2:0][4:0] a", "[65535:0][65535:0] a"), "top").is_err()
        );
    }

    /// A packed struct port is its fields added up, which is all a flat vector needs.
    #[test]
    fn a_struct_port_is_sized_from_its_typedef() {
        let sv = "\
typedef struct packed {\n\
    logic [1:0] i_0;\n\
    logic [7:0] i_2;\n\
    logic i_3;\n\
} top_in_t;\n\
\n\
typedef struct packed {\n\
    logic [26:0] o_0;\n\
} top_out_t;\n\
\n\
module top (\n\
    input  logic  clk,\n\
    input  top_in_t top_in,\n\
    output top_out_t top_out\n\
);\n\
endmodule\n";
        let ports = read_dut_ports(sv, "top").expect("parse should succeed");
        let widths: Vec<_> = ports
            .iter()
            .map(|p| (p.name.as_str(), p.width, p.is_input))
            .collect();
        assert_eq!(
            widths,
            vec![
                ("clk", 1, true),
                ("top_in", 11, true),
                ("top_out", 27, false)
            ]
        );
    }

    /// What it cannot size, it says, and a report carries that as the reason the
    /// check did not run. A guessed width would drive the wrong number of bits.
    #[test]
    fn what_it_cannot_size_it_names() {
        let reason = |sv: &str| read_dut_ports(sv, "top").unwrap_err();
        assert!(reason("").contains("no module named `top`"));
        assert!(reason("module top (\n    input some_t a\n);\n")
            .contains("no packed struct to size it: `some_t`"));
        assert!(reason(
            "typedef struct packed {\n    some_t x;\n} t;\nmodule top (\n    input t a\n);\n"
        )
        .contains("a field of `t` it cannot size"));
        assert!(reason("module top (\n    input logic [N-1:0] a\n);\n")
            .contains("a port it cannot read"));
        assert!(
            reason("module top #(\n    parameter type T = int\n) (\n);\n")
                .contains("a parameter it cannot read")
        );
        assert!(reason("module top (\n    inout logic a\n);\n").contains("a port it cannot read"));
        assert!(reason("module top (\n    input logic a\n").contains("never closes"));
    }

    /// The module is matched by its whole name, so a shorter name inside a longer one
    /// does not read the wrong module's ports.
    #[test]
    fn a_module_is_found_by_its_whole_name() {
        let sv = "module top_b (\n    input logic wrong\n);\nendmodule\nmodule top (\n    input logic right\n);\nendmodule\n";
        let ports = read_dut_ports(sv, "top").unwrap();
        assert_eq!(ports[0].name, "right");
    }

    /// Only one simulator can read the 2023 overlay, so there is nothing to compare,
    /// and the report says so whether or not either simulator is installed.
    #[test]
    fn the_overlay_is_a_named_skip_of_the_comparison() {
        // Under the sandbox root, since a broken guard reaches this path and writes.
        let work_dir =
            crate::paths::sandbox_root().join(format!("overlay-skip-{}", std::process::id()));
        let report = run_agreement(
            &work_dir,
            "top",
            "module top (\n    input logic a\n);\n    union soft { logic a; logic [1:0] b; } u;\nendmodule\n",
            8,
        );
        let _ = std::fs::remove_dir_all(&work_dir);
        assert!(!report.ran);
        assert!(
            report.skip_reason.contains("union soft"),
            "{}",
            report.skip_reason
        );
    }

    /// `emit_testbench_for_ports` renders the combinational and
    /// sequential testbench shapes (moved here with the function in
    /// `BUG-HUNT-ORCHESTRATION.2a`).
    #[test]
    fn emit_testbench_for_ports_renders_combinational_and_sequential_shapes() {
        let comb_ports = vec![
            DutPort {
                name: "i_a".to_string(),
                width: 4,
                is_input: true,
            },
            DutPort {
                name: "o_y".to_string(),
                width: 4,
                is_input: false,
            },
        ];
        let comb_tb = emit_testbench_for_ports("comb_top", &comb_ports, 4);
        assert!(comb_tb.contains("module tb;"));
        assert!(comb_tb.contains("comb_top dut ("));
        assert!(comb_tb.contains("$display("));
        assert!(comb_tb.contains("#1;"));
        // Combinational: no clock generator.
        assert!(!comb_tb.contains("always #5 clk = ~clk;"));

        let seq_ports = vec![
            DutPort {
                name: "clk".to_string(),
                width: 1,
                is_input: true,
            },
            DutPort {
                name: "rst_n".to_string(),
                width: 1,
                is_input: true,
            },
            DutPort {
                name: "i_a".to_string(),
                width: 4,
                is_input: true,
            },
            DutPort {
                name: "o_y".to_string(),
                width: 4,
                is_input: false,
            },
        ];
        let seq_tb = emit_testbench_for_ports("seq_top", &seq_ports, 4);
        assert!(seq_tb.contains("module tb;"));
        assert!(seq_tb.contains("seq_top dut ("));
        assert!(seq_tb.contains("always #5 clk = ~clk;"));
        // Sequential: cycle-accurate negedge/posedge idiom.
        assert!(seq_tb.contains("@(posedge clk);"));
        assert!(seq_tb.contains("@(negedge clk);"));
        // Reset is asserted in the prologue.
        assert!(seq_tb.contains("rst_n = 1'b0;"));

        let mut falling_ports = seq_ports.clone();
        falling_ports[0].name = "clk_n".into();
        let falling_tb = emit_testbench_for_ports("falling_top", &falling_ports, 4);
        assert!(falling_tb.contains("initial clk_n = 1'b1;"));
        assert!(falling_tb.contains("@(posedge clk_n);\n        rst_n = 1'b1;"));
        assert!(
            falling_tb.contains("@(negedge clk_n);\n        @(posedge clk_n);\n        $display")
        );

        let mut mixed_ports = seq_ports.clone();
        for name in ["clk_n_b", "rst_b"] {
            mixed_ports.push(DutPort {
                name: name.into(),
                width: 1,
                is_input: true,
            });
        }
        let mixed_tb = emit_testbench_for_ports("mixed_top", &mixed_ports, 4);
        assert!(mixed_tb.contains("initial clk = 1'b0;"));
        assert!(mixed_tb.contains("initial clk_n_b = 1'b1;"));
        assert!(mixed_tb.contains("initial begin\n        rst_n = 1'b0;\n        rst_b = 1'b1;"));
        assert!(mixed_tb.contains("@(negedge clk);\n        rst_n = 1'b1;\n        rst_b = 1'b0;"));
        assert_eq!(mixed_tb.matches("rst_b = ").count(), 2);
    }

    /// `run_agreement` is a friendly no-op when the simulators are
    /// absent — it returns `ran: false` with a clear skip reason
    /// rather than failing (`BUG-HUNT-ORCHESTRATION.2a`). Tool-gated
    /// agreement proofs live in `tests/diff_sim.rs` / the
    /// `tool_matrix` `#[ignore]` e2e gate.
    #[test]
    fn run_agreement_is_a_friendly_no_op_without_tools() {
        if tools_present() {
            // On a machine with both simulators this path can't be
            // exercised without spawning them; the tool-gated e2e
            // gate covers the present-tools case. Skip cleanly.
            return;
        }
        let dir = crate::paths::process_scratch("anvil-diff-sim-noop-probe");
        let report = run_agreement(&dir, "m", "module m (\n);\nendmodule\n", 4);
        assert!(!report.ran);
        assert!(!report.success);
        assert_eq!(report.n_samples, 0);
        assert!(report.skip_reason.contains("absent from $PATH"));
    }

    /// `baked_input_vectors` is reproducible for fixed `(seed,
    /// n_inputs, n_vectors)` and starts with the documented
    /// canonical-edge-case triple.
    #[test]
    fn baked_input_vectors_are_reproducible_with_canonical_edge_cases() {
        let a = baked_input_vectors(7, 3, 8);
        let b = baked_input_vectors(7, 3, 8);
        assert_eq!(a, b);
        assert_eq!(a.len(), 8);
        assert_eq!(a[0], vec![0u128, 0, 0]);
        assert_eq!(a[1], vec![u128::MAX, u128::MAX, u128::MAX]);
        assert_eq!(a[2], vec![1, 0, 0]);
        let c = baked_input_vectors(42, 3, 8);
        assert_ne!(a, c, "distinct seeds must differ in the pseudo-random tail");
    }

    /// `fmt_sv_hex` produces fixed-width SV hex literals matching
    /// the declared port width, masked.
    #[test]
    fn fmt_sv_hex_produces_fixed_width_masked_literals() {
        assert_eq!(fmt_sv_hex(0xa, 4), "4'ha");
        assert_eq!(fmt_sv_hex(0, 1), "1'h0");
        assert_eq!(fmt_sv_hex(1, 1), "1'h1");
        assert_eq!(fmt_sv_hex(0xabc, 8), "8'hbc");
        assert_eq!(fmt_sv_hex(0x1ff, 9), "9'h1ff");
        assert_eq!(
            fmt_sv_hex(u128::MAX, 128),
            format!("128'h{:032x}", u128::MAX)
        );
    }

    /// `SIGNOFF-AUTOMATION-EXPANSION.3` — the exact trace pair measured at
    /// `CAPABILITY-BREADTH-EXPANSION.5a`, on a 4x8 inferrable RAM.
    ///
    /// iverilog is 4-state and prints `xx` for the four reads that precede any
    /// write; `verilator --binary` is 2-state and prints `00`. **The two simulators
    /// agree on every written location.** Before the repair, `normalize_trace` kept
    /// only all-hex lines, so iverilog's four `xx` samples were DROPPED while
    /// Verilator's four `00` were KEPT — 4 lines against 8 — and the survivors were
    /// compared positionally, manufacturing both a length and a content mismatch.
    ///
    /// DELETE-THE-SUBJECT (`DOCTRINE_ENFORCEMENT.md` §9): restore the hex-only
    /// predicate in `normalize_trace` (drop `is_sample_char`'s x/z arm) and this
    /// FAILS — the iverilog side normalizes to 4 lines and `compare_traces` reports
    /// the length disagreement.
    #[test]
    fn four_state_reads_of_uninitialized_memory_are_not_a_mismatch() {
        let iv = normalize_trace("xx\nxx\nxx\nxx\n01\n01\n05\n05\n");
        let vl = normalize_trace("00\n00\n00\n00\n01\n01\n05\n05\n");
        assert_eq!(
            iv.len(),
            8,
            "4-state sample lines must survive normalization"
        );
        assert_eq!(vl.len(), 8);
        let a = compare_traces(&iv, &vl);
        assert!(a.agree, "the simulators agree wherever both are defined");
        assert_eq!(
            a.masked_tokens, 4,
            "the four uninitialized reads are masked"
        );
        assert_eq!(a.compared_tokens, 4, "the four written reads are compared");
    }

    /// A REAL disagreement must still be a disagreement — the half that stops the
    /// repair from turning `--diff-sim` into a check that can never fail.
    #[test]
    fn a_defined_value_disagreement_is_still_a_mismatch() {
        let iv = normalize_trace("01\n02\n");
        let vl = normalize_trace("01\n03\n");
        assert!(!compare_traces(&iv, &vl).agree);
    }

    /// x/z masks only the token it appears in, never its neighbours on the line.
    #[test]
    fn masking_is_per_token_not_per_line() {
        let iv = normalize_trace("xx 02\n");
        let vl = normalize_trace("00 03\n");
        let a = compare_traces(&iv, &vl);
        assert!(
            !a.agree,
            "the second token disagrees and is not masked by the first"
        );
        assert_eq!(a.masked_tokens, 1);
        assert_eq!(a.compared_tokens, 1);
    }

    /// A length difference is a genuine finding: the emitted testbench issues
    /// exactly `n_vectors` `$display` calls to BOTH simulators, and a run that did
    /// not complete cannot reach the comparison (`run_iverilog` / `run_verilator`
    /// return `None` on a non-zero exit). So after the repair, unequal lengths can
    /// no longer be an artifact of the filter.
    #[test]
    fn a_length_difference_remains_a_disagreement() {
        let iv = normalize_trace("01\n02\n");
        let vl = normalize_trace("01\n02\n03\n");
        assert!(!compare_traces(&iv, &vl).agree);
    }

    /// `normalize_trace` filters to hex-only lines.
    #[test]
    fn normalize_trace_filters_to_hex_only_lines() {
        let raw = "\
        // banner\n\
        VERILATOR_VERSION 5.046\n\
        deadbeef\n\
        \n\
        ca fe ba be\n\
        Finished at time 100\n\
        beef\n";
        let n = normalize_trace(raw);
        // "ca fe ba be" passes the per-token hex test (every
        // whitespace-separated token is hex), so it's accepted.
        assert_eq!(n, vec!["deadbeef", "ca fe ba be", "beef"]);
    }
}
