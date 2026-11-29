use std::path::Path;
use std::time::Duration;

use crate::executor::{OutputStream, ProcessOutcome};
use crate::model::{CaseSpec, ExpectedOutcome, ExpectedOutputStream, StderrMatcher};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseResult {
    pub id: String,
    pub feature: String,
    pub command: String,
    pub passed: bool,
    pub duration_ms: u128,
    pub expected: String,
    pub actual: String,
    pub detail: String,
}

fn display_bytes(bytes: &[u8]) -> Result<String, String> {
    String::from_utf8(bytes.to_vec()).map_err(|_| {
        let hex = bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<Vec<_>>()
            .join(" ");
        format!("invalid UTF-8 bytes: {hex}")
    })
}

fn normalized(text: &str, working_dir: &Path) -> String {
    let path = working_dir.to_string_lossy();
    let mut result = text.replace(path.as_ref(), "<TEMP>");
    let slash_path = path.replace('\\', "/");
    if slash_path != path {
        result = result.replace(&slash_path, "<TEMP>");
    }
    result
}

fn diagnostic_field_matches(text: &str, label: &str, value: u32) -> bool {
    [
        format!("{label}: {value}"),
        format!("{label}={value}"),
        format!("{label} {value}"),
    ]
    .iter()
    .any(|pattern| text.contains(pattern))
}

fn matches_stderr(matcher: &StderrMatcher, actual: &str) -> bool {
    match matcher {
        StderrMatcher::Exact { value } => actual == value,
        StderrMatcher::Contains { value } => actual.contains(value),
        StderrMatcher::Diagnostic {
            category,
            line,
            column,
            message_contains,
        } => {
            category.as_ref().is_none_or(|value| actual.contains(value))
                && line.is_none_or(|value| diagnostic_field_matches(actual, "line", value))
                && column.is_none_or(|value| diagnostic_field_matches(actual, "column", value))
                && message_contains
                    .as_ref()
                    .is_none_or(|value| actual.contains(value))
        }
    }
}

fn failure(
    case: &CaseSpec,
    expected: String,
    actual: String,
    detail: String,
    duration: Duration,
) -> CaseResult {
    CaseResult {
        id: case.id.clone(),
        feature: case.feature.clone(),
        command: format!("<interpreter> {}", case.source_file),
        passed: false,
        duration_ms: duration.as_millis(),
        expected,
        actual,
        detail,
    }
}

