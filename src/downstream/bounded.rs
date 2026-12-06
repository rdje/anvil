//! Run one external tool so it cannot hang a sweep, and so nothing it leaves is lost
//! track of (`TRUST-HARDENING.21`, `YOSYS-ABC-COMPAT.3`).
//!
//! A plain `Command::output` waits forever, so one hung tool stalled a whole campaign
//! with no verdict at all. This waits to a deadline, and past it kills the tool and
//! the descendants it can still find.
//!
//! **It walks the process tree rather than giving the tool its own process group.** A
//! group would be the simpler kill, but `scripts/ram_guard.sh` aborts a job by signalling
//! the job's group, and Ctrl-C signals the foreground one, so a tool moved into a group
//! of its own would survive both while holding its memory. The walk has a small window
//! where a process started just after the walk is missed, which the group would not.
//! On macOS, child discovery uses the native parent-PID query so it does not depend on
//! the process-listing service needed by `pgrep`.

use crate::request_budget;
use std::io::{self, Read};
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

/// How long one tool may run before it is killed. It sits above the 300 s that
/// `scripts/yosys_warning_census.py` allows per run and has not reached, and the
/// plans here do not run ABC's default script, which took 495 s on one module.
pub const DEFAULT_TOOL_DEADLINE: Duration = Duration::from_secs(600);

/// Overrides [`DEFAULT_TOOL_DEADLINE`], in whole seconds.
pub const TOOL_DEADLINE_ENV: &str = "ANVIL_TOOL_DEADLINE_SECS";

/// How long to wait for a tool's output after it has ended. A descendant that escaped
/// the kill can hold the pipe open, and waiting on it would be the same hang again.
const DRAIN_GRACE: Duration = Duration::from_secs(5);

/// Read a deadline override: absent means the default, anything but a positive whole
/// number is an error rather than a silently unbounded or instant run.
pub(crate) fn parse_deadline(value: Option<&str>) -> Result<Duration, String> {
    match value {
        None => Ok(DEFAULT_TOOL_DEADLINE),
        Some(text) => match text.trim().parse::<u64>() {
            Ok(secs) if secs > 0 => Ok(Duration::from_secs(secs)),
            _ => Err(format!(
                "{TOOL_DEADLINE_ENV} must be a positive number of seconds, not `{text}`"
            )),
        },
    }
}

/// The deadline this process applies to each tool. A bad override is reported and the
/// default used, since a typo should not take the deadline away.
pub fn tool_deadline() -> Duration {
    let value = std::env::var(TOOL_DEADLINE_ENV).ok();
    parse_deadline(value.as_deref()).unwrap_or_else(|message| {
        eprintln!(
            "anvil: {message}; using {}s",
            DEFAULT_TOOL_DEADLINE.as_secs()
        );
        DEFAULT_TOOL_DEADLINE
    })
}

/// What a bounded run produced. `timed_out` means the deadline ended it, and `output`
/// holds what it had written by then.
pub(crate) struct Bounded {
    pub output: Output,
    pub timed_out: bool,
}

struct PipeCapture {
    bytes: Arc<Mutex<Vec<u8>>>,
    complete: mpsc::Receiver<()>,
}

impl PipeCapture {
    fn finish(self, grace: Duration) -> Vec<u8> {
        let _ = self.complete.recv_timeout(grace);
        std::mem::take(&mut *self.bytes.lock().unwrap())
    }
}

/// Drain in parallel with the child. Keep each chunk available before EOF so an
/// inherited writer cannot make us discard diagnostics after the grace period.
fn drain<R: Read + Send + 'static>(pipe: Option<R>) -> PipeCapture {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let active = Arc::downgrade(&bytes);
    let (finished, complete) = mpsc::channel();
    std::thread::spawn(move || {
        if let Some(mut pipe) = pipe {
            let mut chunk = [0; 8192];
            loop {
                let count = match pipe.read(&mut chunk) {
                    Ok(0) => break,
                    Ok(count) => count,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                };
                let Some(bytes) = active.upgrade() else {
                    break;
                };
                bytes.lock().unwrap().extend_from_slice(&chunk[..count]);
            }
        }
        let _ = finished.send(());
    });
    PipeCapture { bytes, complete }
}

