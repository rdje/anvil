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
            assert!(
                sv.as_bytes() == expected,
                "{mode} batch position {index} differs"
            );
        }
        fs::remove_dir_all(out).unwrap();
    }
}
