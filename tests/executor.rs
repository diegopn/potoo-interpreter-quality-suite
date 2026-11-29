use std::path::PathBuf;
use std::sync::OnceLock;
use std::{
    fs,
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

use potoo_interpreter_quality_suite::build::build_profile;
use potoo_interpreter_quality_suite::executor::{ProcessOutcome, RunRequest, execute_case};
use potoo_interpreter_quality_suite::model::{GateMode, InputMode, Profile, ProfileStatus};

fn executable() -> &'static PathBuf {
    static EXECUTABLE: OnceLock<PathBuf> = OnceLock::new();
    EXECUTABLE.get_or_init(|| {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        build_profile(
            &Profile {
                id: "mini".into(),
                repository: "mini-interpreter".into(),
                default_branch: "main".into(),
                status: ProfileStatus::Active,
                gate: GateMode::Advisory,
                manifest_path: Some("Cargo.toml".into()),
                package: Some("mini-interpreter".into()),
                binary: Some("mini-interpreter".into()),
                source_extension: "mini".into(),
                source_args: vec![],
                input_mode: InputMode::Stdin,
                timeout_ms: 1000,
                max_output_bytes: 4096,
            },
            &root.join("tests/fixtures/mini-interpreter"),
        )
        .unwrap()
        .executable
    })
}

fn temp_working_dir() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let path = std::env::temp_dir().join(format!(
        "potoo suíte executor space {} {}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&path).unwrap();
    path
}

fn request(mode: &str) -> RunRequest {
    RunRequest {
        executable: executable().clone(),
        args: vec![mode.into()],
        stdin: Vec::new(),
        working_dir: temp_working_dir(),
        timeout: Duration::from_secs(2),
        max_output_bytes: 1024,
    }
}

#[test]
fn preserves_arguments_and_unicode_working_directory() {
    let mut request = request("args");
    request
        .args
        .extend(["arg with spaces".into(), "ação ☂".into()]);
    let cwd = request.working_dir.clone();

    match execute_case(&request) {
        ProcessOutcome::Completed { stdout, status, .. } => {
            assert_eq!(status, 0);
            let output = String::from_utf8(stdout).unwrap();
            assert!(output.contains(&cwd.to_string_lossy().to_string()));
            assert!(output.contains("arg with spaces\nação ☂"));
        }
        other => panic!("expected completed process, got {other:?}"),
    }
    let _ = fs::remove_dir_all(cwd);
}

#[test]
fn writes_stdin_and_captures_both_output_streams_and_exit_status() {
    let mut stdin_request = request("stdin");
    stdin_request.stdin = "entrada de teste\n".as_bytes().to_vec();
    let cwd = stdin_request.working_dir.clone();
    match execute_case(&stdin_request) {
        ProcessOutcome::Completed { stdout, status, .. } => {
            assert_eq!(status, 0);
            assert_eq!(stdout, b"entrada de teste\n");
        }
        other => panic!("expected completed process, got {other:?}"),
    }
    let _ = fs::remove_dir_all(cwd);

    let mut streams_request = request("streams");
    streams_request.max_output_bytes = 64;
    let cwd = streams_request.working_dir.clone();
    match execute_case(&streams_request) {
        ProcessOutcome::Completed {
            stdout,
            stderr,
            status,
            ..
        } => {
            assert_eq!(status, 7);
            assert_eq!(stdout, b"standard output");
            assert_eq!(stderr, b"standard error");
        }
        other => panic!("expected completed process, got {other:?}"),
    }
    let _ = fs::remove_dir_all(cwd);
}

#[test]
fn kills_timed_out_child() {
    let mut request = request("sleep");
    request.timeout = Duration::from_millis(80);
    let cwd = request.working_dir.clone();

    let result = execute_case(&request);

    assert!(matches!(result, ProcessOutcome::TimedOut { .. }));
    let _ = fs::remove_dir_all(cwd);
}

#[test]
fn bounds_stream_drain_when_descendant_keeps_pipe_open() {
    let mut request = request("spawn-holder");
    request.timeout = Duration::from_millis(100);
    let cwd = request.working_dir.clone();
    let started = std::time::Instant::now();

    let result = execute_case(&request);
    let elapsed = started.elapsed();

    assert!(
        elapsed < Duration::from_millis(750),
        "executor waited {elapsed:?} for an inherited output pipe"
    );
    assert!(
        matches!(result, ProcessOutcome::OutputDrainTimedOut { .. }),
        "expected bounded output-drain timeout, got {result:?}"
    );
    let _ = fs::remove_dir_all(cwd);
}

#[test]
fn stops_child_at_output_cap() {
    let mut request = request("flood");
    request.max_output_bytes = 128;
    let cwd = request.working_dir.clone();

    let result = execute_case(&request);

    match result {
        ProcessOutcome::OutputLimitExceeded { stdout, .. } => assert!(stdout.len() <= 128),
        other => panic!("expected output cap, got {other:?}"),
    }
    let _ = fs::remove_dir_all(cwd);
}

#[test]
fn reports_a_readable_launch_failure() {
    let mut request = request("stdin");
    request.executable = request.working_dir.join("missing executable");
    let cwd = request.working_dir.clone();

    match execute_case(&request) {
        ProcessOutcome::LaunchFailed { error } => assert!(!error.is_empty()),
        other => panic!("expected launch failure, got {other:?}"),
    }
    let _ = fs::remove_dir_all(cwd);
}
