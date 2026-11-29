use potoo_interpreter_quality_suite::expectations::CaseResult;
use potoo_interpreter_quality_suite::model::{GateMode, ProfileStatus};
use potoo_interpreter_quality_suite::report::{ProfileResult, ProfileRunStatus, render_summary};

#[test]
fn advisory_failure_is_visible_without_failing_check() {
    let mut result =
        ProfileResult::new("mapler", ProfileStatus::Active, GateMode::Advisory, vec![]);
    result.add_case(CaseResult {
        id: "bad".into(),
        feature: "output".into(),
        command: "interpreter program".into(),
        passed: false,
        duration_ms: 8,
        expected: "x".into(),
        actual: "y".into(),
        detail: "mismatch".into(),
    });
    assert_eq!(result.exit_code(), 0);
    assert_eq!(result.status, ProfileRunStatus::Failed);
    assert!(render_summary(&result).contains("bad"));
}

#[test]
fn blocking_failure_returns_nonzero_and_summary_has_case_details() {
    let mut result =
        ProfileResult::new("mapler", ProfileStatus::Active, GateMode::Blocking, vec![]);
    result.add_case(CaseResult {
        id: "hello-world".into(),
        feature: "output".into(),
        command: "interpreter program".into(),
        passed: false,
        duration_ms: 8,
        expected: "stdout: Hello".into(),
        actual: "stdout: Bye".into(),
        detail: "stdout did not match".into(),
    });
    assert_eq!(result.exit_code(), 1);
    let summary = render_summary(&result);
    assert!(summary.contains("hello-world"));
    assert!(summary.contains("output"));
    assert!(summary.contains("expected"));
    assert!(summary.contains("actual"));
    assert!(summary.contains("command"));
}

#[test]
fn pending_profile_is_not_counted_as_passed_or_run() {
    let result = ProfileResult::new("karel", ProfileStatus::Pending, GateMode::Advisory, vec![]);
    assert_eq!(result.status, ProfileRunStatus::Pending);
    assert_eq!(result.exit_code(), 0);
    assert!(render_summary(&result).contains("PENDING"));
}