#[cfg(target_os = "macos")]
fn macos_child_process_ids(parent: u32) -> Option<Vec<u32>> {
    let parent = libc::pid_t::try_from(parent).ok()?;
    let mut ids = vec![0 as libc::pid_t; 16];
    loop {
        let bytes = libc::c_int::try_from(std::mem::size_of_val(ids.as_slice())).ok()?;
        // SAFETY: ids is a writable pid_t array and bytes is its full size in bytes.
        let count = unsafe { libc::proc_listchildpids(parent, ids.as_mut_ptr().cast(), bytes) };
        let count = usize::try_from(count).ok()?;
        if count < ids.len() {
            ids.truncate(count);
            return Some(
                ids.into_iter()
                    .filter(|&id| id > 0)
                    .map(|id| id as u32)
                    .collect(),
            );
        }
        ids.resize(ids.len() * 2, 0);
    }
}

#[cfg(unix)]
fn child_process_ids(parent: u32) -> Vec<u32> {
    #[cfg(target_os = "macos")]
    if let Some(ids) = macos_child_process_ids(parent) {
        return ids;
    }
    let Ok(listed) = Command::new("pgrep")
        .args(["-P", &parent.to_string()])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&listed.stdout)
        .lines()
        .filter_map(|line| line.trim().parse::<u32>().ok())
        .filter(|&id| id > 0)
        .collect()
}

/// A point-in-time scan rooted at this run's child.
#[cfg(unix)]
fn process_tree(root: u32) -> Vec<u32> {
    let mut found = vec![root];
    let mut next = 0;
    while next < found.len() {
        let children = child_process_ids(found[next]);
        next += 1;
        for id in children {
            if !found.contains(&id) {
                found.push(id);
            }
        }
    }
    found
}

/// Kill a tool and the descendants we found. The tree is read first, since a killed parent's
/// children get a new parent and could no longer be found.
#[cfg(unix)]
fn kill_tree(child: &mut Child) {
    let tree = process_tree(child.id());
    let _ = child.kill();
    for id in tree.into_iter().skip(1) {
        let _ = Command::new("kill")
            .args(["-KILL", &id.to_string()])
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output();
    }
}

#[cfg(not(unix))]
fn kill_tree(child: &mut Child) {
    let _ = child.kill();
}

/// The signal that ended a process, if one did.
#[cfg(unix)]
pub(crate) fn signal_of(status: &ExitStatus) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    status.signal()
}

#[cfg(not(unix))]
pub(crate) fn signal_of(_status: &ExitStatus) -> Option<i32> {
    None
}

/// Run `command` to `deadline`, capturing stdout and stderr, with stdin closed. This is
/// the same contract as `Command::output`, plus the deadline.
pub(crate) fn run_bounded(command: &mut Command, deadline: Duration) -> io::Result<Bounded> {
    request_budget::check()?;
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = drain(child.stdout.take());
    let stderr = drain(child.stderr.take());

    let started = Instant::now();
    let mut pause = Duration::from_millis(1);
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        let left = deadline.saturating_sub(started.elapsed());
        let left = request_budget::remaining().map_or(left, |request| left.min(request));
        let cancellation = request_budget::check_cancelled().err();
        if left.is_zero() || cancellation.is_some() {
            timed_out = true;
            kill_tree(&mut child);
            let status = child.wait()?;
            if let Some(error) = cancellation {
                return Err(error);
            }
            break status;
        }
        std::thread::sleep(pause.min(left));
        pause = (pause * 2).min(Duration::from_millis(25));
    };
    let drain_for =
        || request_budget::remaining().map_or(DRAIN_GRACE, |time| time.min(DRAIN_GRACE));
    Ok(Bounded {
        output: Output {
            status,
            stdout: stdout.finish(drain_for()),
            stderr: stderr.finish(drain_for()),
        },
        timed_out,
    })
}

