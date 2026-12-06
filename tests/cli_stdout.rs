use std::io;
use std::process::{Command, Stdio};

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
