//! Optional hand-rolled HTTP/1.1 transport for `anvil-mcp`
//! (`AGENT-MCP-EXPANSION.4b`).
//!
//! An HTTP/1.1 POST transport for the shared [`McpServer`] dispatcher.
//! `anvil-mcp --http <addr>` enables the transport. Current clients POST to
//! `/mcp`, while legacy JSON POST clients keep their response framing.
//!
//! Design (pinned in `AGENT-MCP-EXPANSION.4a`; rationale in
//! `DEVELOPMENT_NOTES.md` "Hand-rolled HTTP transport design"):
//!
//! - **Same dispatcher.** HTTP checks routing headers and picks the wire mode
//!   before calling the same tool, resource, and prompt methods as stdio.
//! - **One request per connection, `Connection: close`.** No keep-alive, no
//!   pipelining — the simplest robust framing for an RPC workload.
//! - **Bounded concurrency.** [`serve_http`] admits four connections. They share
//!   the artifact cache, audit log and a single workload slot. Read and write
//!   deadlines bound the time a client can spend transferring a request or reply.
//! - **Versioned status codes.** Legacy calls return `200` and notifications
//!   return `204`. Modern calls map routing errors to `400`, unknown methods
//!   to `404`, and accepted notifications to `202`.
//! - **Request-scoped events.** A modern workload with a progress token can
//!   receive Server-Sent Events. A closed stream cancels the request.
//! - **Loopback default.** [`resolve_http_addr`] binds a bare port on
//!   `127.0.0.1`. A non-loopback bind is refused unless a token is set
//!   ([`HttpPolicy::for_bind`]).
//! - **Small transport stack.** HTTP I/O uses `std`, and `base64` decodes
//!   encoded standard routing-header values.
//!
//! ## Who may reach this transport (decision `0133`)
//!
//! Loopback does not mean private: a web page in the user's own browser can send
//! requests to it. So a request is refused when its `Origin` is not loopback, when
//! its `Host` is not loopback on a loopback bind (DNS rebinding), and when its
//! `Content-Type` differs from JSON. Browser preflight requests are refused.
//! A client that is not a browser sends no `Origin` and is
//! unaffected. Any local process can still connect, so set a token if that matters.

use super::{
    err, protocol, McpServer, RequestClass, METHOD_NOT_FOUND, REQUEST_TIMED_OUT, SERVER_BUSY,
};
use crate::request_budget::{self, ProgressSink, RequestControl};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde_json::Value;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TrySendError};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// Maximum request body we will read — defense-in-depth against a giant
/// allocation, even though the default bind is loopback.
const MAX_BODY_BYTES: usize = 16 * 1024 * 1024;

/// Maximum bytes of request line plus headers. Without it a client that never
/// sends a newline grows one header line without limit.
const MAX_HEADER_BYTES: u64 = 64 * 1024;

/// A silent client releases its connection slot after this long.
const READ_TIMEOUT: Duration = Duration::from_secs(5);

/// Longest one whole request may take to arrive. A per-read timeout alone lets a
/// client send one byte just inside it, forever.
const REQUEST_DEADLINE: Duration = Duration::from_secs(30);
const RESPONSE_DEADLINE: Duration = Duration::from_secs(5);
const MAX_CONNECTIONS: usize = 4;
const STREAM_HEARTBEAT: Duration = Duration::from_millis(250);
const STREAM_BUFFER: usize = 4;
// Match the usual main-thread stack budget for recursive hierarchy generation.
const WORKER_STACK_BYTES: usize = 8 * 1024 * 1024;

/// The environment variable the bin reads the bearer token from. A variable rather
/// than a flag, because a process's arguments are visible to every local user.
pub const HTTP_TOKEN_ENV: &str = "ANVIL_MCP_TOKEN";

/// Who this transport will talk to, fixed when it binds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpPolicy {
    /// When set, every request must present it as a bearer token.
    token: Option<String>,
    /// The socket is loopback, so a `Host` naming anything else is DNS rebinding.
    loopback_bind: bool,
}

impl HttpPolicy {
    /// The policy for a bind address. A non-loopback bind with no token is an error
    /// and not a warning: it would hand the controlled tools, which run downstream
    /// programs, to anyone who can reach the socket.
    pub fn for_bind(addr: SocketAddr, token: Option<String>) -> Result<Self, String> {
        let token = token.filter(|t| !t.is_empty());
        let loopback_bind = addr.ip().is_loopback();
        if !loopback_bind && token.is_none() {
            return Err(format!(
                "refusing to bind the non-loopback address {addr} without a token: it would \
                 expose the controlled tools to anyone who can reach it. Set {HTTP_TOKEN_ENV}, \
                 and put TLS in front, since this transport does not encrypt the token."
            ));
        }
        Ok(Self {
            token,
            loopback_bind,
        })
    }
}

/// True when `name` is `localhost` or a loopback IP. Takes a host with no port;
/// an IPv6 address may keep its brackets.
fn is_loopback_name(name: &str) -> bool {
    let bare = name
        .strip_prefix('[')
        .and_then(|n| n.strip_suffix(']'))
        .unwrap_or(name);
    bare.eq_ignore_ascii_case("localhost")
        || bare.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// The host part of a `host[:port]` authority, keeping any IPv6 brackets.
fn authority_host(authority: &str) -> &str {
    match authority.strip_prefix('[') {
        Some(rest) => match rest.find(']') {
            Some(end) => &authority[..end + 2],
            None => authority,
        },
        None => authority.split(':').next().unwrap_or(authority),
    }
}

/// Whether a browser's `Origin` header names this machine. `null`, which sandboxed
/// frames and local files send, is not allowed: it says nothing about who is asking.
fn origin_is_allowed(origin: &str) -> bool {
    let Some(rest) = origin
        .strip_prefix("http://")
        .or_else(|| origin.strip_prefix("https://"))
    else {
        return false;
    };
    let authority = rest.split('/').next().unwrap_or(rest);
    is_loopback_name(authority_host(authority))
}

/// Whether a `Content-Type` is JSON, ignoring parameters such as a charset.
fn is_json_content_type(value: &str) -> bool {
    value
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .eq_ignore_ascii_case("application/json")
}

/// Compare a presented `Authorization` header with the token, taking the same time
/// however many leading bytes match.
fn bearer_matches(header: Option<&str>, token: &str) -> bool {
    let Some(presented) = header.and_then(|h| h.trim().strip_prefix("Bearer ")) else {
        return false;
    };
    let (a, b) = (presented.trim().as_bytes(), token.as_bytes());
    let mut difference = a.len() ^ b.len();
    for (x, y) in a.iter().zip(b.iter()) {
        difference |= usize::from(x ^ y);
    }
    difference == 0
}

/// Read one header line against what is left of the header budget. `None` means the
/// budget ran out before the line ended.
fn read_bounded_line<R: BufRead>(
    reader: &mut R,
    line: &mut String,
    budget: &mut u64,
) -> io::Result<Option<usize>> {
    if *budget == 0 {
        return Ok(None);
    }
    let before = *budget;
    let n = Read::take(&mut *reader, before).read_line(line)?;
    *budget = before - n as u64;
    if n as u64 == before && !line.ends_with('\n') {
        return Ok(None);
    }
    Ok(Some(n))
}

/// A connection whose reads stop at a whole-request deadline, however slowly the
/// bytes arrive.
struct DeadlineStream {
    stream: TcpStream,
    deadline: Instant,
}

impl Read for DeadlineStream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "request deadline passed",
            ));
        }
        self.stream.set_read_timeout(Some(left.min(READ_TIMEOUT)))?;
        self.stream.read(buf)
    }
}

