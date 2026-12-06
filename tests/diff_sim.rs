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
    baked_input_vectors, emit_testbench, emit_testbench_for_ports, fmt_stimulus, fmt_sv_hex,
    is_sequential, normalize_trace, read_dut_ports, run_agreement, run_iverilog, run_verilator,
    tools_present, DutPort,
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

#[test]
fn ir_testbench_uses_control_roles_with_caller_chosen_names() {
    let mut top = build_one_module(42, true);
    let clock = top.clock.unwrap();
    let reset = top.reset.unwrap();
    top.inputs
        .iter_mut()
        .find(|port| port.id == clock)
        .unwrap()
        .name = "tick".into();
    top.inputs
        .iter_mut()
        .find(|port| port.id == reset)
        .unwrap()
        .name = "clear".into();
    top.active_high_reset_ports.insert(reset);
    let sv = emit_testbench(&top, &[vec![0], vec![1]]);

    assert!(sv.contains("always #5 tick = ~tick;"));
    assert!(sv.contains("initial begin\n        clear = 1'b1;"));
    assert!(sv.contains("@(negedge tick);\n        clear = 1'b0;"));
    assert_eq!(sv.matches("clear = ").count(), 2);

    top.falling_edge_clock_ports.insert(clock);
    let sv = emit_testbench(&top, &[vec![0], vec![1]]);
    assert!(sv.contains("initial tick = 1'b1;"));
    assert!(sv.contains("@(posedge tick);\n        clear = 1'b0;"));
    assert!(sv.contains("@(negedge tick);\n        @(posedge tick);\n        $display"));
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

#[test]
#[ignore = "requires Icarus Verilog and vvp"]
fn casez_if_projection_matches_all_four_state_vectors() {
    let args = [
        "--seed",
        "0",
        "--min-inputs",
        "2",
        "--max-inputs",
        "2",
        "--min-outputs",
        "2",
        "--max-outputs",
        "2",
        "--min-width",
        "4",
        "--max-width",
        "4",
        "--max-depth",
        "4",
        "--flop-prob",
        "0",
        "--case-mux-prob",
        "0",
        "--casez-mux-prob",
        "1",
    ];
    let mut rtl = String::new();
    for (name, probability) in [("casez_statement", "0"), ("casez_projection", "1")] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_anvil"))
            .args(args)
            .args(["--casez-mux-if-emit-prob", probability])
            .output()
            .expect("run ANVIL");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let source = String::from_utf8(output.stdout).expect("UTF-8 SystemVerilog");
        assert!(source.contains("module mod_0_0000 ("));
        rtl.push_str(&source.replacen("module mod_0_0000 (", &format!("module {name} ("), 1));
    }
    let dir = scratch("casez-if-four-state");
    std::fs::write(dir.join("dut.sv"), rtl).expect("write both generated DUTs");
    std::fs::write(
        dir.join("tb.sv"),
        include_str!("fixtures/casez_if_four_state.sv"),
    )
    .expect("write the four-state testbench");
    let trace = run_iverilog(&dir).expect("Icarus must compile and run the paired DUTs");
    assert!(trace.contains("65536 four-state vectors match"), "{trace}");
}

#[test]
#[ignore = "requires Icarus Verilog and vvp"]
fn mux_if_projection_matches_all_four_state_values() {
    let args = [
        "--seed",
        "1",
        "--flop-prob",
        "0",
        "--constant-prob",
        "0",
        "--comb-mux-prob",
        "1",
        "--comb-mux-encoding-prob",
        "1",
        "--min-inputs",
        "3",
        "--max-inputs",
        "3",
        "--min-outputs",
        "1",
        "--max-outputs",
        "1",
        "--min-width",
        "4",
        "--max-width",
        "4",
        "--max-depth",
        "1",
        "--min-mux-arms",
        "2",
        "--max-mux-arms",
        "2",
    ];
    let mut rtl = String::new();
    for (name, probability) in [("plain_mux", "0"), ("procedural_mux", "1")] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_anvil"))
            .args(args)
            .args(["--mux-if-emit-prob", probability])
            .output()
            .expect("run ANVIL");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let source = String::from_utf8(output.stdout).expect("UTF-8 SystemVerilog");
        assert!(source.contains("module mod_1_0000 ("));
        assert_eq!(source.contains("mux_0__cv"), probability == "1", "{source}");
        rtl.push_str(&source.replacen("module mod_1_0000 (", &format!("module {name} ("), 1));
    }
    let dir = scratch("mux-if-four-state");
    std::fs::write(dir.join("dut.sv"), rtl).expect("write both generated DUTs");
    std::fs::write(
        dir.join("tb.sv"),
        include_str!("fixtures/mux_if_four_state.sv"),
    )
    .expect("write the four-state testbench");
    let trace = run_iverilog(&dir).expect("Icarus must compile and run the paired DUTs");
    assert!(trace.contains("four selector values match"), "{trace}");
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