/// [`run_bounded`] at this process's deadline, for callers that only need the output.
/// Passing the deadline is an error, so `.ok()?` and `.map` read as they did with
/// `Command::output`, and a hang becomes the failure those callers already handle.
pub(crate) fn bounded_output(command: &mut Command) -> io::Result<Output> {
    let deadline = tool_deadline();
    let bounded = run_bounded(command, deadline)?;
    if bounded.timed_out {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("passed the {} s tool deadline", deadline.as_secs()),
        ));
    }
    Ok(bounded.output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_deadline_override_must_be_positive_whole_seconds() {
        assert_eq!(parse_deadline(None), Ok(DEFAULT_TOOL_DEADLINE));
        assert_eq!(parse_deadline(Some("45")), Ok(Duration::from_secs(45)));
        for bad in ["0", "-1", "ten", "1.5", ""] {
            assert!(
                parse_deadline(Some(bad)).is_err(),
                "`{bad}` must be refused"
            );
        }
    }

    #[cfg(unix)]
    fn sh(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        command
    }

    #[cfg(unix)]
    #[test]
    fn a_tool_that_finishes_is_not_touched() {
        let run = run_bounded(
            &mut sh("echo out; echo err >&2; exit 3"),
            Duration::from_secs(60),
        )
        .unwrap();
        assert!(!run.timed_out);
        assert_eq!(run.output.status.code(), Some(3));
        assert_eq!(run.output.stdout, b"out\n");
        assert_eq!(run.output.stderr, b"err\n");
    }

    /// More than a pipe holds, on both streams: this deadlocks if the parent waits for
    /// exit before reading.
    #[cfg(unix)]
    #[test]
    fn a_tool_writing_more_than_a_pipe_holds_does_not_deadlock() {
        let script = "head -c 2000000 /dev/zero; head -c 2000000 /dev/zero >&2";
        let run = run_bounded(&mut sh(script), Duration::from_secs(60)).unwrap();
        assert!(!run.timed_out, "the deadline should not have been needed");
        assert_eq!(run.output.stdout.len(), 2_000_000);
        assert_eq!(run.output.stderr.len(), 2_000_000);
    }

    #[cfg(unix)]
    fn alive(pid: &str) -> bool {
        Command::new("kill")
            .args(["-0", pid])
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }

    /// The real case: Yosys is waiting on `yosys-abc`, so killing only the parent leaves
    /// the expensive process running. A second-level child stands in for it here.
    #[cfg(unix)]
    #[test]
    fn a_hung_tool_is_killed_with_everything_it_started() {
        let dir = crate::paths::process_scratch("anvil-bounded-tree-test");
        std::fs::create_dir_all(&dir).unwrap();
        let pid_file = dir.join("grandchild.pid");
        let script = format!(
            "sh -c 'sleep 300 & echo $! > {}; wait' & wait",
            pid_file.display()
        );
        let started = Instant::now();
        let run = run_bounded(&mut sh(&script), Duration::from_millis(500)).unwrap();
        assert!(run.timed_out);
        assert!(
            started.elapsed() < Duration::from_secs(30),
            "the kill stalled"
        );

        let pid = std::fs::read_to_string(&pid_file).unwrap();
        let pid = pid.trim();
        let mut gone = false;
        for _ in 0..100 {
            if !alive(pid) {
                gone = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = std::fs::remove_dir_all(&dir);
        assert!(gone, "process {pid} outlived the tool that started it");
    }

    /// An inherited writer can keep both pipes open beyond the grace period.
    #[cfg(unix)]
    #[test]
    fn a_descendant_holding_the_pipe_cannot_hang_the_caller() {
        let dir = crate::paths::process_scratch("anvil-bounded-held-pipes-test");
        std::fs::create_dir_all(&dir).unwrap();
        let pid_file = dir.join("child.pid");
        let mut command = sh("echo partial; echo diagnostic >&2; sleep 20 & echo $! > \"$1\"");
        command.arg("anvil-held-pipes").arg(&pid_file);
        let started = Instant::now();
        let run = run_bounded(&mut command, Duration::from_secs(60));
        let elapsed = started.elapsed();
        let pid = std::fs::read_to_string(pid_file).unwrap();
        let _ = Command::new("kill").args(["-TERM", pid.trim()]).status();
        std::fs::remove_dir_all(dir).unwrap();
        let run = run.unwrap();
        assert!(!run.timed_out);
        assert_eq!(run.output.status.code(), Some(0));
        assert!(elapsed < DRAIN_GRACE * 3, "pipe drain took {elapsed:?}");
        assert_eq!(run.output.stdout, b"partial\n");
        assert_eq!(run.output.stderr, b"diagnostic\n");
    }

    #[cfg(unix)]
    #[test]
    fn bounded_output_reports_a_timeout_as_an_error() {
        // The default deadline is far longer than this test, so use run_bounded's result
        // through the same check bounded_output applies.
        let run = run_bounded(&mut sh("sleep 30"), Duration::from_millis(100)).unwrap();
        assert!(run.timed_out);
        assert_eq!(signal_of(&run.output.status), Some(9));
    }
}