/// Bound the time to send a reply starting at the first response byte. Tool
/// execution time is separate from the time a client takes to accept its reply.
struct DeadlineWriter {
    stream: TcpStream,
    deadline: Option<Instant>,
}

impl Write for DeadlineWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let deadline = self
            .deadline
            .get_or_insert_with(|| Instant::now() + RESPONSE_DEADLINE);
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "response deadline passed",
            ));
        }
        self.stream.set_write_timeout(Some(left))?;
        self.stream.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()?;
        self.deadline = None;
        Ok(())
    }
}

/// The outcome of parsing one HTTP request off a connection.
#[derive(Debug)]
enum Request {
    /// A well-formed `POST` carrying this JSON-RPC body.
    Post {
        target: String,
        body: String,
        routing: RoutingHeaders,
    },
    /// A framing error: respond with this status code + reason and close.
    Error(u16, &'static str),
    /// The client opened then closed the connection without sending a request.
    Eof,
}

#[derive(Debug, Default)]
struct RoutingHeaders {
    version: Option<String>,
    method: Option<String>,
    name: Option<String>,
    stateless: bool,
    repeated: bool,
    accepts_json: bool,
    accepts_events: bool,
}

impl RoutingHeaders {
    fn record(&mut self, field: &str, value: &str) {
        let slot = if field.eq_ignore_ascii_case("mcp-protocol-version") {
            self.stateless |= value >= protocol::STATELESS_VERSION;
            &mut self.version
        } else if field.eq_ignore_ascii_case("mcp-method") {
            self.stateless = true;
            &mut self.method
        } else if field.eq_ignore_ascii_case("mcp-name") {
            self.stateless = true;
            &mut self.name
        } else {
            if field.eq_ignore_ascii_case("accept") {
                self.record_accept(value);
            }
            return;
        };
        self.repeated |= slot.replace(value.to_string()).is_some();
    }

    fn record_accept(&mut self, value: &str) {
        for item in value.split(',') {
            let mut fields = item.split(';');
            let media_type = fields.next().unwrap_or_default().trim();
            let enabled = fields
                .filter_map(|field| field.trim().split_once('='))
                .filter(|(name, _)| name.trim().eq_ignore_ascii_case("q"))
                .all(|(_, weight)| {
                    weight
                        .trim()
                        .parse::<f32>()
                        .is_ok_and(|q| q > 0.0 && q <= 1.0)
                });
            self.accepts_json |= enabled && media_type.eq_ignore_ascii_case("application/json");
            self.accepts_events |= enabled && media_type.eq_ignore_ascii_case("text/event-stream");
        }
    }

    fn validate(&self, request: &Value) -> Result<(), &'static str> {
        if self.repeated {
            return Err("repeated MCP routing header");
        }
        let version = self
            .version
            .as_deref()
            .ok_or("missing MCP-Protocol-Version")?;
        if !is_ascii_header_value(version)
            || protocol::request_version(request).is_some_and(|body| body != version)
        {
            return Err("MCP-Protocol-Version does not match request metadata");
        }
        let method = self.method.as_deref().ok_or("missing Mcp-Method")?;
        if !is_ascii_header_value(method) || request["method"].as_str() != Some(method) {
            return Err("Mcp-Method does not match the request method");
        }
        let source = match method {
            "tools/call" | "prompts/get" => Some("name"),
            "resources/read" => Some("uri"),
            _ => None,
        };
        match (source, self.name.as_deref()) {
            (Some(source), Some(header)) => {
                let expected = request["params"][source]
                    .as_str()
                    .ok_or("the Mcp-Name source must be a string")?;
                if !routing_name_matches(header, expected) {
                    return Err("Mcp-Name does not match the request parameters");
                }
            }
            (Some(_), None) => return Err("missing Mcp-Name"),
            (None, Some(_)) => return Err("unexpected Mcp-Name"),
            (None, None) => {}
        }
        Ok(())
    }
}

fn routing_name_matches(header: &str, expected: &str) -> bool {
    if let Some(encoded) = header
        .strip_prefix("=?base64?")
        .and_then(|value| value.strip_suffix("?="))
    {
        return STANDARD
            .decode(encoded)
            .is_ok_and(|decoded| decoded == expected.as_bytes());
    }
    is_ascii_header_value(header) && header == expected
}

fn is_ascii_header_value(value: &str) -> bool {
    value
        .bytes()
        .all(|byte| byte.is_ascii_graphic() || matches!(byte, b' ' | b'\t'))
}

/// The canonical reason phrase for each status this transport emits.
fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        202 => "Accepted",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        406 => "Not Acceptable",
        411 => "Length Required",
        413 => "Payload Too Large",
        415 => "Unsupported Media Type",
        431 => "Request Header Fields Too Large",
        503 => "Service Unavailable",
        504 => "Gateway Timeout",
        _ => "Error",
    }
}

/// Resolve a `--http <addr>` argument to a bind address, applying the
/// loopback-default rule: a bare port `N` (all ASCII digits) ⇒ `127.0.0.1:N`;
/// a full `IP:PORT` is parsed and honored as given. Returns the address plus
/// whether the bind is **non-loopback**, so the caller can warn that the
/// controlled tools become network-reachable.
pub fn resolve_http_addr(arg: &str) -> Result<(SocketAddr, bool), String> {
    let addr: SocketAddr = if !arg.is_empty() && arg.bytes().all(|b| b.is_ascii_digit()) {
        let port: u16 = arg
            .parse()
            .map_err(|_| format!("invalid --http port (0..=65535): {arg}"))?;
        SocketAddr::from(([127, 0, 0, 1], port))
    } else {
        arg.parse()
            .map_err(|_| format!("invalid --http address (want PORT or IP:PORT): {arg}"))?
    };
    let non_loopback = !addr.ip().is_loopback();
    Ok((addr, non_loopback))
}

