//! DIFFERENTIAL-SIMULATION — `#[ignore]`-gated focused tests +
//! cargo-portable helper proofs.
//!
//! Per `.3a`'s design (`DEVELOPMENT_NOTES.md` "Tool-matrix
//! `--diff-sim` wiring + representative-subset selector + coverage
//! fact design") the harness helpers themselves were extracted to
//! `src/diff_sim/mod.rs` in `.3b.1` so `src/bin/tool_matrix.rs` can
//! share them — full-factorization doctrine,
//! `feedback_full_factorization.md`. This integration-test file
//! retains the load-bearing `#[ignore]`-gated focused proofs (one
//! combinational + one sequential) plus a smoke proof of
//! `emit_testbench` against a real generated `Module` (the unit
//! tests in `src/diff_sim/mod.rs::tests` cover the pure-input
//! helpers without pulling in the generator).

use anvil::diff_sim::{
    baked_input_vectors, emit_testbench, emit_testbench_for_ports, is_sequential, normalize_trace,
    read_dut_ports, run_agreement, run_iverilog, run_verilator, tools_present,
};
use anvil::ir::Module;
use anvil::{Config, Generator};

fn build_one_module(seed: u64, sequential: bool) -> Module {
    // Override only what the diff-sim shape needs; leave the rest at
    // `Config::default()` (struct-update keeps clippy happy).
    let cfg = Config {
        seed,
        flop_prob: if sequential { 1.0 } else { 0.0 },
        ..Config::default()
    };
    let mut gen = Generator::new(cfg);
    gen.generate_module()
}

// ===================================================================
// `.2b`'s tool-equipped `#[ignore]` proofs.
// ===================================================================

/// Combinational differential proof: drive both sims, byte-compare
/// post-reset traces. `#[ignore]` so the portable `cargo test`
/// stays green tool-less (Phase-1 doctrine).
#[test]
#[ignore]
fn differential_simulation_combinational() {
    if !tools_present() {
        eprintln!(
            "differential_simulation_combinational: iverilog and/or verilator not on $PATH \
             (skipping; rerun with both installed for the differential gate)"
        );
        return;
    }
    let seed = 7u64;
    let top = build_one_module(seed, false);
    let n_inputs = top
        .inputs
        .iter()
        .filter(|p| p.name != "clk" && p.name != "rst_n")
        .count();
    let vectors = baked_input_vectors(seed, n_inputs, 8);
    let tb_sv = emit_testbench(&top, &vectors);

    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("diff-sim-comb");
    std::fs::create_dir_all(&dir).expect("can create harness dir");
    std::fs::write(dir.join("dut.sv"), anvil::emit::to_sv(&top)).expect("write dut.sv");
    std::fs::write(dir.join("tb.sv"), &tb_sv).expect("write tb.sv");

    let trace_iv = run_iverilog(&dir).expect("iverilog must run");
    let trace_vl = run_verilator(&dir).expect("verilator must run");
    let norm_iv = normalize_trace(&trace_iv);
    let norm_vl = normalize_trace(&trace_vl);

    assert!(
        !norm_iv.is_empty(),
        "iverilog produced no hex trace lines; raw=\n{trace_iv}"
    );
    assert_eq!(
        norm_iv, norm_vl,
        "combinational differential mismatch (seed={seed}, dir={dir:?}); \
         iverilog=\n{trace_iv}\nverilator=\n{trace_vl}"
    );
    eprintln!(
        "differential_simulation_combinational clean across {} samples (seed={seed})",
        norm_iv.len()
    );
}

/// Sequential differential proof: same shape with reset + warmup +
/// per-cycle sampling. The post-reset canonical sample point
/// neutralises the pre-reset 4-state gap from `.1`.
#[test]
#[ignore]
fn differential_simulation_sequential() {
    if !tools_present() {
        eprintln!(
            "differential_simulation_sequential: iverilog and/or verilator not on $PATH \
             (skipping; rerun with both installed for the differential gate)"
        );
        return;
    }
    let seed = 42u64;
    let top = build_one_module(seed, true);
    let n_inputs = top
        .inputs
        .iter()
        .filter(|p| p.name != "clk" && p.name != "rst_n")
        .count();
    let vectors = baked_input_vectors(seed, n_inputs, 8);
    let tb_sv = emit_testbench(&top, &vectors);

    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("diff-sim-seq");
    std::fs::create_dir_all(&dir).expect("can create harness dir");
    std::fs::write(dir.join("dut.sv"), anvil::emit::to_sv(&top)).expect("write dut.sv");
    std::fs::write(dir.join("tb.sv"), &tb_sv).expect("write tb.sv");

    let trace_iv = run_iverilog(&dir).expect("iverilog must run");
    let trace_vl = run_verilator(&dir).expect("verilator must run");
    let norm_iv = normalize_trace(&trace_iv);
    let norm_vl = normalize_trace(&trace_vl);

    assert!(
        !norm_iv.is_empty(),
        "iverilog produced no hex trace lines; raw=\n{trace_iv}"
    );
    assert_eq!(
        norm_iv, norm_vl,
        "sequential differential mismatch (seed={seed}, dir={dir:?}); \
         iverilog=\n{trace_iv}\nverilator=\n{trace_vl}"
    );
    eprintln!(
        "differential_simulation_sequential clean across {} post-reset samples (seed={seed})",
        norm_iv.len()
    );
}

