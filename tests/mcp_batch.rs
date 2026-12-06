//! CLI and MCP must advance the same seeded generator through a DUT batch.

use anvil::mcp::McpServer;
use serde_json::{json, Value};
use std::fs;
use std::process::Command;

fn request(server: &mut McpServer, method: &str, params: Value) -> Value {
    let response = server
        .handle(&json!({
            "jsonrpc": "2.0", "id": 1, "method": method, "params": params,
        }))
        .unwrap();
    assert!(response.get("error").is_none(), "{response}");
    response["result"].clone()
}

#[test]
fn cli_and_mcp_batch_artifacts_have_identical_sv() {
    let modes: &[(&str, &[&str], &str, &str)] = &[
        ("flat", &[], "modules", "file"),
        (
            "composed-memory",
            &[
                "--memory-prob",
                "1",
                "--memory-form",
                "async-read",
                "--stateful-cone-prob",
                "1",
            ],
            "modules",
            "file",
        ),
        (
            "composed-fsm",
            &[
                "--fsm-prob",
                "1",
                "--fsm-mealy-prob",
                "1",
                "--stateful-cone-prob",
                "1",
            ],
            "modules",
            "file",
        ),
        (
            "grouped",
            &[
                "--hierarchy-depth",
                "1",
                "--num-leaf-modules",
                "2",
                "--num-child-instances",
                "2",
                "--group-design-modules",
            ],
            "designs",
            "grouped_sv_path",
        ),
    ];
    let mut server = McpServer::new();
    for (mode, flags, manifest_key, file_key) in modes.iter().copied() {
        let out = anvil::paths::process_scratch(&format!("mcp-batch-{mode}"));
        let cli = || {
            let mut command = Command::new(env!("CARGO_BIN_EXE_anvil"));
            command.args(["--seed", "42"]).args(flags);
            command
        };
        let generated = cli()
            .args(["--count", "2", "--out"])
            .arg(&out)
            .output()
            .unwrap();
        assert!(
            generated.status.success(),
            "{}",
            String::from_utf8_lossy(&generated.stderr)
        );
        let config = cli().arg("--dump-config").output().unwrap();
        assert!(
            config.status.success(),
            "{}",
            String::from_utf8_lossy(&config.stderr)
        );
        let config: Value = serde_json::from_slice(&config.stdout).unwrap();
        let manifest: Value =
            serde_json::from_slice(&fs::read(out.join("manifest.json")).unwrap()).unwrap();
        let result = request(
            &mut server,
            "tools/call",
            json!({
                "name": "generate_batch", "arguments": { "config": config, "count": 2 },
            }),
        );
        assert_eq!(result["isError"], false, "{result}");
        let artifacts = result["structuredContent"]["artifacts"].as_array().unwrap();
        let files = manifest[manifest_key].as_array().unwrap();
        assert_eq!(artifacts.len(), 2);
        assert_eq!(artifacts.len(), files.len());
        for (index, (artifact, file)) in artifacts.iter().zip(files).enumerate() {
            assert_eq!(artifact["stream_index"], index);
            let uri = &artifact["resources"]["sv"];
            let resource = request(&mut server, "resources/read", json!({ "uri": uri }));
            let sv = resource["contents"][0]["text"].as_str().unwrap();
            let expected = fs::read(out.join(file[file_key].as_str().unwrap())).unwrap();
            if mode == "composed-memory" {
                assert!(sv.contains("address_mix") && sv.contains("read_mix"));
            }
            if mode == "composed-fsm" {
                assert!(sv.contains("select_mix") && sv.contains("output_mix"));
            }
            assert!(
                sv.as_bytes() == expected,
                "{mode} batch position {index} differs"
            );
        }
        fs::remove_dir_all(out).unwrap();
    }
}

#[test]
fn constant_literal_radix_is_consistent_across_cli_config_and_mcp() {
    let cli = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_anvil"));
        command.args([
            "--seed",
            "1",
            "--flop-prob",
            "0",
            "--constant-prob",
            "0",
            "--comb-mux-prob",
            "1",
            "--comb-mux-encoding-prob",
            "1",
            "--min-inputs",
            "3",
            "--max-inputs",
            "3",
            "--min-outputs",
            "1",
            "--max-outputs",
            "1",
            "--min-width",
            "4",
            "--max-width",
            "4",
            "--max-depth",
            "1",
            "--min-mux-arms",
            "2",
            "--max-mux-arms",
            "2",
        ]);
        command
    };
    let stdout = |mut command: Command| {
        let result = command.output().expect("run ANVIL");
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        String::from_utf8(result.stdout).expect("UTF-8 ANVIL output")
    };

    let hexadecimal = stdout(cli());
    assert!(hexadecimal.contains("(4'hf) : (4'h0)"), "{hexadecimal}");
    let mut command = cli();
    command.args(["--constant-literal-radix", "binary"]);
    let binary = stdout(command);
    let expected = hexadecimal
        .replace("4'hf", "4'b1111")
        .replace("4'he", "4'b1110")
        .replace("4'h0", "4'b0")
        .replace("1'h0", "1'b0");
    assert_eq!(binary, expected);

    let mut command = cli();
    command.args(["--constant-literal-radix", "binary", "--dump-config"]);
    let config_json = stdout(command);
    let config: Value = serde_json::from_str(&config_json).unwrap();
    assert_eq!(config["constant_literal_radix"], "binary");
    let dir = anvil::paths::process_scratch("constant-literal-radix");
    fs::create_dir_all(&dir).expect("create literal-format fixture directory");
    let file = dir.join("config.json");
    fs::write(&file, config_json).unwrap();
    let mut command = Command::new(env!("CARGO_BIN_EXE_anvil"));
    command.args(["--seed", "1", "--config"]).arg(file);
    assert_eq!(stdout(command), binary);

    let mut server = McpServer::new();
    let result = request(
        &mut server,
        "tools/call",
        json!({
            "name": "generate_batch", "arguments": { "config": config, "count": 1 },
        }),
    );
    assert_eq!(result["isError"], false, "{result}");
    let uri = &result["structuredContent"]["artifacts"][0]["resources"]["sv"];
    let resource = request(&mut server, "resources/read", json!({ "uri": uri }));
    assert_eq!(resource["contents"][0]["text"], binary);
    fs::remove_dir_all(dir).unwrap();
}