const COUNTER_DUT: &str = "\
module top (
    input  logic clk,
    input  logic rst_n,
    output logic [3:0] o_0
);
    always_ff @(posedge clk or negedge rst_n)
        if (!rst_n) o_0 <= 4'h0;
        else o_0 <= o_0 + 4'h1;
endmodule
";

/// With no data input to drive, each vector is still a cycle, so flops move and get compared.
#[test]
fn a_design_with_no_data_inputs_still_runs() {
    if let Some(rows) = first_two_rows("counter", COUNTER_DUT) {
        assert_ne!(rows.0, rows.1, "a counter should move between samples");
    }
    let clock = ["clk", "rst_n"].map(|name| DutPort {
        name: name.to_string(),
        width: 1,
        is_input: true,
    });
    let output = DutPort {
        name: "o_0".to_string(),
        width: 4,
        is_input: false,
    };
    let clocked: Vec<DutPort> = clock.iter().cloned().chain([output.clone()]).collect();
    let free_running = emit_testbench_for_ports("top", &clocked, 6);
    assert_eq!(
        free_running.matches("$display").count(),
        6,
        "{free_running}"
    );
    assert_eq!(free_running.matches("@(negedge clk)").count(), 1 + 2 * 6);
    let combinational = emit_testbench_for_ports("top", &[output], 6);
    assert_eq!(
        combinational.matches("$display").count(),
        6,
        "{combinational}"
    );
    assert_eq!(baked_input_vectors(0, 0, 6), vec![Vec::<u128>::new(); 6]);
}

/// Both simulators compare such a design, on a design that really moves.
#[test]
#[ignore]
fn both_simulators_compare_a_design_with_no_data_inputs() {
    if !tools_present() {
        eprintln!("both_simulators_compare_a_design_with_no_data_inputs: a simulator is missing");
        return;
    }
    let dir = scratch("counter-agree");
    let report = run_agreement(&dir, "top", COUNTER_DUT, 16);
    let _ = std::fs::remove_dir_all(&dir);
    assert!(report.ran && report.success, "{report:?}");
    assert_eq!(report.n_samples, 16, "{report:?}");
}

const WIDE_DUT: &str = "\
module top (
    input  logic [159:0] i_0,
    output logic [31:0] o_0
);
    assign o_0 = i_0[159:128];
endmodule
";

/// A port wider than a stimulus value is driven above bit 127, on a real simulator.
#[test]
fn a_wide_port_is_really_driven() {
    if let Some(rows) = first_two_rows("wide", WIDE_DUT) {
        assert_eq!(rows, ("00000000".to_string(), "ffffffff".to_string()));
    }
}

/// `(name, width, how many times each bit was [0, 1])` for every data input in a testbench.
fn bits_of_each_input(tb: &str) -> Vec<(String, u32, Vec<[u32; 2]>)> {
    let mut inputs: Vec<(String, u32, Vec<[u32; 2]>)> = Vec::new();
    for line in tb.lines() {
        let Some(rest) = line.trim().strip_prefix("reg [") else {
            continue;
        };
        let (top, name) = rest.split_once(":0] ").unwrap();
        let name = name.trim_end_matches(';').to_string();
        let width = top.parse::<u32>().unwrap() + 1;
        inputs.push((name, width, vec![[0; 2]; width as usize]));
    }
    for line in tb.lines() {
        let Some((name, value)) = line.trim().trim_end_matches(';').split_once(" = ") else {
            continue;
        };
        let Some((name, width, seen)) = inputs
            .iter_mut()
            .map(|(n, w, s)| (n.as_str(), *w, s))
            .find(|(n, _, _)| *n == name)
        else {
            continue;
        };
        let (declared, digits) = value.split_once("'h").unwrap();
        assert_eq!(declared.parse::<u32>().unwrap(), width, "{name}: {value}");
        assert_eq!(digits.len(), width.div_ceil(4) as usize, "{name}: {value}");
        let nibbles: Vec<u8> = digits
            .bytes()
            .rev()
            .map(|d| (d as char).to_digit(16).unwrap() as u8)
            .collect();
        for bit in 0..width.div_ceil(4) * 4 {
            let one = (nibbles[(bit / 4) as usize] >> (bit % 4)) & 1;
            if bit < width {
                seen[bit as usize][one as usize] += 1;
            } else {
                assert_eq!(one, 0, "{name}: a bit above the port is set in {value}");
            }
        }
    }
    inputs
}

