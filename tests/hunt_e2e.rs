//! BUG-HUNT-ORCHESTRATION.2e — the real-tool end-to-end gate for the turnkey
//! `anvil hunt` bug-hunt loop, plus the reproducer-recipe fidelity proof.
//!
//! `#[ignore]`-gated and tool-gated, exactly like `tests/diff_sim.rs`: the
//! portable `cargo test` stays green on a tool-less host, while a run with the
//! real downstream tools installed (`cargo test --test hunt_e2e -- --ignored`)
//! exercises the whole `anvil hunt` CLI → `hunt::run` → `downstream::validate`
//! → real-Verilator path.
//!
//! ## Why there is no "manufactured ANVIL failure" here
//!
//! ANVIL output is **valid by construction**, so there is no by-construction way
//! to make a real downstream tool *reject* it: a genuine rejection would be an
//! actual downstream-tool bug — the very thing this loop exists to *surface* —
//! not a fixture we can fabricate (fabricating one would mean emitting illegal
//! RTL, which the project forbids). So this gate proves the two things that
//! *are* provable end-to-end with the real toolchain:
//!
//! 1. **the whole loop runs clean** against real Verilator — `n_failures == 0`,
//!    the expected steady state — end to end through the real `anvil hunt`
//!    binary, with the sweep really sweeping (distinct content-addressed
//!    `run_id`s per seed); and
//! 2. **the reproducer recipe is byte-identical-faithful**: `anvil --seed S
//!    --config <dumped knobs>` regenerates exactly the artifact `anvil --seed S`
//!    produced, and the real tool accepts it — i.e. a finding's `repro.sh`
//!    (regenerate from `(seed, knobs.json)` → re-run the tool) reproduces the
//!    artifact one-command.
//!
//! The reproducer **bundle directory format** itself (every file present, the
//! `repro.sh` sandbox-path substitution, the minimized-vs-original choice) is
//! proven cargo-portably by `write_bundle_emits_a_self_contained_reproducer_directory`
//! in `src/hunt` (`.2b.2b`) — it needs no real tool. Together they close the
//! `BUG-HUNT-ORCHESTRATION` tree: the engine, both invocation surfaces, the
//! bundle format, and the real-tool loop + reproducer recipe are all proven.

use std::path::PathBuf;
use std::process::Command;

/// Cheap presence probe: the binary spawns at all (`--version` may exit
/// non-zero, but a spawn failure means the tool is absent). Mirrors the spirit
/// of `diff_sim::tools_present`.
fn tool_present(bin: &str) -> bool {
    Command::new(bin).arg("--version").output().is_ok()
}

/// The freshly-built `anvil` binary under test (Cargo sets this for integration
/// tests), so the e2e gate drives the real CLI, not a library re-entry.
fn anvil() -> &'static str {
    env!("CARGO_BIN_EXE_anvil")
}

fn work_dir(tag: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create e2e work dir");
    dir
}

