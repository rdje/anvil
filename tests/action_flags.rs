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