// ===================================================================
// Cargo-portable proofs that round-trip through a real generated
// `Module` — exercises `is_sequential` + `emit_testbench` against
// the live generator (the unit tests in `src/diff_sim/mod.rs::tests`
// cover the pure-input helpers without pulling in the generator,
// which keeps the lib unit suite cheap).
// ===================================================================

/// `is_sequential` returns `true` iff the module declares a clock
/// port — drives the testbench shape selection. Smoke-shape against
/// a `flop_prob=0.0` build (combinational) and a `flop_prob=1.0`
/// build (sequential).
#[test]
fn is_sequential_matches_clock_presence() {
    let comb = build_one_module(1, false);
    assert!(
        !is_sequential(&comb),
        "flop_prob=0.0 module should have no clock"
    );
    let seq = build_one_module(1, true);
    assert!(
        is_sequential(&seq),
        "flop_prob=1.0 module should have a clock"
    );
}

/// `emit_testbench` renders the documented shape: a `tb` module
/// containing the DUT instance, the input drivers, and at least one
/// `$display` per sample line.
#[test]
fn emit_testbench_has_the_documented_shape() {
    let top = build_one_module(7, false);
    let vectors = baked_input_vectors(7, top.inputs.len(), 4);
    let sv = emit_testbench(&top, &vectors);
    assert!(sv.contains("module tb;"));
    assert!(sv.contains(&format!("{} dut (", top.name)));
    assert!(sv.contains("$display("));
    assert!(sv.contains("$finish;"));
    assert!(sv.contains("endmodule"));
}

// ===================================================================
// The port shapes `types-max` writes: a width named by a parameter, and a packed
// struct. A flat vector drives both, so these prove the bits really arrive.
// ===================================================================

const STRUCT_DUT: &str = "\
typedef struct packed {
    logic [3:0] i_0;
    logic [7:0] i_1;
} top_in_t;

typedef struct packed {
    logic [11:0] o_0;
} top_out_t;

module top (
    input  top_in_t top_in,
    output top_out_t top_out
);
    assign top_out.o_0 = {top_in.i_0, top_in.i_1};
endmodule
";

const PARAMETER_DUT: &str = "\
module top #(
    parameter int W = 12
) (
    input  logic [W-1:0] i_0,
    output logic [W-1:0] o_0
);
    assign o_0 = ~i_0;
endmodule
";

fn scratch(tag: &str) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("diff-sim-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The first two rows of a real Icarus run: all inputs 0, then all inputs 1.
fn first_two_rows(tag: &str, sv: &str) -> Option<(String, String)> {
    if std::process::Command::new("iverilog")
        .arg("-V")
        .output()
        .is_err()
    {
        eprintln!("first_two_rows: iverilog is not on $PATH (skipping)");
        return None;
    }
    let ports = read_dut_ports(sv, "top").unwrap();
    let dir = scratch(tag);
    std::fs::write(dir.join("dut.sv"), sv).unwrap();
    std::fs::write(
        dir.join("tb.sv"),
        emit_testbench_for_ports("top", &ports, 4),
    )
    .unwrap();
    let trace = run_iverilog(&dir).expect("icarus runs the testbench");
    let _ = std::fs::remove_dir_all(&dir);
    let rows = normalize_trace(&trace);
    assert_eq!(rows.len(), 4, "{trace}");
    Some((rows[0].clone(), rows[1].clone()))
}

/// Every field of a struct port is driven, in the order the struct declares.
#[test]
fn a_struct_port_is_really_driven() {
    if let Some(rows) = first_two_rows("struct", STRUCT_DUT) {
        assert_eq!(rows, ("000".to_string(), "fff".to_string()));
    }
}

/// A parameterised port is driven at the parameter's full default width.
#[test]
fn a_parameterised_port_is_really_driven() {
    if let Some(rows) = first_two_rows("parameter", PARAMETER_DUT) {
        assert_eq!(rows, ("fff".to_string(), "000".to_string()));
    }
}

/// Both simulators take both shapes through the real comparison, and it compares.
#[test]
#[ignore]
fn both_simulators_compare_the_shapes_types_max_writes() {
    if !tools_present() {
        eprintln!(
            "both_simulators_compare_the_shapes_types_max_writes: a simulator is absent (skipping)"
        );
        return;
    }
    for (tag, sv) in [
        ("agree-struct", STRUCT_DUT),
        ("agree-parameter", PARAMETER_DUT),
    ] {
        let dir = scratch(tag);
        let report = run_agreement(&dir.join("run"), "top", sv, 8);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(report.ran, "{tag}: {}", report.skip_reason);
        assert!(report.success, "{tag}: {:?}", report.mismatch_excerpt);
        assert_eq!(report.compared_tokens, 8, "{tag}");
        assert_eq!(report.masked_tokens, 0, "{tag}");
    }
}

/// A shape it cannot size is reported with its name, and is not a clean comparison.
#[test]
#[ignore]
fn a_port_it_cannot_size_is_a_named_skip() {
    if !tools_present() {
        eprintln!("a_port_it_cannot_size_is_a_named_skip: a simulator is absent (skipping)");
        return;
    }
    let sv = "module top (\n    input some_t a\n);\nendmodule\n";
    let dir = scratch("named-skip");
    let report = run_agreement(&dir.join("run"), "top", sv, 8);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!report.ran);
    assert!(
        report.skip_reason.contains("some_t"),
        "{}",
        report.skip_reason
    );
}

