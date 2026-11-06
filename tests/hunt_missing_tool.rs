//! A missing tool is an installation problem, and not a bug in that tool.
//!
//! `anvil hunt` used to file a tool that could not start as a candidate downstream
//! bug, with `detection: reject`. These run the real binary on a controlled `PATH`,
//! so a tool really is missing on any host, whatever is installed.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A one-seed-per-call directory holding only the stubs named, as the whole `PATH`.
fn path_with(stubs: &[(&str, &str)]) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "missing-tool-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    for (name, body) in stubs {
        let path = dir.join(name);
        std::fs::write(&path, body).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    dir
}

fn hunt(path: &PathBuf, args: &[&str]) -> (serde_json::Value, String) {
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new(env!("CARGO_BIN_EXE_anvil"))
        .env("PATH", path)
        .args(["hunt", "--seed", "1", "--seeds", "2", "--no-minimize"])
        .args(args)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(path);
    let stderr = String::from_utf8_lossy(&stderr).into_owned();
    assert!(status.success(), "hunt always exits 0: {stderr}");
    (
        serde_json::from_slice(&stdout).expect("a HuntReport"),
        stderr,
    )
}

const ACCEPTS: &str = "#!/bin/sh\nexit 0\n";
const REJECTS: &str = "#!/bin/sh\necho '%Error: stub refusal' >&2\nexit 1\n";

/// The only selected tool is missing, so nothing was checked and nothing was found.
#[test]
fn with_nothing_to_run_the_seed_is_declined_and_not_a_finding() {
    let (report, stderr) = hunt(&path_with(&[]), &["--tools", "verilator"]);
    let summary = &report["summary"];
    assert_eq!(summary["n_failures"], 0, "{report}");
    assert_eq!(summary["n_clean"], 0, "{report}");
    assert_eq!(summary["n_declined"], 2, "{report}");
    assert_eq!(summary["tools_not_run"]["verilator"], 2, "{report}");
    assert!(
        report["failures"].as_array().unwrap().is_empty(),
        "{report}"
    );
    let row = &report["verdicts"][0]["tools_not_run"][0];
    assert!(
        row["reason"].as_str().unwrap().contains("could not start"),
        "{report}"
    );
    assert!(
        stderr.contains("verilator did not run on 2 of 2 seeds"),
        "{stderr}"
    );
}

/// One tool answered, so the seed is clean as far as that tool goes, and says so.
#[test]
fn a_seed_is_clean_on_the_tools_that_ran_and_names_the_one_that_did_not() {
    let (report, stderr) = hunt(&path_with(&[("verilator", ACCEPTS)]), &[]);
    let summary = &report["summary"];
    assert_eq!(summary["n_clean"], 2, "{report}");
    assert_eq!(summary["n_failures"], 0, "{report}");
    assert_eq!(summary["tools_not_run"]["yosys"], 2, "{report}");
    assert!(
        summary["tools_not_run"].get("verilator").is_none(),
        "{report}"
    );
    assert!(
        stderr.contains("yosys did not run on 2 of 2 seeds"),
        "{stderr}"
    );
}

/// A tool that answered still counts, with another missing beside it.
#[test]
fn a_real_rejection_is_still_a_finding() {
    let (report, _) = hunt(&path_with(&[("verilator", REJECTS)]), &[]);
    let summary = &report["summary"];
    assert_eq!(summary["n_failures"], 2, "{report}");
    assert_eq!(
        report["failures"][0]["failing_tool"], "verilator",
        "{report}"
    );
    assert_eq!(report["failures"][0]["detection"], "reject", "{report}");
    assert_eq!(summary["tools_not_run"]["yosys"], 2, "{report}");
}

/// One tool accepting and another never starting is not two tools disagreeing.
#[test]
fn a_missing_tool_is_not_an_acceptance_divergence() {
    let (report, _) = hunt(
        &path_with(&[("verilator", ACCEPTS)]),
        &["--tools", "verilator,yosys", "--divergence"],
    );
    let summary = &report["summary"];
    assert_eq!(summary["n_clean"], 2, "{report}");
    assert_eq!(summary["n_failures"], 0, "{report}");
}

/// A clean sweep with every tool present carries nothing about this.
#[test]
fn with_every_tool_present_nothing_is_reported_missing() {
    let (report, stderr) = hunt(
        &path_with(&[("verilator", ACCEPTS), ("yosys", ACCEPTS)]),
        &[],
    );
    assert!(report["summary"].get("tools_not_run").is_none(), "{report}");
    assert!(
        report["verdicts"][0].get("tools_not_run").is_none(),
        "{report}"
    );
    assert!(!stderr.contains("did not run"), "{stderr}");
}
