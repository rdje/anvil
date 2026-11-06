//! A check that was asked for and never ran must say so.
//!
//! `anvil hunt --diff-sim` used to print byte-identical output with a simulator on
//! `PATH` and with it hidden, so a user who asked for the check could not tell it
//! never happened. This hides every tool by giving the server an empty `PATH`, which
//! makes it hold on any host: the MCP `hunt` tool takes an empty tool list, so the
//! sweep reaches the check with nothing else to run.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn hunt_with_nothing_on_path(diff_sim: bool) -> serde_json::Value {
    let empty = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("hunt-empty-path-{}-{diff_sim}", std::process::id()));
    std::fs::create_dir_all(&empty).unwrap();
    let mut server = Command::new(env!("CARGO_BIN_EXE_anvil-mcp"))
        .env("PATH", &empty)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let call = serde_json::json!({
        "jsonrpc": "2.0", "id": 2, "method": "tools/call",
        "params": { "name": "hunt", "arguments": {
            "seed": 1, "seeds": 2, "tools": [], "minimize": false, "diff_sim": diff_sim
        } }
    });
    let mut stdin = server.stdin.take().unwrap();
    writeln!(
        stdin,
        "{}",
        serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })
    )
    .unwrap();
    writeln!(stdin, "{call}").unwrap();
    drop(stdin);
    let output = server.wait_with_output().unwrap();
    let _ = std::fs::remove_dir(&empty);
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

#[test]
fn a_requested_check_with_no_simulators_says_it_did_not_run() {
    let report = hunt_with_nothing_on_path(true);
    let summary = &report["summary"];
    assert_eq!(summary["n_clean"], 2, "the seeds are still clean: {report}");
    assert_eq!(summary["diff_sim"]["n_asked"], 2, "{report}");
    assert_eq!(summary["diff_sim"]["n_ran"], 0, "{report}");
    assert_eq!(summary["diff_sim"]["n_not_run"], 2, "{report}");
    assert_eq!(summary["diff_sim"]["compared_tokens"], 0, "{report}");
    for verdict in report["verdicts"].as_array().unwrap() {
        assert_eq!(verdict["diff_sim"]["ran"], false, "{verdict}");
        assert!(
            verdict["diff_sim"]["skip_reason"]
                .as_str()
                .unwrap()
                .contains("absent"),
            "{verdict}"
        );
    }
}

/// A sweep that did not ask for the check carries nothing about it, so a report from
/// before the field existed and one from after read the same.
#[test]
fn a_sweep_that_did_not_ask_carries_nothing_about_it() {
    let report = hunt_with_nothing_on_path(false);
    assert!(report["summary"].get("diff_sim").is_none(), "{report}");
    for verdict in report["verdicts"].as_array().unwrap() {
        assert!(verdict.get("diff_sim").is_none(), "{verdict}");
    }
}
