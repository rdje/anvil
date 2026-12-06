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
            "#!/bin/sh\nprintf '%s\\n' \"$$\" > \"$0.started\"\nexec /bin/sleep 5\n",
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
        let pid = loop {
            if let Ok(pid) = std::fs::read_to_string(&started) {
                if !pid.trim().is_empty() {
                    break pid;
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
            assert_eq!(listing["result"]["tools"].as_array().unwrap().len(), 11);
        }
        let live = Command::new("kill")
            .args(["-0", pid.trim()])
            .stderr(Stdio::null())
            .status()
            .unwrap();
        assert!(!live.success(), "validation process still running");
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
