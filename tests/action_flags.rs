//! The GitHub Action may only pass `anvil hunt` flags that exist (`TRUST-HARDENING.17`).
//!
//! `action.yml` documented a `profile` input that the script passed as `hunt --profile`,
//! which the binary refused with exit 2. Nothing could notice, because the self-test never
//! set that input. So this reads the flags out of the script instead of listing them, and
//! a flag added there is checked the day it appears.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/anvil_hunt_action.sh");

/// Every `--flag` in the lines that build the argument list.
fn flags_the_script_passes() -> BTreeSet<String> {
    let text = std::fs::read_to_string(SCRIPT).unwrap();
    let mut flags = BTreeSet::new();
    for line in text.lines() {
        if !(line.contains("args=(") || line.contains("args+=(")) {
            continue;
        }
        for word in line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')) {
            if let Some(name) = word.strip_prefix("--") {
                if !name.is_empty() {
                    flags.insert(format!("--{name}"));
                }
            }
        }
    }
    flags
}

#[test]
fn every_flag_the_action_passes_exists_on_anvil_hunt() {
    let flags = flags_the_script_passes();
    assert!(
        flags.contains("--seed") && flags.contains("--profile"),
        "the script's flags were not read: {flags:?}"
    );
    let help = Command::new(env!("CARGO_BIN_EXE_anvil"))
        .args(["hunt", "--help"])
        .output()
        .unwrap();
    assert!(help.status.success());
    let help = String::from_utf8_lossy(&help.stdout).into_owned();
    for flag in &flags {
        assert!(
            help.contains(&format!("{flag} ")) || help.contains(&format!("{flag}\n")),
            "the Action passes {flag}, which `anvil hunt` does not accept"
        );
    }
}

