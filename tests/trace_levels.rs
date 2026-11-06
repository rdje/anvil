//! `--trace` has to mean what the guide says in the build people run
//! (`TRUST-HARDENING.1`).
//!
//! A compile-time cap on `tracing` once made `low`, `medium`, `high` and `debug`
//! byte-identical in release while they differed in a debug build, so the guide's table
//! read correctly and described nothing. These tests run in the dev profile, which that
//! cap does not touch, so the manifest test is the one that catches it coming back.

use std::process::{Command, Output};

fn anvil(args: &[&str]) -> Output {
    let output = Command::new(env!("CARGO_BIN_EXE_anvil"))
        .args(args)
        .output()
        .expect("spawn anvil");
    assert!(output.status.success(), "anvil {args:?} failed");
    output
}

fn lines(bytes: &[u8]) -> usize {
    bytes.iter().filter(|&&b| b == b'\n').count()
}

#[test]
fn the_manifest_does_not_cap_trace_levels_at_compile_time() {
    let manifest =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    let dependency = manifest
        .lines()
        .find(|line| line.starts_with("tracing =") || line.starts_with("tracing="))
        .expect("Cargo.toml declares tracing");
    assert!(
        !dependency.contains("max_level"),
        "`{dependency}` would compile trace levels out, and --trace would stop working"
    );
}

/// Each level shows more than the one below it, and none of them moves the design.
#[test]
fn each_trace_level_shows_more_and_leaves_the_output_alone() {
    let untraced = anvil(&["--seed", "1"]).stdout;
    assert!(!untraced.is_empty());
    let mut previous = 0;
    for level in ["low", "medium", "high", "debug"] {
        let traced = anvil(&["--seed", "1", "--trace", level]);
        let count = lines(&traced.stderr);
        assert!(
            count > previous,
            "--trace {level} shows {count} lines, no more than the level below's {previous}"
        );
        previous = count;
        assert_eq!(
            traced.stdout, untraced,
            "--trace {level} changed the output"
        );
    }
}

/// The guide promises the same trace bytes for the same seed and knobs.
#[test]
fn a_trace_is_the_same_bytes_every_run() {
    let first = anvil(&["--seed", "1", "--trace", "debug"]).stderr;
    let second = anvil(&["--seed", "1", "--trace", "debug"]).stderr;
    assert!(!first.is_empty());
    assert_eq!(first, second);
}
