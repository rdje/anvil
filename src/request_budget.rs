//! A deadline shared by the synchronous steps of one application request.

use std::cell::Cell;
use std::io;
use std::time::{Duration, Instant};

pub(crate) const EXPIRED: &str = "request deadline exceeded";

thread_local! {
    static DEADLINE: Cell<Option<Instant>> = const { Cell::new(None) };
}

pub(crate) fn remaining() -> Option<Duration> {
    DEADLINE
        .get()
        .map(|deadline| deadline.saturating_duration_since(Instant::now()))
}

pub(crate) fn check() -> io::Result<()> {
    if remaining().is_some_and(|time| time.is_zero()) {
        return Err(io::Error::new(io::ErrorKind::TimedOut, EXPIRED));
    }
    Ok(())
}

/// A nested operation can shorten the deadline. The caller's budget is restored
/// on every exit, including unwinding a panic.
pub(crate) fn within<T>(timeout: Duration, work: impl FnOnce() -> T) -> io::Result<T> {
    struct Restore(Option<Instant>);

    impl Drop for Restore {
        fn drop(&mut self) {
            DEADLINE.set(self.0);
        }
    }

    let deadline = Instant::now() + timeout;
    let previous = DEADLINE.get();
    let _restore = Restore(previous);
    DEADLINE.set(Some(previous.map_or(deadline, |outer| deadline.min(outer))));
    check()?;
    let result = work();
    check()?;
    Ok(result)
}