/// Parse one HTTP/1.1 request: the request line, headers (CRLF-delimited,
/// names matched case-insensitively) up to the blank line, then exactly
/// `Content-Length` body bytes. Access checks run before reading the body.
fn read_http_request<R: BufRead>(reader: &mut R, policy: &HttpPolicy) -> io::Result<Request> {
    let mut budget = MAX_HEADER_BYTES;
    // Request line: METHOD SP target SP HTTP/x.y
    let mut request_line = String::new();
    match read_bounded_line(reader, &mut request_line, &mut budget)? {
        None => return Ok(Request::Error(431, "request line exceeds the header cap")),
        Some(0) => return Ok(Request::Eof),
        Some(_) => {}
    }
    let mut request_fields = request_line.split_whitespace();
    let method = request_fields.next().unwrap_or("");
    let target = request_fields.next().unwrap_or("");

    // Headers until a blank line.
    let mut content_length: Option<usize> = None;
    let mut origin: Option<String> = None;
    let mut host: Option<String> = None;
    let mut authorization: Option<String> = None;
    let mut content_type: Option<String> = None;
    let mut routing = RoutingHeaders::default();
    loop {
        let mut header = String::new();
        match read_bounded_line(reader, &mut header, &mut budget)? {
            None => return Ok(Request::Error(431, "headers exceed the header cap")),
            Some(0) => return Ok(Request::Error(400, "unexpected eof in headers")),
            Some(_) => {}
        }
        let header = header.trim_end_matches(['\r', '\n']);
        if header.is_empty() {
            break; // end of headers
        }
        if let Some((name, value)) = header.split_once(':') {
            let (name, value) = (name.trim(), value.trim());
            if name.eq_ignore_ascii_case("content-length") {
                match value.parse::<usize>() {
                    Ok(len) => content_length = Some(len),
                    Err(_) => return Ok(Request::Error(400, "malformed Content-Length")),
                }
            } else if name.eq_ignore_ascii_case("origin") {
                origin = Some(value.to_string());
            } else if name.eq_ignore_ascii_case("host") {
                host = Some(value.to_string());
            } else if name.eq_ignore_ascii_case("authorization") {
                authorization = Some(value.to_string());
            } else if name.eq_ignore_ascii_case("content-type") {
                content_type = Some(value.to_string());
            } else {
                routing.record(name, value);
            }
        }
        // Headers without a colon are ignored (lenient).
    }

    if origin.as_deref().is_some_and(|o| !origin_is_allowed(o)) {
        return Ok(Request::Error(403, "Origin is not loopback"));
    }
    if !method.eq_ignore_ascii_case("POST") {
        return Ok(Request::Error(405, "only POST is accepted"));
    }
    if policy.loopback_bind
        && host
            .as_deref()
            .is_some_and(|h| !is_loopback_name(authority_host(h)))
    {
        return Ok(Request::Error(
            403,
            "Host is not loopback on a loopback bind",
        ));
    }
    if let Some(token) = &policy.token {
        if !bearer_matches(authorization.as_deref(), token) {
            return Ok(Request::Error(401, "missing or wrong bearer token"));
        }
    }
    if !content_type.as_deref().is_some_and(is_json_content_type) {
        return Ok(Request::Error(415, "Content-Type must be application/json"));
    }

    let len = match content_length {
        Some(len) => len,
        None => return Ok(Request::Error(411, "POST requires Content-Length")),
    };
    if len > MAX_BODY_BYTES {
        return Ok(Request::Error(413, "request body exceeds the 16 MiB cap"));
    }

    let mut body = vec![0u8; len];
    reader.read_exact(&mut body)?;
    match String::from_utf8(body) {
        Ok(body) => Ok(Request::Post {
            target: target.to_string(),
            body,
            routing,
        }),
        Err(_) => Ok(Request::Error(400, "request body is not valid UTF-8")),
    }
}

/// Write a JSON or bodyless response for a one-shot HTTP connection.
fn write_http_response<W: Write>(w: &mut W, status: u16, body: Option<&str>) -> io::Result<()> {
    write!(w, "HTTP/1.1 {status} {}\r\n", reason_phrase(status))?;
    match body {
        Some(b) => {
            let bytes = b.as_bytes();
            write!(w, "Content-Type: application/json\r\n")?;
            write!(w, "Content-Length: {}\r\n", bytes.len())?;
            write!(w, "Connection: close\r\n\r\n")?;
            w.write_all(bytes)?;
        }
        // RFC 7230 forbids a Content-Length on a 204 No Content.
        None if status == 204 => {
            write!(w, "Connection: close\r\n\r\n")?;
        }
        None => {
            if status == 401 {
                write!(w, "WWW-Authenticate: Bearer\r\n")?;
            }
            write!(w, "Content-Length: 0\r\n")?;
            write!(w, "Connection: close\r\n\r\n")?;
        }
    }
    w.flush()
}

fn write_rpc_response<W: Write>(writer: &mut W, status: u16, result: &Value) -> io::Result<()> {
    write_http_response(writer, status, Some(&result.to_string()))
}

enum StreamEvent {
    Progress(Value),
    Response(Value),
}

fn write_event_stream(writer: &mut impl Write, events: &Receiver<StreamEvent>) -> io::Result<()> {
    loop {
        let (message, final_event) = match events.recv_timeout(STREAM_HEARTBEAT) {
            Ok(StreamEvent::Progress(message)) => (message, false),
            Ok(StreamEvent::Response(message)) => (message, true),
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
            Err(RecvTimeoutError::Timeout) => {
                // A quiet stream must still promptly observe a closed socket.
                writer.write_all(b":\r\n\r\n")?;
                writer.flush()?;
                continue;
            }
        };
        let data = message.to_string();
        write!(writer, "event: message\r\ndata: {data}\r\n\r\n")?;
        writer.flush()?;
        if final_event {
            return Ok(());
        }
    }
}

