//! A simulator that fails is a finding, and a simulator that is absent is a skip.
//!
//! `run_agreement` used to read both as `ran: false`, so a segfault on legal RTL looked
//! like a tool that was never installed. These put stub simulators first on `PATH`, so
//! a real crash and a real hang happen on any host, with no simulator installed.
#![cfg(unix)]

use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

/// One stub per binary. `$STUB` picks how each one misbehaves. A shell's own `kill`
/// ends it with a real signal, so what the harness reads is what a crash looks like.
const IVERILOG: &str = r#"#!/bin/sh
[ "$1" = "-V" ] && { echo "Icarus stub"; exit 0; }
[ "$1" = "--version" ] && { echo "iverilog: illegal option -- -" >&2; exit 1; }
case "$STUB" in
  iverilog-reject) echo "dut.sv:1: syntax error" >&2; exit 1 ;;
  iverilog-internal) echo "dut.sv:1: internal error: NetProc::nex_input not implemented" >&2; exit 0 ;;
esac
while [ $# -gt 0 ]; do
  if [ "$1" = "-o" ]; then shift; : > "$1"; fi
  shift
done
exit 0
"#;

const VVP: &str = r#"#!/bin/sh
case "$STUB" in
  vvp-segv) kill -SEGV $$ ;;
  vvp-term) kill -TERM $$ ;;
  vvp-hang) exec /bin/sleep 60 ;;
esac
echo "0a"
echo "0b"
exit 0
"#;

const VERILATOR: &str = r#"#!/bin/sh
[ "$1" = "--version" ] && { echo "Verilator stub"; exit 0; }
case "$STUB" in
  verilator-internal) echo "%Error: Internal Error: x.sv:1:1: ../V3Cfg.cpp:226: stub" >&2; exit 1 ;;
esac
while [ $# -gt 0 ]; do
  if [ "$1" = "--Mdir" ]; then shift; dir="$1"; fi
  shift
done
/bin/mkdir -p "$dir"
if [ "$STUB" = "model-segv" ]; then
  printf '#!/bin/sh\nkill -SEGV $$\n' > "$dir/Vtb"
elif [ "$STUB" = "disagree" ]; then
  printf '#!/bin/sh\necho 0a\necho 0c\n' > "$dir/Vtb"
else
  printf '#!/bin/sh\necho 0a\necho 0b\n' > "$dir/Vtb"
fi
/bin/chmod +x "$dir/Vtb"
exit 0
"#;

fn write_stub(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    std::fs::write(&path, body).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

/// A one-seed hunt through the MCP tool, which takes an empty tool list, so the sweep
/// reaches the check with nothing else to run.
fn hunt(stub: &str) -> serde_json::Value {
    hunt_with(stub, true)
}

/// `with_vvp` false leaves the stub directory as the whole `PATH`, so `vvp` really is
/// missing even on a host that has one, while `iverilog` answers the presence probe.
fn hunt_with(stub: &str, with_vvp: bool) -> serde_json::Value {
    // One directory per call: two tests can use one stub, and they run in parallel.
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let call = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "simulator-faults-{stub}-{}-{call}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    write_stub(&dir, "iverilog", IVERILOG);
    write_stub(&dir, "verilator", VERILATOR);
    let path = if with_vvp {
        write_stub(&dir, "vvp", VVP);
        format!("{}:/usr/bin:/bin", dir.display())
    } else {
        dir.display().to_string()
    };
    let mut server = Command::new(env!("CARGO_BIN_EXE_anvil-mcp"))
        .env("PATH", &path)
        .env("STUB", stub)
        .env("ANVIL_TOOL_DEADLINE_SECS", "2")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = server.stdin.take().unwrap();
    writeln!(
        stdin,
        "{}",
        serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })
    )
    .unwrap();
    writeln!(
        stdin,
        "{}",
        serde_json::json!({
            "jsonrpc": "2.0", "id": 2, "method": "tools/call",
            "params": { "name": "hunt", "arguments": {
                "seed": 1, "seeds": 1, "tools": [], "minimize": false, "diff_sim": true
            } }
        })
    )
    .unwrap();
    drop(stdin);
    let output = server.wait_with_output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let reply = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|message| message["id"] == 2)
        .expect("the server answered the hunt call");
    let text = reply["result"]["content"][0]["text"]
        .as_str()
        .expect("the hunt call returned a report");
    serde_json::from_str(text).expect("the report is JSON")
}

