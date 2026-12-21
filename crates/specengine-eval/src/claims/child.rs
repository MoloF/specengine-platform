//! The run's own children (`git`, `--spec-bin`), each with a deadline:
//! its own budget or the run's `--timeout`, whichever ends first. A child
//! runs in a process group of its own; on overrun the group is killed
//! (git's own helpers too) and the child reaped, so nothing outlives the
//! call. Both pipes are drained on threads, so a large answer never stalls.
//! The CLI library's own git calls are the library's.

use std::io::Read;
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

/// The signalling binary, called by path (no `PATH` lookup).
#[cfg(unix)]
const KILL: &str = "/bin/kill";
/// The most one child may take, whatever the run has left.
const CHILD_BUDGET: Duration = Duration::from_secs(300);
/// After a child killed at the run's end, how long the call waits before
/// it fails: the harness's own `--timeout` (a little later) prints its
/// `"timeout"` envelope and ends the process first.
const RUN_END_GRACE: Duration = Duration::from_secs(2);

/// Runs `command` (stdin closed, both pipes read) until it exits or its
/// deadline passes: the earlier of [`CHILD_BUDGET`] from now and
/// `run_end`. `what` names it in an error.
pub fn output(
    command: &mut Command,
    run_end: Option<Instant>,
    what: &str,
) -> Result<Output, String> {
    let now = Instant::now();
    let (deadline, at_run_end) = match run_end {
        Some(end) if end <= now => {
            thread::sleep(RUN_END_GRACE);
            return Err(format!("{what}: the run's --timeout has passed"));
        }
        Some(end) if end <= now + CHILD_BUDGET => (end, true),
        Some(_) | None => (now + CHILD_BUDGET, false),
    };
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    own_group(command);
    let mut child = command
        .spawn()
        .map_err(|error| format!("{what}: cannot start: {error}"))?;
    let stdout = drain(child.stdout.take());
    let stderr = drain(child.stderr.take());
    // A waiter thread reaps the child; this one waits for it no longer
    // than the deadline.
    let group = child.id();
    let (done, finished) = mpsc::channel();
    let waiter = thread::spawn(move || {
        let status = child.wait();
        let _ = done.send(());
        status
    });
    let left = deadline.saturating_duration_since(Instant::now());
    let status = match finished.recv_timeout(left) {
        Ok(()) | Err(RecvTimeoutError::Disconnected) => waiter
            .join()
            .map_err(|_| format!("{what}: its waiter panicked"))?
            .map_err(|error| format!("{what}: cannot wait for it: {error}"))?,
        Err(RecvTimeoutError::Timeout) => {
            kill_group(group).map_err(|error| format!("{what}: overran its deadline: {error}"))?;
            // Killed: the waiter reaps it now (a group of its own on unix).
            #[cfg(unix)]
            let _ = waiter.join();
            if at_run_end {
                thread::sleep(RUN_END_GRACE);
            }
            return Err(format!("{what}: overran its deadline and was killed"));
        }
    };
    // The child exited: what is left of its group (a helper holding a
    // pipe) goes too, so reading the pipes to their end never waits on it.
    kill_group(group).map_err(|error| format!("{what}: {error}"))?;
    Ok(Output {
        status,
        stdout: stdout.join().unwrap_or_default(),
        stderr: stderr.join().unwrap_or_default(),
    })
}

/// A child of its own process group, so the group can be killed whole.
#[cfg(unix)]
fn own_group(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

#[cfg(not(unix))]
fn own_group(_: &mut Command) {}

/// Kills the child's whole group (its pid is the group's id): git's own
/// helpers with it. A group already gone (`kill`'s "No such process") is
/// no error; `/bin/kill` that cannot be run is.
#[cfg(unix)]
fn kill_group(group: u32) -> Result<(), String> {
    let group = format!("-{group}");
    Command::new(KILL)
        .args(["-KILL", "--", &group])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|_| ())
        .map_err(|error| format!("cannot run {KILL} to end its process group: {error}"))
}

#[cfg(not(unix))]
fn kill_group(_: u32) -> Result<(), String> {
    Ok(())
}

/// Reads a pipe to its end on a thread of its own.
fn drain<R: Read + Send + 'static>(pipe: Option<R>) -> thread::JoinHandle<Vec<u8>> {
    thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut bytes);
        }
        bytes
    })
}