fn serve_event_stream(
    writer: &mut impl Write,
    server: &McpServer,
    request: &Value,
    id: &Value,
    token: Value,
) -> io::Result<()> {
    writer.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nX-Accel-Buffering: no\r\nConnection: close\r\n\r\n")?;
    writer.flush()?;

    let control = Arc::new(RequestControl::default());
    let worker_control = Arc::clone(&control);
    let (send, events) = mpsc::sync_channel(STREAM_BUFFER);
    thread::scope(|scope| {
        let worker = thread::Builder::new()
            .name("mcp-sse".into())
            .stack_size(WORKER_STACK_BYTES)
            .spawn_scoped(scope, move || -> io::Result<()> {
                let progress = send.clone();
                let sink: ProgressSink = Box::new(move |count, description| {
                    let event = StreamEvent::Progress(protocol::progress_notification(
                        &token,
                        count,
                        description,
                    ));
                    match progress.try_send(event) {
                        Ok(()) | Err(TrySendError::Full(_)) => Ok(()),
                        Err(TrySendError::Disconnected(_)) => {
                            Err(io::Error::from(io::ErrorKind::BrokenPipe))
                        }
                    }
                });
                let response =
                    request_budget::with_control(Arc::clone(&worker_control), Some(sink), || {
                        server.handle_checked_stateless(request, id)
                    })?;
                if worker_control.finish() {
                    let _ = send.send(StreamEvent::Response(response));
                }
                Ok(())
            })?;

        let sent = write_event_stream(writer, &events);
        if sent.is_err() {
            control.cancel();
        }
        drop(events);
        let work = worker
            .join()
            .map_err(|_| io::Error::other("SSE worker panicked"))?;
        sent.and(work)
    })
}

fn handle_post<W: Write>(
    writer: &mut W,
    server: &mut McpServer,
    target: &str,
    body: &str,
    routing: &RoutingHeaders,
) -> io::Result<()> {
    let parsed = protocol::parse_request(body.trim());
    let stateless = routing.stateless || parsed.as_ref().is_ok_and(protocol::is_stateless_request);
    if !stateless {
        return match parsed {
            Ok(request) => match server.handle_legacy(&request) {
                Some(response) => write_rpc_response(writer, 200, &response),
                None => write_http_response(writer, 204, None),
            },
            Err(_) if body.trim().is_empty() => write_http_response(writer, 204, None),
            Err(error) => write_rpc_response(writer, 200, &error),
        };
    }
    let path = target.split_once('?').map_or(target, |(path, _)| path);
    if path != "/mcp" {
        return write_http_response(writer, 404, None);
    }
    let request = match parsed {
        Ok(request) => request,
        Err(error) => return write_rpc_response(writer, 400, &error),
    };
    let Some(id) = request.get("id") else {
        return if request["jsonrpc"] == "2.0" && request["method"].is_string() {
            write_http_response(writer, 202, None)
        } else {
            let error = err(
                Value::Null,
                protocol::INVALID_REQUEST,
                "invalid JSON-RPC request",
            );
            write_rpc_response(writer, 400, &error)
        };
    };
    if let Err(message) = routing.validate(&request) {
        return write_rpc_response(writer, 400, &err(id.clone(), -32020, message));
    }
    if !routing.accepts_json || !routing.accepts_events {
        return write_http_response(writer, 406, None);
    }

    if let Some(error) = protocol::validate_stateless_request(&request, id) {
        return write_rpc_response(writer, 400, &error);
    }
    if request["method"] == "tools/call" {
        let name = request["params"]["name"].as_str().unwrap_or("");
        if !matches!(RequestClass::for_tool(name), RequestClass::Metadata) {
            if let Some(token) = protocol::progress_token(&request) {
                return serve_event_stream(writer, server, &request, id, token.clone());
            }
        }
    }
    let response = server.handle_checked_stateless(&request, id);
    let status = match response["error"]["code"].as_i64() {
        Some(METHOD_NOT_FOUND) => 404,
        Some(SERVER_BUSY) => 503,
        Some(REQUEST_TIMED_OUT) => 504,
        Some(_) => 400,
        None => 200,
    };
    write_rpc_response(writer, status, &response)
}

/// Serve exactly one HTTP request on an accepted connection, dispatching the
/// JSON-RPC body through the shared [`McpServer`]. One request per connection.
fn handle_http_connection(
    stream: TcpStream,
    server: &mut McpServer,
    policy: &HttpPolicy,
    deadline: Duration,
) -> io::Result<()> {
    let mut writer = DeadlineWriter {
        stream: stream.try_clone()?,
        deadline: None,
    };
    let mut reader = BufReader::new(DeadlineStream {
        stream,
        deadline: Instant::now() + deadline,
    });
    match read_http_request(&mut reader, policy)? {
        Request::Post {
            target,
            body,
            routing,
        } => handle_post(&mut writer, server, &target, &body, &routing),
        Request::Error(status, reason) => {
            eprintln!("anvil-mcp: HTTP {status} — {reason}");
            write_http_response(&mut writer, status, None)
        }
        Request::Eof => Ok(()),
    }
}

/// The server every HTTP connection shares. A client here is a network client.
fn http_server() -> McpServer {
    McpServer::for_network()
}

/// Bind `addr` and serve the MCP protocol over the hand-rolled HTTP/1.1 POST
/// transport, driving the same dispatcher as the stdio loop. The accept loop
/// starts at most four workers and rejects excess connections with HTTP 503.
/// Per-connection errors are logged and the loop keeps serving.
///
/// `policy` comes from [`HttpPolicy::for_bind`], which refuses a non-loopback bind
/// without a token. The server is [`McpServer::for_network`], so a client here
/// cannot name files on this machine.
pub fn serve_http(addr: SocketAddr, policy: HttpPolicy) -> io::Result<()> {
    serve_http_with_server(addr, policy, http_server())
}

