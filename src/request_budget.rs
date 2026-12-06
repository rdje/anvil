//! Deadline, cancellation and progress shared by one synchronous request.

use std::cell::{Cell, RefCell};
use std::io;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub(crate) const EXPIRED: &str = "request deadline exceeded";
const ACTIVE: u8 = 0;
const CANCELLED: u8 = 1;
const FINISHED: u8 = 2;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(100);

/// Shared with the reader so it can signal the worker without interrupting
/// state updates or taking a lock held by the work.
#[derive(Default)]
pub(crate) struct RequestControl(AtomicU8);

impl RequestControl {
    pub(crate) fn cancel(&self) -> bool {
        self.0
            .compare_exchange(ACTIVE, CANCELLED, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }

    pub(crate) fn finish(&self) -> bool {
        self.0
            .compare_exchange(ACTIVE, FINISHED, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }
}

pub(crate) type ProgressSink = Box<dyn Fn(u64, &str) -> io::Result<()>>;

struct Lifecycle {
    control: Arc<RequestControl>,
    progress: Option<ProgressSink>,
    completed: u64,
    next_update: Instant,
    write_error: Option<io::Error>,
}

thread_local! {
    static DEADLINE: Cell<Option<Instant>> = const { Cell::new(None) };
    static LIFECYCLE: RefCell<Option<Lifecycle>> = const { RefCell::new(None) };
}

pub(crate) fn remaining() -> Option<Duration> {
    DEADLINE
        .get()
        .map(|deadline| deadline.saturating_duration_since(Instant::now()))
}

pub(crate) fn check() -> io::Result<()> {
    check_cancelled()?;
    if remaining().is_some_and(|time| time.is_zero()) {
        return Err(io::Error::new(io::ErrorKind::TimedOut, EXPIRED));
    }
    Ok(())
}

pub(crate) fn check_cancelled() -> io::Result<()> {
    let cancelled = LIFECYCLE.with_borrow(|current| {
        current
            .as_ref()
            .is_some_and(|request| request.control.0.load(Ordering::Acquire) == CANCELLED)
    });
    if cancelled {
        return Err(io::Error::new(
            io::ErrorKind::Interrupted,
            "request cancelled",
        ));
    }
    Ok(())
}

pub(crate) fn with_control<T>(
    control: Arc<RequestControl>,
    progress: Option<ProgressSink>,
    work: impl FnOnce() -> T,
) -> io::Result<T> {
    struct Restore(Option<Lifecycle>);

    impl Drop for Restore {
        fn drop(&mut self) {
            LIFECYCLE.replace(self.0.take());
        }
    }

    let _restore = Restore(LIFECYCLE.replace(Some(Lifecycle {
        control,
        progress,
        completed: 0,
        next_update: Instant::now(),
        write_error: None,
    })));
    let result = work();
    match LIFECYCLE.with_borrow_mut(|current| current.as_mut().and_then(|r| r.write_error.take())) {
        Some(error) => Err(error),
        None => Ok(result),
    }
}

/// Report a completed stage if the client opted in. Skip closely spaced
/// notifications while retaining their contribution to the completed count.
pub(crate) fn progress(message: &str) {
    if check().is_err() {
        return;
    }
    LIFECYCLE.with_borrow_mut(|current| {
        let Some(request) = current.as_mut() else {
            return;
        };
        let Some(send) = &request.progress else {
            return;
        };
        request.completed += 1;
        let now = Instant::now();
        if now < request.next_update {
            return;
        }
        request.next_update = now + PROGRESS_INTERVAL;
        if let Err(error) = send(request.completed, message) {
            request.write_error = Some(error);
            request.control.cancel();
        }
    });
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn completed_stages_advance_progress_until_cancellation() {
        let count = Rc::new(RefCell::new(Vec::new()));
        let observed = Rc::clone(&count);
        let control = Arc::new(RequestControl::default());
        with_control(
            Arc::clone(&control),
            Some(Box::new(move |step, _| {
                observed.borrow_mut().push(step);
                Ok(())
            })),
            || {
                progress("first");
                std::thread::sleep(PROGRESS_INTERVAL);
                progress("second");
                assert!(control.cancel());
                assert_eq!(check().unwrap_err().kind(), io::ErrorKind::Interrupted);
                progress("after cancellation");
            },
        )
        .unwrap();
        assert_eq!(*count.borrow(), [1, 2]);
        assert!(!control.finish());
        assert!(check().is_ok());
    }
}