#[cfg(unix)]
#[test]
fn hunt_findings_use_checkout_relative_paths() {
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    let work = work_dir(&format!("checkout-relative-hunt-{}", std::process::id()));
    let bin = work.join("bin");
    std::fs::create_dir(&bin).unwrap();
    for (name, body) in [
        (
            "verilator",
            "for last do :; done\n[ -r \"$last\" ] || exit 59\n\
             printf '%%Warning-WIDTH: %s:1: fixture rejected input\\n' \"$last\" >&2\nexit 1\n",
        ),
        ("iverilog", "for last do :; done\n[ -r \"$last\" ]\n"),
        ("yosys", "[ \"$1\" = '-p' ] || exit 59\nexit 1\n"),
    ] {
        let path = bin.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{body}")).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let old_path = std::env::var_os("PATH").unwrap_or_default();
    let path =
        std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&old_path))).unwrap();
    let checkout = work.join("checkout \"before\"");
    let nested = Path::new("nested \"cwd\"");
    std::fs::create_dir_all(checkout.join(nested)).unwrap();
    std::fs::write(
        checkout.join("Cargo.toml"),
        "# Isolated project-root marker\n",
    )
    .unwrap();

    let hunt = |checkout: &Path, nested_run: bool| {
        let tools = if nested_run {
            "yosys,iverilog"
        } else {
            "verilator,iverilog"
        };
        let mut cmd = Command::new(anvil());
        cmd.env("PATH", &path)
            .env_remove(anvil::paths::SANDBOX_ROOT_ENV)
            .current_dir(checkout)
            .args([
                "hunt",
                "--seed",
                "5",
                "--seeds",
                "1",
                "--no-minimize",
                "--divergence",
                "--tools",
                tools,
                "--out",
            ])
            .arg(checkout.join("bundles"));
        if nested_run {
            cmd.current_dir(checkout.join(nested))
                .env(anvil::paths::SANDBOX_ROOT_ENV, "work");
        }
        let output = cmd.output().expect("run hunt");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let report: anvil::hunt::HuntReport = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report.failures.len(), 1);
        let finding = &report.failures[0];
        assert_eq!(finding.detection, "acceptance_divergence");
        let divergence = finding.divergence.as_ref().unwrap();
        let sandbox_parent = if nested_run {
            nested.join("work")
        } else {
            PathBuf::from(".cache/anvil-sandbox")
        };
        assert_eq!(
            Path::new(&divergence.sandbox).parent(),
            Some(sandbox_parent.as_path())
        );
        let sv = Path::new(&divergence.sandbox).join(format!("{}.sv", divergence.top));
        if nested_run {
            let script = &finding.failing_argv[2];
            let quoted = anvil::downstream::escape_for_double_quotes(&sv);
            assert!(
                script.starts_with(&format!("read_verilog -sv \"{quoted}\";")),
                "{script}"
            );
        } else {
            assert_eq!(Path::new(finding.failing_argv.last().unwrap()), sv);
            let error = finding.first_error.as_ref().unwrap();
            assert!(error.contains(sv.to_str().unwrap()), "{error}");
            assert!(divergence
                .verdicts
                .iter()
                .any(|decision| decision.first_message.as_ref() == Some(error)));
        }
        let bundle = finding.bundle.as_ref().unwrap();
        assert_eq!(
            Path::new(&bundle.path),
            Path::new("bundles").join(&finding.run_id)
        );
        let dir = checkout.join(&bundle.path);
        let raw_bundle = std::fs::read(dir.join("hunt-verdict.json")).unwrap();
        let saved: anvil::hunt::HuntFailure = serde_json::from_slice(&raw_bundle).unwrap();
        assert_eq!(saved.failing_argv, finding.failing_argv);
        assert_eq!(saved.divergence.unwrap().sandbox, divergence.sandbox);
        let json_path = serde_json::to_string(checkout.to_str().unwrap()).unwrap();
        let checkout_prefix = &json_path[1..json_path.len() - 1];
        for bytes in [&output.stdout, &raw_bundle] {
            let text = String::from_utf8_lossy(bytes);
            assert!(!text.contains(checkout_prefix), "{text}");
        }
        std::fs::read(dir.join("repro.sv")).unwrap()
    };

    let original = hunt(&checkout, false);
    let moved = work.join("checkout after");
    std::fs::rename(checkout, &moved).unwrap();
    assert_eq!(hunt(&moved, false), original);
    assert_eq!(hunt(&moved, true), original);
    std::fs::remove_dir_all(work).unwrap();
}

