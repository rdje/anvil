use std::io;
use std::process::{Command, Stdio};

#[test]
fn structural_preview_reports_a_missed_limit_and_replays() {
    let dir = anvil::paths::process_scratch("anvil-cli-structural-preview");
    std::fs::create_dir_all(&dir).unwrap();
    let request = dir.join("request.json");
    let config = dir.join("config.json");
    let binary = env!("CARGO_BIN_EXE_anvil");

    std::fs::write(
        &request,
        r#"{"seed":7,"memory_form":"async-read","stateful_logic":true,"max_gates":0}"#,
    )
    .unwrap();
    let preview = Command::new(binary)
        .arg("plan-target")
        .arg(&request)
        .output()
        .unwrap();
    assert!(preview.status.success(), "{:?}", preview.stderr);
    let preview: serde_json::Value = serde_json::from_slice(&preview.stdout).unwrap();
    let checks = preview["report"]["checks"].as_array().unwrap();
    assert!(checks.iter().any(|check| {
        check["property"] == "memory_form"
            && check["observed"] == "async-read"
            && check["met"] == true
    }));
    assert!(checks.iter().any(|check| {
        check["property"] == "num_gates" && check["observed"] == 3 && check["met"] == false
    }));
    let effective = &preview["report"]["introspection"]["request"];
    std::fs::write(&config, effective["knobs"].to_string()).unwrap();
    let replay = Command::new(binary)
        .arg("--config")
        .arg(&config)
        .args(["--seed", &effective["seed"].to_string()])
        .output()
        .unwrap();
    assert!(replay.status.success(), "{:?}", replay.stderr);
    assert_eq!(
        replay.stdout,
        preview["systemverilog"].as_str().unwrap().as_bytes()
    );

    std::fs::write(
        &request,
        r#"{"memory_form":"async-read","fsm_output":"mealy"}"#,
    )
    .unwrap();
    let invalid = Command::new(binary)
        .arg("plan-target")
        .arg(&request)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(invalid.status.code(), Some(1));
    assert!(invalid.stdout.is_empty());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("Choose one motif"));
}

#[test]
fn closing_stdout_before_generation_exits_cleanly() {
    for args in [
        &["--seed", "42"][..],
        &[
            "--seed",
            "42",
            "--hierarchy-depth",
            "1",
            "--num-leaf-modules",
            "1",
            "--num-child-instances",
            "1",
        ][..],
        &["--seed", "42", "--introspect"][..],
        &["--seed", "42", "--dump-config"][..],
        &["--seed", "42", "--artifact", "microdesign"][..],
        &["--seed", "42", "--artifact", "frontend"][..],
    ] {
        let open = Command::new(env!("CARGO_BIN_EXE_anvil"))
            .args(args)
            .output()
            .expect("run with a stdout reader");
        assert!(open.status.success() && !open.stdout.is_empty(), "{args:?}");

        let (reader, writer) = io::pipe().expect("create stdout pipe");
        drop(reader);
        let closed = Command::new(env!("CARGO_BIN_EXE_anvil"))
            .args(args)
            .stdout(Stdio::from(writer))
            .stderr(Stdio::piped())
            .output()
            .expect("run with the stdout reader closed");
        let diagnostic = String::from_utf8_lossy(&closed.stderr);
        assert_eq!(closed.status.code(), Some(0), "{args:?}: {diagnostic}");
        assert!(!diagnostic.contains("Broken pipe"), "{diagnostic}");
    }
}

#[test]
#[cfg(unix)]
fn a_non_pipe_stdout_error_is_reported() {
    let dir = anvil::paths::process_scratch("anvil-cli-stdout-limit");
    std::fs::create_dir_all(&dir).expect("create output directory");
    let file = std::fs::File::create(dir.join("stdout")).expect("create limited output");
    let output = Command::new("/bin/sh")
        .args([
            "-c",
            "trap '' XFSZ && ulimit -f 0 && exec \"$0\" \"$@\"",
            env!("CARGO_BIN_EXE_anvil"),
            "--seed",
            "42",
            "--dump-config",
        ])
        .stdout(Stdio::from(file))
        .stderr(Stdio::piped())
        .output()
        .expect("run with a file-size limit on stdout");
    std::fs::remove_dir_all(&dir).expect("remove test output");
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{diagnostic}");
    assert!(diagnostic.starts_with("Error: "), "{diagnostic}");
}
