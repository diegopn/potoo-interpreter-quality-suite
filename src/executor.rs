use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct RunRequest {
    pub executable: PathBuf,
    pub args: Vec<String>,
    pub stdin: Vec<u8>,
    pub working_dir: PathBuf,
    pub timeout: Duration,
    pub max_output_bytes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputStream {
    Stdout,
    Stderr,
}

#[derive(Clone, Debug)]
pub enum ProcessOutcome {
    Completed {
        status: i32,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        duration: Duration,
        working_dir: PathBuf,
    },
    TimedOut {
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        duration: Duration,
        working_dir: PathBuf,
    },
    OutputDrainTimedOut {
        status: i32,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        duration: Duration,
        working_dir: PathBuf,
    },
    OutputLimitExceeded {
        stream: OutputStream,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        duration: Duration,
        working_dir: PathBuf,
    },
    LaunchFailed {
        error: String,
    },
}

enum Event {
    Bytes(OutputStream, Vec<u8>),
    Done,
}

const OUTPUT_DRAIN_GRACE: Duration = Duration::from_millis(250);

fn read_stream<R: Read + Send + 'static>(
    mut reader: R,
    stream: OutputStream,
    tx: SyncSender<Event>,
) {
    thread::spawn(move || {
        let mut buffer = [0u8; 8192];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) | Err(_) => break,
                Ok(count) => {
                    if tx
                        .send(Event::Bytes(stream, buffer[..count].to_vec()))
                        .is_err()
                    {
                        return;
                    }
                }
            }
        }
        let _ = tx.send(Event::Done);
    });
}

fn append_capped(target: &mut Vec<u8>, bytes: &[u8], limit: usize) -> bool {
    let remaining = limit.saturating_sub(target.len());
    target.extend_from_slice(&bytes[..bytes.len().min(remaining)]);
    bytes.len() > remaining
}

fn status_code(status: ExitStatus) -> i32 {
    status.code().unwrap_or(-1)
}

pub fn execute_case(request: &RunRequest) -> ProcessOutcome {
    let started = Instant::now();
    let mut child = match Command::new(&request.executable)
        .args(&request.args)
        .current_dir(&request.working_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(child) => child,
        Err(error) => {
            return ProcessOutcome::LaunchFailed {
                error: error.to_string(),
            };
        }
    };

    let (tx, rx) = mpsc::sync_channel(16);
    read_stream(
        child.stdout.take().expect("piped stdout"),
        OutputStream::Stdout,
        tx.clone(),
    );
    read_stream(
        child.stderr.take().expect("piped stderr"),
        OutputStream::Stderr,
        tx,
    );
    let mut stdin = child.stdin.take().expect("piped stdin");
    let input = request.stdin.clone();
    let stdin_writer = thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });

    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let mut completed_streams = 0;
    let mut child_status = None;
    let mut timed_out = false;
    let mut exceeded = None;
    let mut output_drain_deadline = None;
    let mut output_drain_timed_out = false;

    loop {
        match rx.recv_timeout(Duration::from_millis(5)) {
            Ok(Event::Bytes(stream, bytes)) => {
                let target = match stream {
                    OutputStream::Stdout => &mut stdout,
                    OutputStream::Stderr => &mut stderr,
                };
                if append_capped(target, &bytes, request.max_output_bytes) && exceeded.is_none() {
                    exceeded = Some(stream);
                }
            }
            Ok(Event::Done) => completed_streams += 1,
            Err(mpsc::RecvTimeoutError::Disconnected | mpsc::RecvTimeoutError::Timeout) => {}
        }

        if child_status.is_none() {
            match child.try_wait() {
                Ok(Some(status)) => child_status = Some(status),
                Ok(None) => {}
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = stdin_writer.join();
                    return ProcessOutcome::LaunchFailed {
                        error: format!("failed waiting for child: {error}"),
                    };
                }
            }
        }

        if child_status.is_some() && output_drain_deadline.is_none() {
            output_drain_deadline = Some(Instant::now() + OUTPUT_DRAIN_GRACE);
        }

        if child_status.is_none() && exceeded.is_some() {
            let _ = child.kill();
            child_status = child.wait().ok();
        } else if child_status.is_none() && started.elapsed() >= request.timeout {
            timed_out = true;
            let _ = child.kill();
            child_status = child.wait().ok();
        }

        if child_status.is_some() {
            if completed_streams >= 2 {
                break;
            }
            if output_drain_deadline.is_some_and(|deadline| Instant::now() >= deadline) {
                output_drain_timed_out = true;
                break;
            }
        }
    }

    let _ = stdin_writer.join();
    let duration = started.elapsed();
    if output_drain_timed_out {
        ProcessOutcome::OutputDrainTimedOut {
            status: status_code(child_status.expect("drain deadline requires child status")),
            stdout,
            stderr,
            duration,
            working_dir: request.working_dir.clone(),
        }
    } else if timed_out {
        ProcessOutcome::TimedOut {
            stdout,
            stderr,
            duration,
            working_dir: request.working_dir.clone(),
        }
    } else if let Some(stream) = exceeded {
        ProcessOutcome::OutputLimitExceeded {
            stream,
            stdout,
            stderr,
            duration,
            working_dir: request.working_dir.clone(),
        }
    } else {
        ProcessOutcome::Completed {
            status: child_status.map(status_code).unwrap_or(-1),
            stdout,
            stderr,
            duration,
            working_dir: request.working_dir.clone(),
        }
    }
}
