//! Write the files the simulator check would run on a design, and run nothing.
//!
//! ```text
//! cargo run --release --example diff_sim_bench -- <design.sv> <top> <out-dir> <vectors>
//! ```
//!
//! `<out-dir>` gets `dut.sv`, `dut_zeroed.sv` and `tb.sv`, so a script measures a design
//! under the same stimulus and the same defined start as `--diff-sim`, with no second
//! port parser or testbench of its own to fall out of step. `scripts/activity_census.py`
//! is what uses it. Exit `3` means the ports could not be read, with the reason on stderr.

use std::path::PathBuf;
use std::process::ExitCode;

use anvil::diff_sim::{emit_testbench_for_ports, read_dut_ports, zero_unreset_state};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [design, top, out, vectors] = args.as_slice() else {
        eprintln!("usage: diff_sim_bench <design.sv> <top> <out-dir> <vectors>");
        return ExitCode::from(2);
    };
    let Ok(vectors) = vectors.parse::<usize>() else {
        eprintln!("vectors must be a number: {vectors}");
        return ExitCode::from(2);
    };
    let text = match std::fs::read_to_string(design) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("could not read {design}: {e}");
            return ExitCode::from(2);
        }
    };
    let ports = match read_dut_ports(&text, top) {
        Ok(ports) => ports,
        Err(why) => {
            eprintln!("{why}");
            return ExitCode::from(3);
        }
    };
    let out = PathBuf::from(out);
    let written = std::fs::create_dir_all(&out)
        .and_then(|()| std::fs::write(out.join("dut.sv"), &text))
        .and_then(|()| std::fs::write(out.join("dut_zeroed.sv"), zero_unreset_state(&text)))
        .and_then(|()| {
            std::fs::write(
                out.join("tb.sv"),
                emit_testbench_for_ports(top, &ports, vectors),
            )
        });
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("could not write under {}: {e}", out.display());
            ExitCode::from(2)
        }
    }
}
