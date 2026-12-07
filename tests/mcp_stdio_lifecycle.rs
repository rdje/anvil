#![cfg(unix)]

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        // The validation fixture also exits on its own if an assertion fails.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn request(id: &Value, method: &str, mut params: Value, modern: bool) -> Value {
    if modern {
        params["_meta"]["io.modelcontextprotocol/protocolVersion"] = json!("2026-07-28");
        params["_meta"]["io.modelcontextprotocol/clientCapabilities"] = json!({});
    }
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
}

fn cancellation(id: &Value) -> Value {
    json!({ "jsonrpc": "2.0", "method": "notifications/cancelled", "params": { "requestId": id } })
}

#[test]
fn structural_preview_matches_cli_and_serves_exact_rtl() {
    let target = json!({
        "seed": 7, "memory_form": "async-read", "stateful_logic": true, "max_gates": 0
    });
    let root = anvil::paths::process_scratch("mcp-structural-preview");
    std::fs::create_dir_all(&root).unwrap();
    let path = root.join("request.json");
    std::fs::write(&path, target.to_string()).unwrap();
    let cli = Command::new(env!("CARGO_BIN_EXE_anvil"))
        .arg("plan-target")
        .arg(path)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&root).unwrap();
    assert!(cli.status.success(), "{:?}", cli.stderr);
    let cli: Value = serde_json::from_slice(&cli.stdout).unwrap();

    for modern in [false, true] {
        let mut server = Server(
            Command::new(env!("CARGO_BIN_EXE_anvil-mcp"))
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let mut stdin = server.0.stdin.take().unwrap();
        let mut lines = BufReader::new(server.0.stdout.take().unwrap()).lines();
        let mut exchange = |id: u64, method: &str, params: Value| {
            writeln!(stdin, "{}", request(&json!(id), method, params, modern)).unwrap();
            let reply: Value = serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
            assert_eq!(reply["id"], id);
            assert!(reply.get("error").is_none(), "{reply}");
            reply["result"].clone()
        };
        if !modern {
            let initialized = exchange(0, "initialize", json!({}));
            assert_eq!(initialized["protocolVersion"], "2024-11-05");
        }
        let listing = exchange(1, "tools/list", json!({}));
        let tool = listing["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "plan_target")
            .unwrap();
        let fields = tool["inputSchema"]["properties"].as_object().unwrap();
        assert!(fields
            .keys()
            .eq(cli["report"]["target"].as_object().unwrap().keys()));

        let preview = exchange(
            2,
            "tools/call",
            json!({ "name": "plan_target", "arguments": target }),
        );
        assert_eq!(preview["isError"], false);
        assert_eq!(preview["structuredContent"], cli["report"]);
        let uri = &preview["structuredContent"]["introspection"]["artifact"]["sv"]["uri"];

        let invalid = exchange(
            3,
            "tools/call",
            json!({ "name": "plan_target", "arguments": {
                "memory_form": "async-read", "fsm_output": "mealy"
            } }),
        );
        assert_eq!(invalid["isError"], true);
        assert!(invalid["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Choose one motif"));

        let resource = exchange(4, "resources/read", json!({ "uri": uri }));
        assert_eq!(resource["contents"][0]["uri"], *uri);
        assert_eq!(resource["contents"][0]["text"], cli["systemverilog"]);
        drop(stdin);
        assert!(server.0.wait().unwrap().success());
    }
}

#[test]
fn validation_reply_carries_bounded_failure_diagnostics_after_cleanup() {
    let root = anvil::paths::process_scratch("mcp-validation-diagnostics");
    let sandbox = root.join("workspace");
    std::fs::create_dir_all(&sandbox).unwrap();
    let long_output = format!("printf '%s' '{}' >&2\nexit 4", "é".repeat(2200));
    for (name, body) in [
        (
            "verilator",
            "printf 'stdout banner\\n'\nprintf 'Unsupported lint option\\n' >&2\nexit 2",
        ),
        ("yosys", "printf 'Unsupported synthesis option\\n'\nexit 3"),
        ("iverilog", long_output.as_str()),
        ("slang", "printf 'Validation complete\\n'"),
    ] {
        let fixture = root.join(name);
        std::fs::write(&fixture, format!("#!/bin/sh\n{body}\n")).unwrap();
        std::fs::set_permissions(&fixture, std::fs::Permissions::from_mode(0o700)).unwrap();
    }

    for modern in [false, true] {
        let validation = request(
            &json!(1),
            "tools/call",
            json!({
                "name": "validate",
                "arguments": {
                    "seed": 42, "tools": ["verilator", "yosys", "iverilog", "slang"]
                },
            }),
            modern,
        );
        let mut server = Command::new(env!("CARGO_BIN_EXE_anvil-mcp"))
            .env("ANVIL_SANDBOX_ROOT", &sandbox)
            .env("ANVIL_TOOL_DEADLINE_SECS", "3")
            .env("PATH", &root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(server.stdin.take().unwrap(), "{validation}").unwrap();
        let output = server.wait_with_output().unwrap();
        assert!(output.status.success());
        let reply: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(reply["result"]["isError"], false);
        let report: Value =
            serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        if modern {
            assert_eq!(reply["result"]["structuredContent"], report);
        }

        assert_eq!(report["ok"], false);
        assert!(report["declined"].is_null());
        let tools = report["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 4);
        assert_eq!(tools[0]["error"], "Unsupported lint option");
        assert_eq!(tools[0]["exit_code"], 2);
        assert!(tools[0]["stderr_log"].is_string());
        assert_eq!(tools[1]["error"], "Unsupported synthesis option");
        let excerpt = tools[2]["error"].as_str().unwrap();
        assert!(excerpt.starts_with('é') && excerpt.ends_with("[diagnostic truncated]"));
        assert!(excerpt.len() <= 4096);
        assert_eq!(tools[3]["success"], true);
        assert!(tools[3]["error"].is_null());
        assert!(std::fs::read_dir(&sandbox).unwrap().next().is_none());
    }
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn stdio_progress_and_cancellation_follow_the_issued_request() {
    for (modern, id, progress_token) in [
        (false, json!(7), json!(9)),
        (true, json!("validate"), json!("rtl")),
    ] {
        let root = anvil::paths::process_scratch(&format!("mcp-stdio-lifecycle-{modern}"));
        let sandbox = root.join("workspace");
        std::fs::create_dir_all(&sandbox).unwrap();
        let fixture = root.join("verilator");
        std::fs::write(
            &fixture,
            "#!/bin/sh\n/bin/sleep 5 &\nchild=$!\nprintf '%s %s\\n' \"$$\" \"$child\" > \"$0.started\"\nwait \"$child\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&fixture, std::fs::Permissions::from_mode(0o700)).unwrap();
        let mut path = vec![root.clone()];
        path.extend(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        ));
        let mut server = Server(
            Command::new(env!("CARGO_BIN_EXE_anvil-mcp"))
                .env("ANVIL_SANDBOX_ROOT", &sandbox)
                .env("ANVIL_TOOL_DEADLINE_SECS", "10")
                .env("PATH", std::env::join_paths(path).unwrap())
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        );
        let mut stdin = server.0.stdin.take().unwrap();
        let output = server.0.stdout.take().unwrap();
        let (sender, events) = mpsc::channel();
        let writer = thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let message = serde_json::from_str::<Value>(&line.unwrap()).unwrap();
                if sender.send(message).is_err() {
                    break;
                }
            }
        });
        let validation = request(
            &id,
            "tools/call",
            json!({
                "name": "validate", "arguments": { "seed": 42, "tools": ["verilator"] },
                "_meta": { "progressToken": progress_token },
            }),
            modern,
        );
        writeln!(stdin, "{validation}").unwrap();
        let first = events.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(first["method"], "notifications/progress");
        assert_eq!(first["params"]["progressToken"], progress_token);
        assert_eq!(first["params"]["progress"], 1);

        let started = root.join("verilator.started");
        let start_limit = Instant::now() + Duration::from_secs(4);
        let pids = loop {
            if let Ok(pids) = std::fs::read_to_string(&started) {
                if pids.split_whitespace().count() == 2 {
                    break pids;
                }
            }
            assert!(
                Instant::now() < start_limit,
                "validation fixture did not start"
            );
            thread::sleep(Duration::from_millis(10));
        };

        writeln!(stdin, "{}", cancellation(&json!("other-request"))).unwrap();
        for id in 20..=28 {
            let followup = request(&json!(id), "tools/list", json!({}), modern);
            writeln!(stdin, "{followup}").unwrap();
        }
        let overflow = events.recv_timeout(Duration::from_secs(3)).unwrap();
        assert_eq!(overflow["id"], 28);
        assert_eq!(overflow["error"]["code"], 1001);
        assert_eq!(
            events.recv_timeout(Duration::from_millis(150)),
            Err(mpsc::RecvTimeoutError::Timeout)
        );
        writeln!(stdin, "{}", cancellation(&id)).unwrap();
        for id in 20..28 {
            let listing = events.recv_timeout(Duration::from_secs(3)).unwrap();
            assert_eq!(listing["id"], id);
            assert_eq!(listing["result"]["tools"].as_array().unwrap().len(), 14);
        }
        let exit_limit = Instant::now() + Duration::from_secs(2);
        for pid in pids.split_whitespace() {
            while Command::new("kill")
                .args(["-0", pid])
                .stderr(Stdio::null())
                .status()
                .unwrap()
                .success()
            {
                assert!(
                    Instant::now() < exit_limit,
                    "validation PID {pid} still running"
                );
                thread::sleep(Duration::from_millis(20));
            }
        }
        assert!(std::fs::read_dir(&sandbox).unwrap().next().is_none());

        writeln!(stdin, "{}", cancellation(&id)).unwrap();
        let generate = request(
            &json!(10),
            "tools/call",
            json!({ "name": "generate", "arguments": { "seed": 42 } }),
            modern,
        );
        writeln!(stdin, "{generate}").unwrap();
        drop(stdin);
        let generated = events.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(generated["id"], 10);
        assert_eq!(generated["result"]["isError"], false);
        assert_eq!(
            events.recv_timeout(Duration::from_secs(5)),
            Err(mpsc::RecvTimeoutError::Disconnected)
        );
        assert!(server.0.wait().unwrap().success());
        writer.join().unwrap();
        std::fs::remove_dir_all(&root).unwrap();
    }
}