/// Every bit of a wide port moves, whichever writer made the testbench. Both values at
/// least 8 times each out of 64, since the all-zeros and all-ones vectors alone would give
/// every bit both values once, however little the random vectors reach it.
fn assert_every_bit_moves(tb: &str, floor_ports: usize, floor_bits: usize) {
    let inputs = bits_of_each_input(tb);
    let wide: Vec<_> = inputs.iter().filter(|(_, w, _)| *w > 128).collect();
    assert!(
        wide.len() >= floor_ports,
        "only {} wide ports were read",
        wide.len()
    );
    let bits: usize = wide.iter().map(|(_, _, seen)| seen.len()).sum();
    assert!(bits >= floor_bits, "only {bits} bits were read");
    for (name, _, seen) in &wide {
        for (bit, counts) in seen.iter().enumerate() {
            assert!(
                counts.iter().all(|n| *n >= 8),
                "{name}[{bit}] only took [zeros, ones] {counts:?}"
            );
        }
    }
}

fn wide_ports(sequential: bool) -> Vec<DutPort> {
    let control = ["clk", "rst_n"]
        .iter()
        .filter(|_| sequential)
        .map(|name| DutPort {
            name: name.to_string(),
            width: 1,
            is_input: true,
        });
    let data = [129, 130, 131, 132, 133, 160, 300]
        .iter()
        .enumerate()
        .map(|(i, width)| DutPort {
            name: format!("i_{i}"),
            width: *width,
            is_input: true,
        });
    let output = std::iter::once(DutPort {
        name: "o_0".into(),
        width: 1,
        is_input: false,
    });
    control.chain(data).chain(output).collect()
}

/// The testbench from a design's text, in the shape with a clock and the one without.
#[test]
fn every_bit_of_a_wide_port_is_driven_with_a_clock() {
    let tb = emit_testbench_for_ports("top", &wide_ports(true), 64);
    assert!(
        tb.contains("always #5 clk = ~clk;"),
        "not the clocked shape"
    );
    assert_every_bit_moves(&tb, 7, 1000);
}

#[test]
fn every_bit_of_a_wide_port_is_driven_without_a_clock() {
    let tb = emit_testbench_for_ports("top", &wide_ports(false), 64);
    assert!(!tb.contains("always #5 clk"), "not the combinational shape");
    assert_every_bit_moves(&tb, 7, 1000);
}

/// The testbench from the IR, the other writer, in both shapes.
fn every_bit_from_the_ir(sequential: bool) {
    let mut read = 0;
    for seed in 0..16 {
        let cfg = Config {
            seed,
            min_width: 150,
            max_width: 300,
            flop_prob: if sequential { 1.0 } else { 0.0 },
            ..Config::default()
        };
        let top = Generator::new(cfg).generate_module();
        if !top.inputs.iter().any(|p| p.width > 128) || is_sequential(&top) != sequential {
            continue;
        }
        let vectors = baked_input_vectors(0, top.inputs.len(), 64);
        assert_every_bit_moves(&emit_testbench(&top, &vectors), 1, 129);
        read += 1;
    }
    assert!(
        read >= 2,
        "only {read} modules had a wide input in this shape"
    );
}

#[test]
fn every_bit_of_a_wide_port_is_driven_from_the_ir_with_a_clock() {
    every_bit_from_the_ir(true);
}

#[test]
fn every_bit_of_a_wide_port_is_driven_from_the_ir_without_a_clock() {
    every_bit_from_the_ir(false);
}

/// No existing testbench moves, and a wide port's low bits are what they always were.
#[test]
fn a_port_up_to_128_bits_keeps_its_stimulus() {
    let values = [
        0,
        1,
        2,
        0xabc,
        u128::MAX,
        u128::MAX - 1,
        1 << 127,
        0x1234_5678_9abc_def0,
    ];
    let mut read = 0;
    for v in values {
        for width in 1..=128 {
            assert_eq!(fmt_stimulus(v, width), fmt_sv_hex(v, width));
            read += 1;
        }
        let wide = fmt_stimulus(v, 300);
        let low = fmt_sv_hex(v, 128);
        assert_eq!(&wide[wide.len() - 32..], low.split_once("'h").unwrap().1);
    }
    assert_eq!(read, 1024);
}

/// The canonical vectors mean the same on a wide port as on any other.
#[test]
fn the_canonical_vectors_keep_their_meaning_on_a_wide_port() {
    let hex = |digits: usize, digit: char| digit.to_string().repeat(digits);
    assert_eq!(fmt_stimulus(0, 160), format!("160'h{}", hex(40, '0')));
    assert_eq!(
        fmt_stimulus(u128::MAX, 160),
        format!("160'h{}", hex(40, 'f'))
    );
    assert_eq!(
        fmt_stimulus(u128::MAX, 130),
        format!("130'h3{}", hex(32, 'f'))
    );
    assert_eq!(fmt_stimulus(1, 160), format!("160'h{}1", hex(39, '0')));
    // A value's extra bits are its own, so a run is reproducible.
    assert_eq!(fmt_stimulus(0xabc, 300), fmt_stimulus(0xabc, 300));
    let above = |v: u128| {
        let text = fmt_stimulus(v, 300);
        text[..text.len() - 32].to_string()
    };
    assert_ne!(above(0xabc), above(0xabd));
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
