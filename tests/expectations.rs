use std::path::PathBuf;
use std::time::Duration;

use potoo_interpreter_quality_suite::executor::{OutputStream, ProcessOutcome};
use potoo_interpreter_quality_suite::expectations::evaluate_case;
use potoo_interpreter_quality_suite::model::{
    CaseSpec, ExpectedOutcome, ExpectedOutputStream, StderrMatcher,
};

fn case() -> CaseSpec {
    CaseSpec {
        id: "diagnostic-line".into(),
        feature: "syntax diagnostics".into(),
        source_file: "program.mapler".into(),
        provenance: None,
        args: vec![],
        stdin: String::new(),
        expected_exit_code: 2,
        expected_outcome: ExpectedOutcome::Completed,
        expected_output_stream: None,
        expected_stdout: None,
        stderr_matcher: Some(StderrMatcher::Diagnostic {
            category: Some("syntax".into()),
            line: Some(3),
            column: Some(5),
            message_contains: Some("unexpected token".into()),
        }),
        timeout_ms: None,
        max_output_bytes: None,
    }
}

fn completed(stdout: Vec<u8>, stderr: Vec<u8>, status: i32, working_dir: &str) -> ProcessOutcome {
    ProcessOutcome::Completed {
        status,
        stdout,
        stderr,
        duration: Duration::from_millis(7),
        working_dir: PathBuf::from(working_dir),
    }
}

#[test]
fn compares_exit_stdout_and_diagnostic_fields() {
    let result = evaluate_case(
        &case(),
        &completed(
            vec![],
            b"syntax error at line: 3 column: 5: unexpected token".to_vec(),
            2,
            "/tmp/case-1",
        ),
    );
    assert!(result.passed, "{}", result.detail);
}

#[test]
fn reports_stdout_mismatch() {
    let result = evaluate_case(
        &case(),
        &completed(b"unexpected".to_vec(), vec![], 2, "/tmp/case-1"),
    );
    assert!(!result.passed);
    assert!(result.detail.contains("stdout"));
}

#[test]
fn normalizes_case_working_directory_in_diagnostics() {
    let mut expected = case();
    expected.stderr_matcher = Some(StderrMatcher::Contains {
        value: "<TEMP>/program.mapler".into(),
    });
    let result = evaluate_case(
        &expected,
        &completed(
            vec![],
            "error in /tmp/potoo case é/program.mapler"
                .as_bytes()
                .to_vec(),
            2,
            "/tmp/potoo case é",
        ),
    );
    assert!(result.passed, "{}", result.detail);
}

#[test]
fn reports_invalid_utf8_without_panicking() {
    let result = evaluate_case(
        &case(),
        &completed(vec![], vec![0xff, 0xfe], 2, "/tmp/case-1"),
    );
    assert!(!result.passed);
    assert!(result.detail.contains("invalid UTF-8"));
}

#[test]
fn timeout_and_output_limit_are_failures() {
    let timed_out = ProcessOutcome::TimedOut {
        stdout: vec![],
        stderr: vec![],
        duration: Duration::from_secs(2),
        working_dir: PathBuf::from("/tmp/case"),
    };
    let capped = ProcessOutcome::OutputLimitExceeded {
        stream: OutputStream::Stdout,
        stdout: b"lots".to_vec(),
        stderr: vec![],
        duration: Duration::from_millis(4),
        working_dir: PathBuf::from("/tmp/case"),
    };
    assert!(!evaluate_case(&case(), &timed_out).passed);
    assert!(!evaluate_case(&case(), &capped).passed);
}

#[test]
fn timeout_and_output_limit_can_be_expected_case_results() {
    let mut timeout_case = case();
    timeout_case.expected_outcome = ExpectedOutcome::TimedOut;
    assert!(
        evaluate_case(
            &timeout_case,
            &ProcessOutcome::TimedOut {
                stdout: vec![],
                stderr: vec![],
                duration: Duration::from_millis(250),
                working_dir: PathBuf::from("/tmp/case")
            }
        )
        .passed
    );

    let mut output_case = case();
    output_case.expected_outcome = ExpectedOutcome::OutputLimitExceeded;
    output_case.expected_output_stream = Some(ExpectedOutputStream::Stdout);
    assert!(
        evaluate_case(
            &output_case,
            &ProcessOutcome::OutputLimitExceeded {
                stream: OutputStream::Stdout,
                stdout: b"full".to_vec(),
                stderr: vec![],
                duration: Duration::from_millis(4),
                working_dir: PathBuf::from("/tmp/case")
            }
        )
        .passed
    );
}

#[test]
fn exact_stderr_matcher_is_supported() {
    let mut expected = case();
    expected.stderr_matcher = Some(StderrMatcher::Exact {
        value: "exact".into(),
    });
    assert!(
        evaluate_case(
            &expected,
            &completed(vec![], b"exact".to_vec(), 2, "/tmp/case")
        )
        .passed
    );
}