/// A relative work directory still runs both simulators. `tool_matrix --out ./x`
/// takes this path, and it used to compare nothing while exiting clean.
#[test]
#[ignore]
fn a_relative_work_directory_still_compares() {
    if !tools_present() {
        eprintln!("a_relative_work_directory_still_compares: a simulator is absent (skipping)");
        return;
    }
    let absolute = scratch("relative");
    let here = std::env::current_dir().unwrap();
    let relative = absolute
        .strip_prefix(&here)
        .expect("the target directory is under the crate root")
        .join("run");
    assert!(relative.is_relative());
    let report = run_agreement(&relative, "top", PARAMETER_DUT, 8);
    let _ = std::fs::remove_dir_all(&absolute);
    assert!(report.ran, "{}", report.skip_reason);
    assert!(report.success, "{:?}", report.mismatch_excerpt);
    assert_eq!(report.compared_tokens, 8);
}

/// The shape that made a false mismatch. Nothing writes this memory, so in a 4-state
/// simulator its read is unknown, `case` takes `default` and prints a defined value,
/// and a 2-state simulator reading 0 takes the other arm. Neither is wrong.
const UNKNOWN_STEERS_A_BRANCH: &str = "\
module top (
    input logic clk,
    input logic rst_n,
    input logic [1:0] raddr,
    input logic [7:0] a,
    input logic [7:0] b,
    output logic [7:0] y
);
    logic [0:0] mem_0 [0:3];
    logic [0:0] memrd_0;
    always_ff @(posedge clk) begin
        memrd_0 <= mem_0[raddr];
    end
    always_comb begin
        case (memrd_0)
            1'b0: y = a;
            default: y = b;
        endcase
    end
endmodule
";

/// Both simulators start from the same state, so an unknown cannot steer them apart,
/// and with nothing unknown nothing is masked.
#[test]
#[ignore]
fn an_unknown_read_cannot_steer_the_simulators_apart() {
    if !tools_present() {
        eprintln!(
            "an_unknown_read_cannot_steer_the_simulators_apart: a simulator is absent (skipping)"
        );
        return;
    }
    let dir = scratch("unknown-branch");
    let report = run_agreement(&dir.join("run"), "top", UNKNOWN_STEERS_A_BRANCH, 16);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(report.ran, "{}", report.skip_reason);
    assert!(report.success, "{:?}", report.mismatch_excerpt);
    assert_eq!(report.masked_tokens, 0);
    assert_eq!(report.compared_tokens, 16);
}

/// The comparison still catches a real difference from that same defined start, so a
/// clean row above is not because it stopped looking. Which simulator is right is not
/// the point here: only that a design where they differ still reads as differing.
#[test]
#[ignore]
fn a_defined_start_does_not_hide_a_real_difference() {
    if !tools_present() {
        eprintln!(
            "a_defined_start_does_not_hide_a_real_difference: a simulator is absent (skipping)"
        );
        return;
    }
    // Verilator 5.048 to 5.050 miscompile this. On a fixed version it agrees, so this
    // only asserts on the versions known to be wrong.
    let version = anvil::downstream::tool_version("verilator").unwrap_or_default();
    if !version.contains("5.048") && !version.contains("5.050") {
        eprintln!(
            "a_defined_start_does_not_hide_a_real_difference: {version} is not affected (skipping)"
        );
        return;
    }
    let sv = "\
module top (
    input logic [21:0] a,
    output logic [21:0] y
);
    logic [21:0] s;
    assign s = a >> 3'h4;
    assign y = s >> 3'h4;
endmodule
";
    let dir = scratch("real-difference");
    let report = run_agreement(&dir.join("run"), "top", sv, 16);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(report.ran, "{}", report.skip_reason);
    assert!(
        !report.success,
        "the known Verilator bug should still read as a mismatch"
    );
}
