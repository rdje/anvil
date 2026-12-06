#![cfg(unix)]

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::os::unix::fs::PermissionsExt;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn post(
    addr: SocketAddr,
    id: u32,
    tool: Option<&str>,
    token: Option<&str>,
) -> BufReader<TcpStream> {
    let mut meta = json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": {},
    });
    if let Some(token) = token {
        meta["progressToken"] = json!(token);
    }
    let (method, params) = if let Some(tool) = tool {
        let mut args = json!({ "seed": 42 });
        if tool == "validate" {
            args["tools"] = json!(["verilator"]);
        }
        (
            "tools/call",
            json!({ "name": tool, "arguments": args, "_meta": meta }),
        )
    } else {
        ("tools/list", json!({ "_meta": meta }))
    };
    let body =
        json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }).to_string();
    let mut stream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    write!(stream, "POST /mcp HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nAccept: application/json, text/event-stream\r\nMCP-Protocol-Version: 2026-07-28\r\nMcp-Method: {method}\r\n").unwrap();
    if let Some(tool) = tool {
        write!(stream, "Mcp-Name: {tool}\r\n").unwrap();
    }
    write!(stream, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
    BufReader::new(stream)
}

fn response_head(stream: &mut impl BufRead, content_type: &str) -> String {
    let mut headers = String::new();
    loop {
        let mut line = String::new();
        assert_ne!(stream.read_line(&mut line).unwrap(), 0);
        if line == "\r\n" {
            break;
        }
        headers.push_str(&line);
    }
    assert!(headers.starts_with("HTTP/1.1 200 OK\r\n"), "{headers}");
    assert!(
        headers.contains(&format!("Content-Type: {content_type}\r\n")),
        "{headers}"
    );
    headers
}

fn event(stream: &mut impl BufRead) -> Value {
    loop {
        let mut line = String::new();
        assert_ne!(stream.read_line(&mut line).unwrap(), 0);
        if let Some(data) = line.strip_prefix("data: ") {
            return serde_json::from_str(data).unwrap();
        }
    }
}

fn json_response(stream: &mut impl BufRead) -> Value {
    response_head(stream, "application/json");
    let mut body = String::new();
    stream.read_to_string(&mut body).unwrap();
    serde_json::from_str(&body).unwrap()
}

#[test]
fn http_events_complete_and_stream_close_cancels_validation() {
    let root = anvil::paths::process_scratch("mcp-http-lifecycle");
    let sandbox = root.join("workspace");
    std::fs::create_dir_all(&sandbox).unwrap();
    let fixture = root.join("verilator");
    std::fs::write(
        &fixture,
        "#!/bin/sh\nprintf '%s\\n' \"$$\" > \"$0.started\"\nexec /bin/sleep 10\n",
    )
    .unwrap();
    std::fs::set_permissions(&fixture, std::fs::Permissions::from_mode(0o700)).unwrap();
    let mut path = vec![root.clone()];
    path.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_anvil-mcp"))
            .args(["--http", "127.0.0.1:0"])
            .env("ANVIL_SANDBOX_ROOT", &sandbox)
            .env_remove("ANVIL_MCP_TOKEN")
            .env("ANVIL_TOOL_DEADLINE_SECS", "20")
            .env("PATH", std::env::join_paths(path).unwrap())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut startup = BufReader::new(server.0.stderr.take().unwrap());
    let mut line = String::new();
    startup.read_line(&mut line).unwrap();
    let addr: SocketAddr = line
        .split_once("http://")
        .unwrap()
        .1
        .split_whitespace()
        .next()
        .unwrap()
        .parse()
        .unwrap();

    let mut generation = post(addr, 1, Some("generate"), Some("generate"));
    let headers = response_head(&mut generation, "text/event-stream");
    assert!(headers.contains("X-Accel-Buffering: no\r\n"));
    let progress = event(&mut generation);
    assert_eq!(progress["method"], "notifications/progress");
    assert_eq!(progress["params"]["progressToken"], "generate");
    let generated = event(&mut generation);
    assert_eq!(generated["id"], 1);
    assert_eq!(generated["result"]["resultType"], "complete");
    assert_eq!(generated["result"]["isError"], false);
    let mut trailing = String::new();
    generation.read_to_string(&mut trailing).unwrap();
    assert!(trailing.trim().is_empty());

    let mut validation = post(addr, 2, Some("validate"), Some("check"));
    response_head(&mut validation, "text/event-stream");
    let progress = event(&mut validation);
    assert_eq!(progress["method"], "notifications/progress");
    assert_eq!(progress["params"]["progressToken"], "check");
    let started = root.join("verilator.started");
    let limit = Instant::now() + Duration::from_secs(4);
    let pid = loop {
        if let Ok(pid) = std::fs::read_to_string(&started) {
            if !pid.trim().is_empty() {
                break pid;
            }
        }
        assert!(Instant::now() < limit, "validation fixture did not start");
        thread::sleep(Duration::from_millis(10));
    };
    let listing = json_response(&mut post(addr, 3, None, None));
    assert_eq!(listing["result"]["tools"].as_array().unwrap().len(), 12);
    let mut competing = post(addr, 5, Some("generate"), Some("competing"));
    response_head(&mut competing, "text/event-stream");
    let busy = event(&mut competing);
    assert_eq!(busy["id"], 5);
    assert_eq!(busy["result"]["isError"], true);
    assert!(busy["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("server busy"));
    validation.get_ref().shutdown(Shutdown::Both).unwrap();
    drop(validation);

    let limit = Instant::now() + Duration::from_secs(4);
    loop {
        let running = Command::new("kill")
            .args(["-0", pid.trim()])
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success();
        if !running && std::fs::read_dir(&sandbox).unwrap().next().is_none() {
            break;
        }
        assert!(
            Instant::now() < limit,
            "stream closure did not release validation"
        );
        thread::sleep(Duration::from_millis(25));
    }
    loop {
        let next = json_response(&mut post(addr, 4, Some("generate"), None));
        if next["result"]["isError"] == false {
            assert_eq!(next["result"], generated["result"]);
            break;
        }
        assert!(
            Instant::now() < limit,
            "stream closure did not release admission"
        );
        thread::sleep(Duration::from_millis(25));
    }
    std::fs::remove_dir_all(&root).unwrap();
}
