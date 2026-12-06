//! Read cancellation notices even while the stdio dispatcher is busy. Normal
//! requests are admitted in input order and use the same artifact cache.

use super::{err, protocol, McpServer, SERVER_BUSY};
use crate::request_budget::{self, ProgressSink, RequestControl};
use serde_json::Value;
use std::io::{self, BufRead, Write};
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::thread;

const MAX_PENDING: usize = 8;

struct TrackedRequest {
    id: Value,
    control: Arc<RequestControl>,
}

type PendingRequests = Mutex<Vec<Arc<TrackedRequest>>>;

struct Request {
    message: Result<Value, Value>,
    tracked: Option<Arc<TrackedRequest>>,
}

fn write_line(message: &Value) -> io::Result<()> {
    let text = message.to_string();
    let mut output = io::stdout().lock();
    output.write_all(text.as_bytes())?;
    output.write_all(b"\n")?;
    output.flush()
}

fn tracked_id(request: &Value) -> Option<&Value> {
    let method = request["method"].as_str()?;
    if method == "tools/call"
        || (method == "resources/read" && request["params"]["uri"] == "anvil://catalog/adapters")
    {
        return request
            .get("id")
            .filter(|id| protocol::valid_identifier(id));
    }
    None
}

fn forget(pending: &PendingRequests, request: &TrackedRequest) {
    pending
        .lock()
        .expect("stdio request lock")
        .retain(|r| !std::ptr::eq(r.as_ref(), request));
}

fn cancel(pending: &PendingRequests, notification: &Value) {
    let id = &notification["params"]["requestId"];
    if notification["jsonrpc"] != "2.0" || !protocol::valid_identifier(id) {
        return;
    }
    let request = pending
        .lock()
        .expect("stdio request lock")
        .iter()
        .find(|r| r.id == *id)
        .cloned();
    if request.is_some_and(|r| r.control.cancel()) {
        let reason = notification["params"]["reason"].as_str();
        eprintln!("anvil-mcp: cancelled request {id}: {reason:?}");
    }
}

fn read_requests(
    input: impl BufRead,
    pending: &PendingRequests,
    queue: SyncSender<Request>,
) -> io::Result<()> {
    for line in input.lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let message = protocol::parse_request(line);
        if let Ok(request) = &message {
            if request["method"] == "notifications/cancelled" && request.get("id").is_none() {
                cancel(pending, request);
                continue;
            }
        }

        let tracked = message.as_ref().ok().and_then(tracked_id).map(|id| {
            let request = Arc::new(TrackedRequest {
                id: id.clone(),
                control: Arc::default(),
            });
            pending
                .lock()
                .expect("stdio request lock")
                .push(Arc::clone(&request));
            request
        });
        match queue.try_send(Request { message, tracked }) {
            Ok(()) => {}
            Err(TrySendError::Disconnected(_)) => break,
            Err(TrySendError::Full(request)) => {
                if let Some(tracked) = request.tracked {
                    forget(pending, &tracked);
                }
                match request.message {
                    Ok(message) => {
                        if let Some(id) = message.get("id") {
                            write_line(&err(
                                id.clone(),
                                SERVER_BUSY,
                                "stdio request queue is full",
                            ))?;
                        }
                    }
                    Err(error) => write_line(&error)?,
                }
            }
        }
    }
    Ok(())
}

/// Serve newline-delimited JSON-RPC on stdin and stdout. An independent reader
/// handles cancellation even during downstream work. At most eight messages
/// wait for dispatch and one application request executes at a time.
pub fn serve_stdio() -> io::Result<()> {
    serve_stdio_with_server(McpServer::new())
}

/// Serve a configured dispatcher over stdio.
pub fn serve_stdio_with_server(mut server: McpServer) -> io::Result<()> {
    let (queue, messages) = mpsc::sync_channel(MAX_PENDING);
    let pending = Arc::new(PendingRequests::default());
    let reader = Arc::clone(&pending);
    let reader = thread::Builder::new()
        .name("mcp-stdin".into())
        .spawn(move || read_requests(io::stdin().lock(), &reader, queue))?;
    for Request { message, tracked } in messages {
        let message = match message {
            Ok(message) => message,
            Err(error) => {
                write_line(&error)?;
                continue;
            }
        };
        let response = if let Some(tracked) = tracked {
            let observer =
                protocol::progress_token(&message)
                    .cloned()
                    .map(|token| -> ProgressSink {
                        Box::new(move |count, description| {
                            write_line(&protocol::progress_notification(&token, count, description))
                        })
                    });
            let result =
                request_budget::with_control(Arc::clone(&tracked.control), observer, || {
                    server.handle(&message)
                });
            let completed = tracked.control.finish();
            forget(&pending, &tracked);
            let result = result?;
            if !completed {
                continue;
            }
            result
        } else {
            server.handle(&message)
        };
        if let Some(response) = response {
            write_line(&response)?;
        }
    }
    reader
        .join()
        .map_err(|_| io::Error::other("stdio reader panicked"))?
}