pub fn evaluate_case(case: &CaseSpec, outcome: &ProcessOutcome) -> CaseResult {
    let expected_result = case.expected_result();
    let expected = format!(
        "{:?}, exit code {}",
        expected_result.outcome, expected_result.exit_code
    );
    match outcome {
        ProcessOutcome::Completed {
            status,
            stdout,
            stderr,
            duration,
            working_dir,
        } => {
            if expected_result.outcome != ExpectedOutcome::Completed {
                return failure(
                    case,
                    expected.clone(),
                    format!("completed with exit code {status}"),
                    "process completed, but a different outcome was expected".into(),
                    *duration,
                );
            }
            let stdout_text = match display_bytes(stdout) {
                Ok(text) => normalized(&text, working_dir),
                Err(error) => {
                    return failure(
                        case,
                        format!("{expected}; valid UTF-8 stdout"),
                        error,
                        "stdout contains invalid UTF-8".into(),
                        *duration,
                    );
                }
            };
            let stderr_text = match display_bytes(stderr) {
                Ok(text) => normalized(&text, working_dir),
                Err(error) => {
                    return failure(
                        case,
                        format!("{expected}; valid UTF-8 stderr"),
                        error,
                        "stderr contains invalid UTF-8".into(),
                        *duration,
                    );
                }
            };
            let expected_stdout = expected_result.stdout.as_deref().unwrap_or_default();
            let expected_stdout = normalized(expected_stdout, working_dir);
            let expected_text = format!("{expected}; stdout {expected_stdout:?}");
            let mut problems = Vec::new();
            if *status != expected_result.exit_code {
                problems.push(format!(
                    "exit code expected {}, got {status}",
                    expected_result.exit_code
                ));
            }
            if stdout_text != expected_stdout {
                problems.push("stdout did not match".to_string());
            }
            if let Some(matcher) = &expected_result.stderr_matcher {
                if !matches_stderr(matcher, &stderr_text) {
                    problems.push(format!("stderr did not match {matcher:?}"));
                }
            }
            if problems.is_empty() {
                CaseResult {
                    id: case.id.clone(),
                    feature: case.feature.clone(),
                    command: format!("<interpreter> {}", case.source_file),
                    passed: true,
                    duration_ms: duration.as_millis(),
                    expected: expected_text,
                    actual: format!(
                        "exit code {status}; stdout {stdout_text:?}; stderr {stderr_text:?}"
                    ),
                    detail: "passed".into(),
                }
            } else {
                failure(
                    case,
                    expected_text,
                    format!("exit code {status}; stdout {stdout_text:?}; stderr {stderr_text:?}"),
                    problems.join("; "),
                    *duration,
                )
            }
        }
        ProcessOutcome::TimedOut {
            stdout,
            stderr,
            duration,
            ..
        } => {
            let actual = format!(
                "timed out; stdout {}; stderr {}",
                display_bytes(stdout).unwrap_or_else(|error| error),
                display_bytes(stderr).unwrap_or_else(|error| error)
            );
            if expected_result.outcome == ExpectedOutcome::TimedOut {
                CaseResult {
                    id: case.id.clone(),
                    feature: case.feature.clone(),
                    command: format!("<interpreter> {}", case.source_file),
                    passed: true,
                    duration_ms: duration.as_millis(),
                    expected,
                    actual,
                    detail: "timed out as expected".into(),
                }
            } else {
                failure(
                    case,
                    format!("{expected} within {} ms", case.timeout_ms.unwrap_or(0)),
                    actual,
                    "process timed out unexpectedly".into(),
                    *duration,
                )
            }
        }
        ProcessOutcome::OutputDrainTimedOut {
            status,
            stdout,
            stderr,
            duration,
            ..
        } => failure(
            case,
            format!("child exit {status} and closed output streams"),
            format!(
                "output streams remained open after child exit; stdout {}; stderr {}",
                display_bytes(stdout).unwrap_or_else(|error| error),
                display_bytes(stderr).unwrap_or_else(|error| error)
            ),
            "output drain grace period expired; a descendant may still hold a pipe open".into(),
            *duration,
        ),
        ProcessOutcome::OutputLimitExceeded {
            stream,
            stdout,
            stderr,
            duration,
            ..
        } => {
            let label = match stream {
                OutputStream::Stdout => "stdout",
                OutputStream::Stderr => "stderr",
            };
            let actual = format!(
                "output limit exceeded on {label}; stdout {} bytes; stderr {} bytes",
                stdout.len(),
                stderr.len()
            );
            let expected_stream = match expected_result.output_stream {
                Some(ExpectedOutputStream::Stdout) => Some(OutputStream::Stdout),
                Some(ExpectedOutputStream::Stderr) => Some(OutputStream::Stderr),
                None => None,
            };
            if expected_result.outcome == ExpectedOutcome::OutputLimitExceeded
                && expected_stream.is_none_or(|expected| expected == *stream)
            {
                CaseResult {
                    id: case.id.clone(),
                    feature: case.feature.clone(),
                    command: format!("<interpreter> {}", case.source_file),
                    passed: true,
                    duration_ms: duration.as_millis(),
                    expected,
                    actual,
                    detail: format!("output limit was enforced on {label} as expected"),
                }
            } else {
                failure(
                    case,
                    expected,
                    actual,
                    format!("unexpected output-limit outcome on {label}"),
                    *duration,
                )
            }
        }
        ProcessOutcome::LaunchFailed { error } => failure(
            case,
            expected,
            format!("launch failed: {error}"),
            "could not launch interpreter".into(),
            Duration::ZERO,
        ),
    }
}