/// The input reaches the binary, through the real script, with a stub standing in for
/// the binary so this needs no downstream tool.
#[cfg(unix)]
#[test]
fn the_profile_input_reaches_the_binary() {
    use std::os::unix::fs::PermissionsExt;

    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("action-flags-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let seen = dir.join("argv.txt");
    let stub = dir.join("anvil-stub");
    std::fs::write(
        &stub,
        format!(
            "#!/bin/sh\necho \"$@\" > {}\necho '{{\"summary\":{{\"n_failures\":0}}}}'\n",
            seen.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();

    let run = Command::new("bash")
        .arg(SCRIPT)
        .env("INPUT_ANVIL_BIN", &stub)
        .env("INPUT_PROFILE", "arithmetic-heavy")
        .env("INPUT_OUT", dir.join("bundles"))
        .env("GITHUB_OUTPUT", dir.join("output.txt"))
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let argv = std::fs::read_to_string(&seen).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(argv.contains("--profile arithmetic-heavy"), "argv: {argv}");
}

/// A preset name the binary does not know is a clean refusal that says what exists.
#[test]
fn an_unknown_profile_is_refused_by_name() {
    let run = Command::new(env!("CARGO_BIN_EXE_anvil"))
        .args(["hunt", "--seeds", "1", "--profile", "no-such-preset"])
        .output()
        .unwrap();
    assert!(!run.status.success());
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(stderr.contains("no-such-preset"), "{stderr}");
    assert!(stderr.contains("arithmetic-heavy"), "{stderr}");
}

/// What the real script decides from a report a stub prints, so this needs no tool.
#[cfg(unix)]
fn action_outcome(tag: &str, summary: &str, diff_sim: bool) -> (bool, String) {
    use std::os::unix::fs::PermissionsExt;

    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("action-diff-sim-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let stub = dir.join("anvil-stub");
    std::fs::write(
        &stub,
        format!("#!/bin/sh\necho '{{\"summary\":{summary}}}'\n"),
    )
    .unwrap();
    std::fs::set_permissions(&stub, std::fs::Permissions::from_mode(0o755)).unwrap();
    let run = Command::new("bash")
        .arg(SCRIPT)
        .env("INPUT_ANVIL_BIN", &stub)
        .env("INPUT_DIFF_SIM", if diff_sim { "true" } else { "false" })
        .env("INPUT_OUT", dir.join("bundles"))
        .env("GITHUB_OUTPUT", dir.join("output.txt"))
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    let _ = std::fs::remove_dir_all(&dir);
    (run.status.success(), text)
}

/// A job that asked for the check and compared nothing must not go green.
#[cfg(unix)]
#[test]
fn a_requested_check_that_ran_on_nothing_fails_the_job() {
    let (ok, text) = action_outcome(
        "none",
        r#"{"n_failures":0,"diff_sim":{"n_asked":3,"n_ran":0,"n_not_run":3}}"#,
        true,
    );
    assert!(!ok, "{text}");
    assert!(text.contains("::error::--diff-sim was requested"), "{text}");
}

/// Part of a sweep going uncompared is worth a warning, and the job's verdict stays
/// with what the rest of it found.
#[cfg(unix)]
#[test]
fn a_check_that_ran_on_some_seeds_warns() {
    let (ok, text) = action_outcome(
        "some",
        r#"{"n_failures":0,"diff_sim":{"n_asked":3,"n_ran":2,"n_not_run":1}}"#,
        true,
    );
    assert!(ok, "{text}");
    assert!(
        text.contains("::warning::--diff-sim did not run on 1 of 3"),
        "{text}"
    );
}

/// A check that ran everywhere is quiet. A sweep with every seed rejected reached the
/// check on nothing, which is not the check failing to run.
#[cfg(unix)]
#[test]
fn a_check_that_ran_or_was_never_reached_says_nothing() {
    for (tag, asked, ran) in [("all", 3, 3), ("unreached", 0, 0)] {
        let summary = format!(
            r#"{{"n_failures":0,"diff_sim":{{"n_asked":{asked},"n_ran":{ran},"n_not_run":0}}}}"#
        );
        let (ok, text) = action_outcome(tag, &summary, true);
        assert!(ok, "{text}");
        assert!(
            !text.contains("::error::") && !text.contains("::warning::"),
            "{text}"
        );
    }
}

/// A job that did not ask is not read for it, even from a report carrying the field.
#[cfg(unix)]
#[test]
fn a_job_that_did_not_ask_is_not_held_to_it() {
    let (ok, text) = action_outcome(
        "unasked",
        r#"{"n_failures":0,"diff_sim":{"n_asked":3,"n_ran":0,"n_not_run":3}}"#,
        false,
    );
    assert!(ok, "{text}");
    assert!(!text.contains("--diff-sim ran on"), "{text}");
}

/// A sweep where every seed was declined checked nothing, so it must not go green on
/// `findings=0`, which is what a runner with no tools installed would otherwise read.
#[cfg(unix)]
#[test]
fn a_sweep_that_checked_nothing_fails_the_job() {
    let (ok, text) = action_outcome(
        "nothing-checked",
        r#"{"n_seeds":3,"n_clean":0,"n_failures":0,"n_declined":3,"tools_not_run":{"verilator":3}}"#,
        false,
    );
    assert!(!ok, "{text}");
    assert!(text.contains("::error::No seed was checked"), "{text}");
    assert!(text.contains("verilator:3"), "{text}");
}

/// A sweep where one of two tools was missing still checked something, so it warns,
/// and the job's verdict stays with what the other tool found.
#[cfg(unix)]
#[test]
fn a_sweep_missing_one_tool_warns() {
    let (ok, text) = action_outcome(
        "one-missing",
        r#"{"n_seeds":3,"n_clean":3,"n_failures":0,"n_declined":0,"tools_not_run":{"yosys":3}}"#,
        false,
    );
    assert!(ok, "{text}");
    assert!(
        text.contains("::warning::Selected tools that did not run"),
        "{text}"
    );
    assert!(text.contains("yosys:3"), "{text}");
    assert!(!text.contains("::error::"), "{text}");
}

/// A clean sweep says nothing extra, and an all-findings sweep is not "nothing checked".
#[cfg(unix)]
#[test]
fn a_sweep_that_checked_something_says_nothing_extra() {
    for (tag, summary) in [
        ("clean", r#"{"n_seeds":3,"n_clean":3,"n_failures":0}"#),
        ("found", r#"{"n_seeds":3,"n_clean":0,"n_failures":3}"#),
    ] {
        let (ok, text) = action_outcome(tag, summary, false);
        assert!(ok, "{text}");
        assert!(
            !text.contains("::error::") && !text.contains("::warning::"),
            "{text}"
        );
    }
}