/// The real `anvil hunt` CLI runs the loop end-to-end against real Verilator and
/// returns a clean sweep (`n_failures == 0`) — valid-by-construction RTL is
/// downstream-clean, so a finding here would be a candidate **downstream-tool**
/// bug, not an ANVIL bug. Also proves the sweep really swept (one distinct
/// content-addressed `run_id` per seed).
#[test]
#[ignore]
fn hunt_cli_clean_sweep_against_real_verilator() {
    if !tool_present("verilator") {
        eprintln!(
            "hunt_cli_clean_sweep_against_real_verilator: verilator not on $PATH \
             (skipping; rerun with it installed for the real-tool hunt gate)"
        );
        return;
    }
    let out = Command::new(anvil())
        .args([
            "hunt",
            "--seed",
            "1",
            "--seeds",
            "3",
            "--tools",
            "verilator",
        ])
        .output()
        .expect("run anvil hunt");
    assert!(
        out.status.success(),
        "anvil hunt exited non-zero:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let report: anvil::hunt::HuntReport =
        serde_json::from_slice(&out.stdout).expect("anvil hunt must print a HuntReport JSON");

    assert_eq!(report.lane, "dut");
    assert_eq!(report.base_seed, 1);
    assert_eq!(report.seeds, 3);
    assert_eq!(report.verdicts.len(), 3);
    // Valid-by-construction ⇒ a clean sweep is the expected steady state.
    assert_eq!(
        report.summary.n_failures, 0,
        "ANVIL output should be downstream-clean; a failure here is a candidate \
         downstream-tool bug. failures={:?}",
        report.failures
    );
    assert_eq!(report.summary.n_clean, 3);
    // The sweep really swept: a distinct content address per seed.
    let ids: std::collections::BTreeSet<&str> =
        report.verdicts.iter().map(|v| v.run_id.as_str()).collect();
    assert_eq!(ids.len(), 3, "each seed must content-address distinctly");
    eprintln!("hunt_cli_clean_sweep_against_real_verilator: clean 3-seed sweep, run_ids={ids:?}");
}

/// A finding's recipe regenerates the text that was tested, at every target. It did
/// not: the shared path ignored `sv_version`, so at 2023 the CLI wrote 15 `union soft`
/// overlays into a file hunt had never seen. This needs no downstream tool.
#[test]
fn the_recipe_regenerates_the_text_hunt_tested_at_every_target() {
    let dir = work_dir("recipe-targets");
    let cases: [(&str, &[&str], bool); 4] = [
        ("default", &["--seed", "1"], false),
        ("2017", &["--seed", "1", "--sv-version", "2017"], false),
        (
            "2023-module",
            &["--seed", "1", "--profile", "sv2023-upopts"],
            true,
        ),
        (
            "2023-design",
            &[
                "--seed",
                "1",
                "--profile",
                "deep-hierarchy",
                "--sv-version",
                "2023",
                "--soft-union-slice-prob",
                "1",
            ],
            true,
        ),
    ];
    for (tag, flags, overlay) in cases {
        let dumped = Command::new(anvil())
            .args(flags)
            .arg("--dump-config")
            .output()
            .expect("dump the config");
        assert!(dumped.status.success(), "{tag}");
        let path = dir.join(format!("{tag}.json"));
        std::fs::write(&path, &dumped.stdout).unwrap();
        let cfg: anvil::Config = serde_json::from_slice(&dumped.stdout).unwrap();
        let (_kind, _top, tested) = anvil::downstream::generate_dut_artifact(&cfg).unwrap();
        let recipe = Command::new(anvil())
            .args(["--seed", "1", "--config"])
            .arg(&path)
            .output()
            .expect("run the recipe");
        assert!(recipe.status.success(), "{tag}");
        assert_eq!(
            String::from_utf8_lossy(&recipe.stdout),
            tested,
            "{tag}: the recipe wrote different text from what hunt tested"
        );
        assert_eq!(
            anvil::downstream::holds_soft_union(&tested),
            overlay,
            "{tag}: this case does not test what it says"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// At 2023 the text that reaches Verilator holds the overlay, in the matching language
/// mode, and at the default target the argv stays what it has always been.
#[test]
#[ignore]
fn validate_runs_verilator_at_the_config_target() {
    if !tool_present("verilator") {
        eprintln!(
            "validate_runs_verilator_at_the_config_target: verilator is not on $PATH (skipping)"
        );
        return;
    }
    let dumped = Command::new(anvil())
        .args(["--seed", "1", "--profile", "sv2023-upopts", "--dump-config"])
        .output()
        .unwrap();
    let cfg: anvil::Config = serde_json::from_slice(&dumped.stdout).unwrap();
    let opts = anvil::downstream::ValidateOptions {
        tools: vec![anvil::downstream::AcceptanceTool::Verilator],
        ..Default::default()
    };
    let report = anvil::downstream::validate(1, &cfg, &opts).unwrap();
    assert!(report.ok, "{:?}", report.tools);
    let argv = report.tools[0].argv.join(" ");
    assert!(argv.contains("--language 1800-2023"), "{argv}");

    let default = anvil::downstream::validate(1, &anvil::Config::default(), &opts).unwrap();
    let argv = default.tools[0].argv.join(" ");
    assert!(!argv.contains("--language"), "{argv}");
}

/// `hunt` on the 2023 preset says which tools did not run and why, and still fuzzes
/// Verilator on the overlay it exists to exercise.
#[test]
#[ignore]
fn hunt_at_2023_says_which_tools_did_not_run() {
    if !tool_present("verilator") {
        eprintln!(
            "hunt_at_2023_says_which_tools_did_not_run: verilator is not on $PATH (skipping)"
        );
        return;
    }
    let out = Command::new(anvil())
        .args([
            "hunt",
            "--seed",
            "1",
            "--seeds",
            "1",
            "--profile",
            "sv2023-upopts",
            "--tools",
            "verilator,yosys,iverilog",
            "--diff-sim",
            "--no-minimize",
        ])
        .output()
        .expect("run anvil hunt");
    assert!(out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let report: anvil::hunt::HuntReport = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report.summary.n_clean, 1, "{:?}", report.failures);
    let counts: Vec<_> = report.summary.tools_not_run.iter().collect();
    assert_eq!(
        counts,
        vec![(&"iverilog".to_string(), &1), (&"yosys".to_string(), &1)]
    );
    assert!(
        stderr.contains("yosys did not run on 1 of 1 seeds"),
        "{stderr}"
    );
    assert!(
        stderr.contains("iverilog did not run on 1 of 1 seeds"),
        "{stderr}"
    );
    let line = report.verdicts[0].diff_sim.as_ref().unwrap();
    assert!(!line.ran);
    assert!(
        line.skip_reason.contains("union soft"),
        "{}",
        line.skip_reason
    );
}

/// With both simulators there, `--diff-sim` says it ran and what it compared.
#[test]
#[ignore]
fn hunt_diff_sim_says_what_it_compared() {
    if !tool_present("verilator") || !tool_present("iverilog") {
        eprintln!("hunt_diff_sim_says_what_it_compared: a simulator is not on $PATH (skipping)");
        return;
    }
    let out = Command::new(anvil())
        .args([
            "hunt",
            "--seed",
            "1",
            "--seeds",
            "2",
            "--tools",
            "verilator",
            "--diff-sim",
            "--no-minimize",
        ])
        .output()
        .expect("run anvil hunt");
    assert!(out.status.success());
    let report: anvil::hunt::HuntReport = serde_json::from_slice(&out.stdout).unwrap();
    let summary = report.summary.diff_sim.expect("the check was asked for");
    assert_eq!(
        (summary.n_asked, summary.n_ran, summary.n_not_run),
        (2, 2, 0)
    );
    assert!(summary.compared_tokens > 0, "nothing was compared");
    for verdict in &report.verdicts {
        let line = verdict
            .diff_sim
            .as_ref()
            .expect("each seed reached the check");
        assert_eq!(line.n_samples, anvil::diff_sim::DIFF_SIM_VECTORS);
    }
    assert!(
        !String::from_utf8_lossy(&out.stderr).contains("--diff-sim did not run"),
        "a check that ran must not read as skipped"
    );
}

/// Hide `iverilog` and keep `verilator`, so the sweep reaches the check and it cannot
/// run. The report says so, and so does the terminal, since the exit stays 0.
#[cfg(unix)]
#[test]
#[ignore]
fn hunt_diff_sim_with_a_simulator_hidden_says_so() {
    if !tool_present("verilator") {
        eprintln!(
            "hunt_diff_sim_with_a_simulator_hidden_says_so: verilator is not on $PATH (skipping)"
        );
        return;
    }
    let dir = work_dir("diff-sim-hidden");
    let path = std::env::var("PATH").unwrap();
    for tool in ["verilator", "verilator_bin", "perl"] {
        if let Some(found) = std::env::split_paths(&path)
            .map(|p| p.join(tool))
            .find(|p| p.exists())
        {
            std::os::unix::fs::symlink(found, dir.join(tool)).unwrap();
        }
    }
    let out = Command::new(anvil())
        .env("PATH", &dir)
        .args([
            "hunt",
            "--seed",
            "1",
            "--seeds",
            "1",
            "--tools",
            "verilator",
            "--diff-sim",
            "--no-minimize",
        ])
        .output()
        .expect("run anvil hunt");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    let report: anvil::hunt::HuntReport = serde_json::from_slice(&out.stdout).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(out.status.success());
    assert_eq!(report.summary.n_clean, 1, "{:?}", report.failures);
    let summary = report.summary.diff_sim.expect("the check was asked for");
    assert_eq!(
        (summary.n_asked, summary.n_ran, summary.n_not_run),
        (1, 0, 1)
    );
    assert!(
        stderr.contains("--diff-sim did not run on 1 of 1"),
        "{stderr}"
    );
}

/// The reproducer **recipe** a finding's `repro.sh` runs is byte-identical-
/// faithful against the real binary + tool: `anvil --seed S --config <dumped
/// knobs>` regenerates exactly what `anvil --seed S` produced (step 1), and the
/// real tool accepts that regenerated `.sv` (step 2). This is what makes a
/// `--out` bundle genuinely one-command-reproducible.
#[test]
#[ignore]
fn hunt_reproducer_recipe_is_byte_identical_and_accepted() {
    if !tool_present("verilator") {
        eprintln!(
            "hunt_reproducer_recipe_is_byte_identical_and_accepted: verilator not on $PATH \
             (skipping)"
        );
        return;
    }
    let dir = work_dir("hunt-repro-recipe");
    let knobs = dir.join("knobs.json");

    // `repro.sh` step 1a — dump the effective knobs (what the bundle persists).
    let dumped = Command::new(anvil())
        .args(["--seed", "5", "--dump-config"])
        .output()
        .expect("anvil --dump-config");
    assert!(dumped.status.success());
    std::fs::write(&knobs, &dumped.stdout).expect("write knobs.json");

    // `repro.sh` step 1b — regenerate the RTL from (seed, knobs.json).
    let regen = Command::new(anvil())
        .args(["--seed", "5", "--config"])
        .arg(&knobs)
        .output()
        .expect("anvil --config <knobs>");
    assert!(regen.status.success());

    // It must equal the direct generation for the same seed, byte-for-byte —
    // the reproducibility contract `repro.sh` relies on.
    let direct = Command::new(anvil())
        .args(["--seed", "5"])
        .output()
        .expect("anvil --seed 5");
    assert!(direct.status.success());
    assert_eq!(
        regen.stdout, direct.stdout,
        "anvil --config <dumped knobs> must reproduce anvil --seed byte-for-byte"
    );

    // `repro.sh` step 2 — the real tool accepts the regenerated artifact.
    let sv = dir.join("repro.sv");
    std::fs::write(&sv, &regen.stdout).expect("write repro.sv");
    let lint = Command::new("verilator")
        .arg("--lint-only")
        .arg(&sv)
        .output()
        .expect("run verilator");
    assert!(
        lint.status.success(),
        "verilator must accept the regenerated repro.sv:\n{}",
        String::from_utf8_lossy(&lint.stderr)
    );
    eprintln!("hunt_reproducer_recipe_is_byte_identical_and_accepted: regen byte-identical + verilator clean");
}