/// The stub failed on the design, so it is a finding named for the step that failed.
fn assert_fault(stub: &str, tool: &str, detection: &str) {
    let report = hunt(stub);
    let summary = &report["summary"];
    assert_eq!(summary["n_failures"], 1, "{stub}: {report}");
    assert_eq!(summary["n_clean"], 0, "{stub}: {report}");
    assert_eq!(summary["diff_sim"]["n_faulted"], 1, "{stub}: {report}");
    assert_eq!(summary["diff_sim"]["n_ran"], 0, "{stub}: {report}");
    assert_eq!(summary["diff_sim"]["n_not_run"], 0, "{stub}: {report}");
    let failure = &report["failures"][0];
    assert_eq!(failure["failing_tool"], tool, "{stub}: {report}");
    assert_eq!(failure["detection"], detection, "{stub}: {report}");
    assert!(
        failure["first_error"]
            .as_str()
            .is_some_and(|e| !e.is_empty()),
        "{stub}: no first_error: {report}"
    );
    assert_eq!(
        failure["diff_sim"]["fault"]["tool"], tool,
        "{stub}: {report}"
    );
    assert_eq!(report["verdicts"][0]["ok"], false, "{stub}: {report}");
}

#[test]
fn a_compile_refusal_is_a_reject() {
    assert_fault("iverilog-reject", "iverilog-compile", "reject");
}

/// A fault names the version, read with the flag each tool really takes. Icarus only
/// takes `-V`, and it reported its refusal of `--version` as its version.
#[test]
fn a_fault_names_the_version_it_happened_on() {
    let report = hunt("iverilog-reject");
    let fault = &report["failures"][0]["diff_sim"]["fault"];
    assert_eq!(fault["version"], "Icarus stub", "{report}");
    let report = hunt("verilator-internal");
    let fault = &report["failures"][0]["diff_sim"]["fault"];
    assert_eq!(fault["version"], "Verilator stub", "{report}");
}

/// Icarus prints this and exits 0, so the exit status alone would read it as clean.
#[test]
fn an_internal_error_with_a_clean_exit_is_a_crash() {
    assert_fault("iverilog-internal", "iverilog-compile", "crash");
}

#[test]
fn a_segfault_in_vvp_is_a_crash() {
    assert_fault("vvp-segv", "vvp", "crash");
}

#[test]
fn a_stop_from_outside_is_interrupted() {
    assert_fault("vvp-term", "vvp", "interrupted");
}

#[test]
fn a_hang_is_a_timeout() {
    assert_fault("vvp-hang", "vvp", "timeout");
}

#[test]
fn a_verilator_internal_error_is_a_crash() {
    assert_fault("verilator-internal", "verilator", "crash");
}

/// `--binary` compiles a model that the lint gate never runs, so this is where a
/// failure the other checks cannot see would show up.
#[test]
fn a_compiled_model_that_dies_is_a_crash() {
    assert_fault("model-segv", "verilator-model", "crash");
}

/// With every stub well behaved the comparison runs, so the rows above are about the
/// faults and not about the stubs.
#[test]
fn well_behaved_stubs_agree() {
    let report = hunt("none");
    let summary = &report["summary"];
    assert_eq!(summary["n_clean"], 1, "{report}");
    assert_eq!(summary["diff_sim"]["n_ran"], 1, "{report}");
    assert_eq!(summary["diff_sim"]["n_faulted"], 0, "{report}");
    assert!(
        report["verdicts"][0]["diff_sim"].get("fault").is_none(),
        "{report}"
    );
}

/// A real disagreement stays what it was, and is not read as a fault.
#[test]
fn a_disagreement_is_still_a_mismatch() {
    let report = hunt("disagree");
    let failure = &report["failures"][0];
    assert_eq!(failure["detection"], "cross_sim_mismatch", "{report}");
    assert_eq!(failure["failing_tool"], "diff-sim", "{report}");
    assert_eq!(report["summary"]["diff_sim"]["n_faulted"], 0, "{report}");
    assert_eq!(report["summary"]["diff_sim"]["n_ran"], 1, "{report}");
}

/// A simulator that cannot start says nothing about the design, so it is a skip and
/// not a finding. It is the case the rows above must not swallow.
#[test]
fn a_simulator_that_cannot_start_is_a_skip() {
    let report = hunt_with("no-vvp", false);
    let summary = &report["summary"];
    assert_eq!(summary["n_failures"], 0, "{report}");
    assert_eq!(summary["n_clean"], 1, "{report}");
    assert_eq!(summary["diff_sim"]["n_not_run"], 1, "{report}");
    assert_eq!(summary["diff_sim"]["n_faulted"], 0, "{report}");
    let reason = report["verdicts"][0]["diff_sim"]["skip_reason"]
        .as_str()
        .unwrap();
    assert!(reason.contains("vvp could not start"), "{reason}");
}
