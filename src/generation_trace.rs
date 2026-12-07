//! Shared CLI and MCP formatting for deterministic generator traces.

use std::cell::Cell;
use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use tracing::level_filters::LevelFilter;
use tracing_subscriber::fmt::MakeWriter;

/// Generator trace verbosity. `debug` includes additional per-decision events.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, clap::ValueEnum, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TraceLevel {
    /// No tracing. `off` is an alias.
    #[default]
    #[value(alias = "off")]
    #[serde(alias = "off")]
    None,
    Low,
    Medium,
    High,
    Debug,
}

impl TraceLevel {
    /// Whether to include the extra `trace_verbose!` events.
    pub fn debug_verbose(self) -> bool {
        self == Self::Debug
    }

    /// A deterministic text subscriber for the supplied destination.
    pub fn subscriber<W>(self, writer: W) -> impl tracing::Subscriber + Send + Sync
    where
        W: for<'a> MakeWriter<'a> + Send + Sync + 'static,
    {
        let filter = match self {
            Self::None => LevelFilter::OFF,
            Self::Low => LevelFilter::INFO,
            Self::Medium => LevelFilter::DEBUG,
            Self::High | Self::Debug => LevelFilter::TRACE,
        };
        tracing_subscriber::fmt()
            .with_max_level(filter)
            .with_target(true)
            .with_thread_ids(false)
            .with_thread_names(false)
            .with_ansi(false)
            .without_time()
            .with_writer(writer)
            .finish()
    }
}

static TRACE_DEBUG: AtomicBool = AtomicBool::new(false);

thread_local! {
    static SCOPED_DEBUG: Cell<Option<bool>> = const { Cell::new(None) };
}

/// Set the default for super-verbose events, as used by the CLI.
pub fn set_trace_debug(enabled: bool) {
    TRACE_DEBUG.store(enabled, Ordering::Relaxed);
}

/// Whether super-verbose events are enabled in the current trace scope.
#[inline]
pub fn trace_debug_enabled() -> bool {
    SCOPED_DEBUG.with(|debug| {
        debug
            .get()
            .unwrap_or_else(|| TRACE_DEBUG.load(Ordering::Relaxed))
    })
}

struct ScopedDebug(Option<bool>);

impl Drop for ScopedDebug {
    fn drop(&mut self) {
        SCOPED_DEBUG.set(self.0);
    }
}

/// Maximum UTF-8 bytes retained in a single MCP trace.
pub(crate) const CAPTURE_LIMIT: usize = 256 * 1024;

#[derive(Default)]
struct TraceBuffer {
    bytes: Vec<u8>,
    truncated: bool,
}

impl Write for TraceBuffer {
    fn write(&mut self, event: &[u8]) -> io::Result<usize> {
        // The text formatter gives the writer one complete event at a time.
        // Retain a prefix of whole events and discard the rest.
        if self.truncated || event.len() > CAPTURE_LIMIT - self.bytes.len() {
            self.truncated = true;
        } else {
            self.bytes.extend_from_slice(event);
        }
        Ok(event.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[derive(Clone, Default)]
struct TraceCollector(Arc<Mutex<TraceBuffer>>);

impl<'a> MakeWriter<'a> for TraceCollector {
    type Writer = <Mutex<TraceBuffer> as MakeWriter<'a>>::Writer;

    fn make_writer(&'a self) -> Self::Writer {
        self.0.make_writer()
    }
}

#[derive(serde::Serialize)]
pub(crate) struct CapturedTrace {
    text: String,
    truncated: bool,
}

// With one registered dispatcher, tracing-core initializes a new callsite
// using the first thread's default. An untraced thread can then cache no
// interest for a callsite the traced thread needs. Keep a disabled dispatcher
// registered so callsite interest includes each scoped subscriber.
static DISABLED_DISPATCH: LazyLock<tracing::Dispatch> =
    LazyLock::new(|| tracing::Dispatch::new(TraceLevel::None.subscriber(io::sink)));

/// Capture the generator's events on this thread for one request.
pub(crate) fn capture<T>(
    level: TraceLevel,
    build: impl FnOnce() -> T,
) -> (T, Option<CapturedTrace>) {
    if level == TraceLevel::None {
        return (build(), None);
    }

    LazyLock::force(&DISABLED_DISPATCH);
    let output = TraceCollector::default();
    let _debug = ScopedDebug(SCOPED_DEBUG.replace(Some(level.debug_verbose())));
    let result = tracing::subscriber::with_default(level.subscriber(output.clone()), build);
    let mut buffer = output.0.lock().unwrap();
    let trace = CapturedTrace {
        text: String::from_utf8(std::mem::take(&mut buffer.bytes))
            .expect("the trace formatter writes UTF-8 events"),
        truncated: buffer.truncated,
    };
    (result, Some(trace))
}

#[cfg(test)]
mod tests {
    use super::{capture, TraceLevel};

    #[test]
    fn capture_keeps_events_first_reached_by_an_untraced_thread() {
        fn emit_event() {
            tracing::info!("first reached on the untraced thread");
        }

        let (_, trace) = capture(TraceLevel::Low, || {
            std::thread::spawn(emit_event).join().unwrap();
            emit_event();
        });

        let trace = trace.unwrap();
        assert_eq!(trace.text.lines().count(), 1, "{}", trace.text);
        assert!(trace.text.contains("first reached on the untraced thread"));
        assert!(!trace.truncated);
    }
}