/// Serve a configured dispatcher with the network-client request restrictions.
pub fn serve_http_with_server(
    addr: SocketAddr,
    policy: HttpPolicy,
    mut server: McpServer,
) -> io::Result<()> {
    if server.generation_preview && !addr.ip().is_loopback() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the generation preview requires a loopback address",
        ));
    }
    server.network_client = true;
    let listener = TcpListener::bind(addr)?;
    let bound = listener.local_addr().unwrap_or(addr);
    eprintln!("anvil-mcp: HTTP transport listening on http://{bound} (POST JSON-RPC)");
    let policy = Arc::new(policy);
    let mut workers: Vec<JoinHandle<()>> = Vec::with_capacity(MAX_CONNECTIONS);
    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                let mut index = 0;
                while index < workers.len() {
                    if workers[index].is_finished() {
                        if workers.swap_remove(index).join().is_err() {
                            eprintln!("anvil-mcp: connection worker panicked");
                        }
                    } else {
                        index += 1;
                    }
                }
                if workers.len() == MAX_CONNECTIONS {
                    // This admission response has no request-specific content.
                    let mut writer = DeadlineWriter {
                        stream,
                        deadline: None,
                    };
                    let _ = write_http_response(&mut writer, 503, None);
                    continue;
                }
                let mut connection = server.for_connection();
                let policy = Arc::clone(&policy);
                match thread::Builder::new()
                    .name("mcp-http".into())
                    .stack_size(WORKER_STACK_BYTES)
                    .spawn(move || {
                        if let Err(e) = handle_http_connection(
                            stream,
                            &mut connection,
                            &policy,
                            REQUEST_DEADLINE,
                        ) {
                            eprintln!("anvil-mcp: connection error: {e}");
                        }
                    }) {
                    Ok(worker) => workers.push(worker),
                    Err(e) => eprintln!("anvil-mcp: cannot start connection worker: {e}"),
                }
            }
            Err(e) => eprintln!("anvil-mcp: accept error: {e}"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::io::{Cursor, Read};

    #[test]
    fn generation_preview_requires_a_loopback_http_address() {
        let addr = "0.0.0.0:0".parse().unwrap();
        let policy = HttpPolicy::for_bind(addr, Some("fixture-token".to_owned())).unwrap();
        let error =
            serve_http_with_server(addr, policy, McpServer::generation_preview()).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert!(error.to_string().contains("requires a loopback address"));
    }

    fn post(body: &str) -> String {
        post_with(body, "")
    }

    /// A well-formed JSON POST with extra header lines, each ending `\r\n`.
    fn post_with(body: &str, extra: &str) -> String {
        format!(
            "POST /mcp HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\n\
             {extra}Content-Length: {}\r\n\r\n{}",
            body.len(),
            body
        )
    }

    /// The policy a bare-port bind gets: loopback, no token.
    fn loopback() -> HttpPolicy {
        HttpPolicy::for_bind(SocketAddr::from(([127, 0, 0, 1], 0)), None).unwrap()
    }

    fn with_token(token: &str) -> HttpPolicy {
        HttpPolicy::for_bind(
            SocketAddr::from(([127, 0, 0, 1], 0)),
            Some(token.to_string()),
        )
        .unwrap()
    }

    fn parse(raw: &str, policy: &HttpPolicy) -> Request {
        read_http_request(&mut Cursor::new(raw.as_bytes().to_vec()), policy).unwrap()
    }

    const LIST: &str = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;

    #[test]
    fn parses_well_formed_post_body() {
        let raw = post(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#);
        let mut r = Cursor::new(raw.into_bytes());
        match read_http_request(&mut r, &loopback()).unwrap() {
            Request::Post { body, .. } => assert_eq!(body, LIST),
            other => panic!("expected Post, got {other:?}"),
        }
    }

    fn modern_body(method: &str, mut params: Value) -> Value {
        params["_meta"] = serde_json::json!({
            "io.modelcontextprotocol/protocolVersion": "2026-07-28",
            "io.modelcontextprotocol/clientCapabilities": {},
        });
        serde_json::json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params })
    }

    const MODERN_HEADERS: &str = "Accept: application/json, text/event-stream\r\n\
                                MCP-Protocol-Version: 2026-07-28\r\n";

    fn modern_response(server: &mut McpServer, body: &Value, extra: &str) -> (u16, Value) {
        let raw = post_with(&body.to_string(), extra);
        let Request::Post {
            target,
            body,
            routing,
        } = parse(&raw, &loopback())
        else {
            panic!("expected a POST");
        };
        let mut response = Vec::new();
        handle_post(&mut response, server, &target, &body, &routing).unwrap();
        let response = String::from_utf8(response).unwrap();
        let (headers, body) = response.split_once("\r\n\r\n").unwrap();
        let status = headers.split_whitespace().nth(1).unwrap().parse().unwrap();
        (
            status,
            if body.is_empty() {
                Value::Null
            } else {
                serde_json::from_str(body).unwrap()
            },
        )
    }

    #[test]
    fn stateless_http_discovers_and_reads_standard_routes() {
        let mut server = http_server();
        let request = modern_body("server/discover", serde_json::json!({}));
        let (status, reply) = modern_response(
            &mut server,
            &request,
            &format!("{MODERN_HEADERS}mcp-method: server/discover\r\n"),
        );
        assert_eq!(status, 200);
        assert_eq!(reply["result"]["resultType"], "complete");

        let request = modern_body(
            "tools/call",
            serde_json::json!({
                "name": "dump_config", "arguments": { "seed": 7 },
            }),
        );
        let name = STANDARD.encode("dump_config");
        let (status, reply) = modern_response(
            &mut server,
            &request,
            &format!("{MODERN_HEADERS}Mcp-Method: tools/call\r\nMcp-Name: =?base64?{name}?=\r\n"),
        );
        assert_eq!(status, 200);
        assert_eq!(reply["result"]["structuredContent"]["seed"], 7);

        let request = modern_body(
            "resources/read",
            serde_json::json!({ "uri": "anvil://catalog/knobs" }),
        );
        let (status, reply) = modern_response(
            &mut server,
            &request,
            &format!(
                "{MODERN_HEADERS}Mcp-Method: resources/read\r\nMcp-Name: anvil://catalog/knobs\r\n"
            ),
        );
        assert_eq!(status, 200);
        assert_eq!(reply["result"]["ttlMs"], 0);
    }

    #[test]
    fn busy_workload_leaves_catalog_and_shared_state_available() {
        use serde_json::json;

        let server = http_server();
        let mut connection = server.for_connection();
        let generate = modern_body(
            "tools/call",
            json!({"name": "generate", "arguments": {"seed": 42}}),
        );
        let generate_headers =
            format!("{MODERN_HEADERS}mcp-method: tools/call\r\nmcp-name: generate\r\n");
        let (status, reply) = modern_response(&mut connection, &generate, &generate_headers);
        assert_eq!(status, 200);
        assert_eq!(reply["result"]["isError"], false);

        let sv_uri = reply["result"]["structuredContent"]["resources"]["sv"]
            .as_str()
            .expect("generated SV resource URI");
        let active = server.shared.try_workload().unwrap();
        let mut reader = server.for_connection();
        let listing = modern_body("tools/list", json!({}));
        let (status, reply) = modern_response(
            &mut reader,
            &listing,
            &format!("{MODERN_HEADERS}mcp-method: tools/list\r\n"),
        );
        assert_eq!(status, 200);
        assert_eq!(reply["result"]["tools"].as_array().unwrap().len(), 14);

        let read = modern_body("resources/read", json!({"uri": sv_uri}));
        let (status, reply) = modern_response(
            &mut reader,
            &read,
            &format!("{MODERN_HEADERS}mcp-method: resources/read\r\nmcp-name: {sv_uri}\r\n"),
        );
        assert_eq!(status, 200);
        assert_eq!(reply["result"]["contents"][0]["uri"], sv_uri);

        let (status, reply) = modern_response(&mut reader, &generate, &generate_headers);
        assert_eq!(status, 200);
        assert_eq!(reply["result"]["isError"], true);
        assert_eq!(
            reply["result"]["content"][0]["text"],
            super::super::BUSY_MESSAGE
        );

        let adapters = modern_body("resources/read", json!({"uri": "anvil://catalog/adapters"}));
        let (status, reply) = modern_response(
            &mut reader, &adapters, &format!("{MODERN_HEADERS}mcp-method: resources/read\r\nmcp-name: anvil://catalog/adapters\r\n"),
        );
        assert_eq!(status, 503);
        assert_eq!(reply["error"]["code"], SERVER_BUSY);

        drop(active);
        let (status, reply) = modern_response(&mut reader, &generate, &generate_headers);
        assert_eq!(status, 200);
        assert_eq!(reply["result"]["isError"], false);
        assert_eq!(
            reply["result"]["structuredContent"]["resources"]["sv"],
            sv_uri
        );
    }

    #[test]
    fn expired_budget_reports_a_terminal_response_and_allows_the_next_call() {
        use crate::request_budget;
        use serde_json::json;

        let mut connection = http_server();
        let generate = modern_body(
            "tools/call",
            json!({"name": "generate", "arguments": {"seed": 42}}),
        );
        let generate_headers =
            format!("{MODERN_HEADERS}mcp-method: tools/call\r\nmcp-name: generate\r\n");
        let read = modern_body("resources/read", json!({"uri": "anvil://catalog/adapters"}));
        let read_headers = format!(
            "{MODERN_HEADERS}mcp-method: resources/read\r\nmcp-name: anvil://catalog/adapters\r\n"
        );
        let result = request_budget::within(Duration::from_secs(1), || {
            thread::sleep(request_budget::remaining().unwrap());
            let (status, tool) = modern_response(&mut connection, &generate, &generate_headers);
            assert_eq!(status, 200);
            assert_eq!(tool["result"]["isError"], true);
            assert_eq!(
                tool["result"]["content"][0]["text"],
                request_budget::EXPIRED
            );
            let (status, read) = modern_response(&mut connection, &read, &read_headers);
            assert_eq!(status, 504);
            assert_eq!(read["error"]["code"], REQUEST_TIMED_OUT);
            assert_eq!(read["error"]["message"], request_budget::EXPIRED);
            assert!(connection
                .shared
                .cache
                .lock()
                .unwrap()
                .standalone
                .is_empty());
        });
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
        let (status, next) = modern_response(&mut connection, &generate, &generate_headers);
        assert_eq!(status, 200);
        assert_eq!(next["result"]["isError"], false);
    }

    #[test]
    fn stateless_http_rejects_bad_routing_before_dispatch() {
        let mut server = http_server();
        let mut request = modern_body("tools/call", serde_json::json!({ "name": "generate" }));
        request["params"]["_meta"]["progressToken"] = serde_json::json!("bad-routing");
        for headers in [
            format!("{MODERN_HEADERS}Mcp-Method: tools/list\r\nMcp-Name: generate\r\n"),
            format!("{MODERN_HEADERS}Mcp-Method: tools/call\r\n"),
            format!("{MODERN_HEADERS}Mcp-Method: tools/call\r\nMcp-Name: dump_config\r\n"),
            format!("{MODERN_HEADERS}Mcp-Method: tools/call\r\nMcp-Name: =?base64?bad!?=\r\n"),
            format!("{MODERN_HEADERS}Mcp-Method: tools/call\r\nMcp-Name: generate\r\nmcp-name: generate\r\n"),
            "Accept: application/json, text/event-stream\r\nMcp-Method: tools/call\r\nMcp-Name: generate\r\n".to_string(),
        ] {
            let (status, reply) = modern_response(&mut server, &request, &headers);
            assert_eq!(status, 400, "{headers}");
            assert_eq!(reply["error"]["code"], -32020, "{headers}");
        }
        request["params"]["_meta"]["io.modelcontextprotocol/clientCapabilities"] = Value::Null;
        let (status, reply) = modern_response(
            &mut server,
            &request,
            &format!("{MODERN_HEADERS}Mcp-Method: tools/call\r\nMcp-Name: generate\r\n"),
        );
        assert_eq!(status, 400);
        assert_eq!(reply["error"]["code"], -32602);
        assert!(server.shared.cache.lock().unwrap().standalone.is_empty());
    }

    #[test]
    fn stateless_http_uses_protocol_status_codes() {
        let mut server = http_server();
        let listing = modern_body("tools/list", serde_json::json!({}));
        let (status, reply) = modern_response(
            &mut server,
            &listing,
            "Accept: application/json, text/event-stream;q=0\r\n\
             MCP-Protocol-Version: 2026-07-28\r\nMcp-Method: tools/list\r\n",
        );
        assert_eq!(status, 406);
        assert!(reply.is_null());

        let request = modern_body("ping", serde_json::json!({}));
        let (status, reply) = modern_response(
            &mut server,
            &request,
            &format!("{MODERN_HEADERS}Mcp-Method: ping\r\n"),
        );
        assert_eq!(status, 404);
        assert_eq!(reply["error"]["code"], METHOD_NOT_FOUND);

        let mut request = modern_body("server/discover", serde_json::json!({}));
        request["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"] =
            serde_json::json!("2030-01-01");
        let (status, reply) = modern_response(
            &mut server, &request,
            "Accept: application/json, text/event-stream\r\nMCP-Protocol-Version: 2030-01-01\r\nMcp-Method: server/discover\r\n",
        );
        assert_eq!(status, 400);
        assert_eq!(reply["error"]["code"], -32022);

        let notification =
            serde_json::json!({ "jsonrpc": "2.0", "method": "notifications/example" });
        let (status, reply) = modern_response(
            &mut server,
            &notification,
            "MCP-Protocol-Version: 2026-07-28\r\n",
        );
        assert_eq!(status, 202);
        assert!(reply.is_null());
    }

    #[test]
    fn header_name_is_case_insensitive() {
        let body = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
        let raw = format!(
            "POST / HTTP/1.1\r\nCONTENT-TYPE: application/json\r\ncOnTeNt-LeNgTh: {}\r\n\r\n{}",
            body.len(),
            body
        );
        let mut r = Cursor::new(raw.into_bytes());
        assert!(matches!(
            read_http_request(&mut r, &loopback()).unwrap(),
            Request::Post { .. }
        ));
    }

    #[test]
    fn non_post_method_is_405() {
        let mut r = Cursor::new(b"GET / HTTP/1.1\r\n\r\n".to_vec());
        assert!(matches!(
            read_http_request(&mut r, &loopback()).unwrap(),
            Request::Error(405, _)
        ));
    }

    #[test]
    fn missing_content_length_on_post_is_411() {
        let mut r = Cursor::new(
            b"POST / HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\n\r\n"
                .to_vec(),
        );
        assert!(matches!(
            read_http_request(&mut r, &loopback()).unwrap(),
            Request::Error(411, _)
        ));
    }

    #[test]
    fn malformed_content_length_is_400() {
        let mut r = Cursor::new(
            b"POST / HTTP/1.1\r\nContent-Type: application/json\r\nContent-Length: abc\r\n\r\n"
                .to_vec(),
        );
        assert!(matches!(
            read_http_request(&mut r, &loopback()).unwrap(),
            Request::Error(400, _)
        ));
    }

    #[test]
    fn oversized_body_is_413_without_reading_it() {
        // The cap is checked before the body is read, so a huge declared length
        // returns 413 even with no body present.
        let raw = format!(
            "POST / HTTP/1.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY_BYTES + 1
        );
        let mut r = Cursor::new(raw.into_bytes());
        assert!(matches!(
            read_http_request(&mut r, &loopback()).unwrap(),
            Request::Error(413, _)
        ));
    }

    #[test]
    fn empty_stream_is_eof() {
        let mut r = Cursor::new(Vec::new());
        assert!(matches!(
            read_http_request(&mut r, &loopback()).unwrap(),
            Request::Eof
        ));
    }

    #[test]
    fn writes_200_with_json_body() {
        let mut buf: Vec<u8> = Vec::new();
        write_http_response(&mut buf, 200, Some(r#"{"ok":true}"#)).unwrap();
        let out = String::from_utf8(buf).unwrap();
        assert!(out.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(out.contains("Content-Type: application/json\r\n"));
        assert!(out.contains("Content-Length: 11\r\n"));
        assert!(out.contains("Connection: close\r\n"));
        assert!(out.ends_with("\r\n\r\n{\"ok\":true}"));
    }

    #[test]
    fn writes_204_without_content_length() {
        let mut buf: Vec<u8> = Vec::new();
        write_http_response(&mut buf, 204, None).unwrap();
        let out = String::from_utf8(buf).unwrap();
        assert!(out.starts_with("HTTP/1.1 204 No Content\r\n"));
        assert!(!out.contains("Content-Length"));
        assert!(out.ends_with("Connection: close\r\n\r\n"));
    }

    #[test]
    fn resolve_bare_port_binds_loopback() {
        let (addr, non_loopback) = resolve_http_addr("8765").unwrap();
        assert_eq!(addr, SocketAddr::from(([127, 0, 0, 1], 8765)));
        assert!(!non_loopback);
    }

    #[test]
    fn resolve_explicit_loopback_is_not_flagged() {
        let (addr, non_loopback) = resolve_http_addr("127.0.0.1:9000").unwrap();
        assert_eq!(addr, SocketAddr::from(([127, 0, 0, 1], 9000)));
        assert!(!non_loopback);
    }

    #[test]
    fn resolve_non_loopback_is_flagged() {
        let (_addr, non_loopback) = resolve_http_addr("0.0.0.0:8765").unwrap();
        assert!(non_loopback);
    }

    #[test]
    fn resolve_rejects_garbage_and_out_of_range_port() {
        assert!(resolve_http_addr("not-an-addr").is_err());
        assert!(resolve_http_addr("99999").is_err()); // > u16::MAX
    }

    /// Real-socket round-trip: bind `127.0.0.1:0`, serve one connection in a
    /// thread, and POST a real `initialize` request — proving the HTTP framing
    /// drives the same dispatcher end-to-end.
    #[test]
    fn round_trips_initialize_over_a_real_socket() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server_thread = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut server = McpServer::new();
            handle_http_connection(stream, &mut server, &loopback(), REQUEST_DEADLINE).unwrap();
        });

        let mut client = TcpStream::connect(addr).unwrap();
        client
            .write_all(
                post(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#).as_bytes(),
            )
            .unwrap();
        client.flush().unwrap();
        let mut resp = String::new();
        client.read_to_string(&mut resp).unwrap(); // reads until the server closes
        server_thread.join().unwrap();

        assert!(resp.starts_with("HTTP/1.1 200 OK\r\n"), "resp: {resp}");
        assert!(resp.contains("Content-Type: application/json"));
        // The JSON-RPC result carries the protocol handshake.
        let (_headers, json_body) = resp.split_once("\r\n\r\n").unwrap();
        let v: Value = serde_json::from_str(json_body).unwrap();
        assert_eq!(v["id"], 1);
        assert_eq!(v["result"]["protocolVersion"], crate::mcp::PROTOCOL_VERSION);
    }

    /// A notification (no `id`) yields a `204 No Content` over HTTP, since the
    /// dispatcher returns `None`.
    #[test]
    fn notification_round_trips_to_204() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server_thread = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut server = McpServer::new();
            handle_http_connection(stream, &mut server, &loopback(), REQUEST_DEADLINE).unwrap();
        });

        let mut client = TcpStream::connect(addr).unwrap();
        client
            .write_all(post(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).as_bytes())
            .unwrap();
        client.flush().unwrap();
        let mut resp = String::new();
        client.read_to_string(&mut resp).unwrap();
        server_thread.join().unwrap();

        assert!(
            resp.starts_with("HTTP/1.1 204 No Content\r\n"),
            "resp: {resp}"
        );
        assert!(!resp.contains("Content-Length"));
    }

    /// A cross-site request from a page in the user's browser. Refused before the
    /// body is read, so it reaches no tool.
    #[test]
    fn a_hostile_origin_is_403() {
        for origin in [
            "https://evil.example",
            "null",
            "file://",
            "http://127.0.0.1.evil.example",
        ] {
            let raw = post_with(LIST, &format!("Origin: {origin}\r\n"));
            assert!(
                matches!(parse(&raw, &loopback()), Request::Error(403, _)),
                "{origin} must be refused"
            );
        }
    }

    /// Local tools and pages on this machine keep working, and a client that is not
    /// a browser sends no `Origin` at all.
    #[test]
    fn a_loopback_origin_or_none_is_served() {
        for origin in [
            "http://localhost:3000",
            "https://localhost",
            "http://127.0.0.1:8765",
            "http://[::1]:8765",
        ] {
            let raw = post_with(LIST, &format!("Origin: {origin}\r\n"));
            assert!(
                matches!(parse(&raw, &loopback()), Request::Post { .. }),
                "{origin} must be served"
            );
        }
        assert!(matches!(
            parse(&post(LIST), &loopback()),
            Request::Post { .. }
        ));
    }

    /// DNS rebinding: the socket is loopback and the `Host` names the attacker's
    /// domain. A non-loopback bind serves real host names, so it does not apply there.
    #[test]
    fn a_rebinding_host_is_403_on_a_loopback_bind_only() {
        let raw = format!(
            "POST / HTTP/1.1\r\nHost: evil.example:8765\r\nContent-Type: application/json\r\n\
             Authorization: Bearer t\r\nContent-Length: {}\r\n\r\n{LIST}",
            LIST.len()
        );
        assert!(matches!(
            parse(&raw, &with_token("t")),
            Request::Error(403, _)
        ));
        let remote =
            HttpPolicy::for_bind(SocketAddr::from(([10, 0, 0, 1], 0)), Some("t".to_string()))
                .unwrap();
        assert!(matches!(parse(&raw, &remote), Request::Post { .. }));
    }

    /// `text/plain` is what lets a browser POST cross-site with no preflight.
    #[test]
    fn a_body_that_is_not_declared_json_is_415() {
        let plain = format!(
            "POST / HTTP/1.1\r\nContent-Type: text/plain\r\nContent-Length: {}\r\n\r\n{LIST}",
            LIST.len()
        );
        assert!(matches!(parse(&plain, &loopback()), Request::Error(415, _)));
        let none = format!(
            "POST / HTTP/1.1\r\nContent-Length: {}\r\n\r\n{LIST}",
            LIST.len()
        );
        assert!(matches!(parse(&none, &loopback()), Request::Error(415, _)));
        let charset = format!(
            "POST / HTTP/1.1\r\nContent-Type: Application/JSON; charset=utf-8\r\n\
             Content-Length: {}\r\n\r\n{LIST}",
            LIST.len()
        );
        assert!(matches!(parse(&charset, &loopback()), Request::Post { .. }));
    }

    #[test]
    fn a_set_token_is_required_and_compared_exactly() {
        let policy = with_token("secret");
        assert!(matches!(
            parse(&post(LIST), &policy),
            Request::Error(401, _)
        ));
        for wrong in [
            "Bearer nope",
            "Bearer secre",
            "Bearer secrets",
            "Basic secret",
        ] {
            let raw = post_with(LIST, &format!("Authorization: {wrong}\r\n"));
            assert!(
                matches!(parse(&raw, &policy), Request::Error(401, _)),
                "{wrong} must be refused"
            );
        }
        let raw = post_with(LIST, "Authorization: Bearer secret\r\n");
        assert!(matches!(parse(&raw, &policy), Request::Post { .. }));
    }

    #[test]
    fn a_non_loopback_bind_needs_a_token() {
        let remote = SocketAddr::from(([0, 0, 0, 0], 8765));
        assert!(HttpPolicy::for_bind(remote, None).is_err());
        assert!(HttpPolicy::for_bind(remote, Some(String::new())).is_err());
        assert!(HttpPolicy::for_bind(remote, Some("t".to_string())).is_ok());
        assert!(HttpPolicy::for_bind(SocketAddr::from(([127, 0, 0, 1], 8765)), None).is_ok());
    }

    /// One header line with no newline used to grow without limit.
    #[test]
    fn an_endless_header_line_is_431() {
        let raw = format!(
            "POST / HTTP/1.1\r\nX-Flood: {}",
            "a".repeat(MAX_HEADER_BYTES as usize + 1)
        );
        assert!(matches!(parse(&raw, &loopback()), Request::Error(431, _)));
        let many: String = (0..MAX_HEADER_BYTES / 8)
            .map(|i| format!("X{i}: y\r\n"))
            .collect();
        let raw = format!("POST / HTTP/1.1\r\n{many}\r\n");
        assert!(matches!(parse(&raw, &loopback()), Request::Error(431, _)));
    }

    /// What makes `report_path` refusal reach real HTTP clients: the server this
    /// transport shares must be the network-client one.
    #[test]
    fn the_http_server_treats_its_clients_as_network_clients() {
        let mut server = http_server();
        let call = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"coverage_gaps","arguments":{"report_path":"tool_matrix_report.json"}}}"#;
        let resp = server.handle_line(call).unwrap();
        assert!(resp.contains("refused over HTTP"), "resp: {resp}");
    }

    #[test]
    fn writes_401_with_a_challenge() {
        let mut buf: Vec<u8> = Vec::new();
        write_http_response(&mut buf, 401, None).unwrap();
        let out = String::from_utf8(buf).unwrap();
        assert!(out.starts_with("HTTP/1.1 401 Unauthorized\r\n"));
        assert!(out.contains("WWW-Authenticate: Bearer\r\n"));
    }

    /// Over a real socket, a refused request gets its status and reaches no tool: the
    /// call that would have been recorded is not there.
    #[test]
    fn a_refused_request_over_a_real_socket_reaches_no_tool() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let server_thread = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut server = McpServer::for_network();
            handle_http_connection(stream, &mut server, &loopback(), REQUEST_DEADLINE).unwrap();
            server.initialized
        });
        let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#;
        let mut client = TcpStream::connect(addr).unwrap();
        client
            .write_all(post_with(init, "Origin: https://evil.example\r\n").as_bytes())
            .unwrap();
        let mut resp = String::new();
        client.read_to_string(&mut resp).unwrap();
        assert!(
            resp.starts_with("HTTP/1.1 403 Forbidden\r\n"),
            "resp: {resp}"
        );
        assert!(
            !server_thread.join().unwrap(),
            "the dispatcher must not have run"
        );
    }

    /// A client that sends a byte just inside each read timeout is cut off at the
    /// whole-request deadline, releasing the connection slot.
    #[test]
    fn a_slow_client_is_cut_off_at_the_request_deadline() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let deadline = Duration::from_millis(300);
        let server_thread = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut server = McpServer::for_network();
            let started = Instant::now();
            let result = handle_http_connection(stream, &mut server, &loopback(), deadline);
            (result.is_err(), started.elapsed())
        });
        let mut client = TcpStream::connect(addr).unwrap();
        let drip = std::thread::spawn(move || {
            client.write_all(b"POST / HTTP/1.1\r\nX: ").unwrap();
            for _ in 0..12 {
                if client.write_all(b"a").is_err() {
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        let (timed_out, took) = server_thread.join().unwrap();
        drip.join().unwrap();
        assert!(timed_out, "the deadline must end the request");
        assert!(
            took < Duration::from_millis(1100),
            "took {took:?}, drip outlasted the deadline"
        );
    }
}
