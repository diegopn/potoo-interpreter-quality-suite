use crate::expectations::CaseResult;
use crate::model::{GateMode, ProfileStatus};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfileRunStatus {
    Pending,
    Passed,
    Failed,
}

#[derive(Clone, Debug)]
pub struct ProfileResult {
    pub profile_id: String,
    pub gate: GateMode,
    pub status: ProfileRunStatus,
    pub cases: Vec<CaseResult>,
}

impl ProfileResult {
    pub fn new(
        profile_id: &str,
        profile_status: ProfileStatus,
        gate: GateMode,
        cases: Vec<CaseResult>,
    ) -> Self {
        let status = if profile_status == ProfileStatus::Pending {
            ProfileRunStatus::Pending
        } else if cases.iter().all(|case| case.passed) {
            ProfileRunStatus::Passed
        } else {
            ProfileRunStatus::Failed
        };
        Self {
            profile_id: profile_id.into(),
            gate,
            status,
            cases,
        }
    }

    pub fn add_case(&mut self, case: CaseResult) {
        if !case.passed && self.status != ProfileRunStatus::Pending {
            self.status = ProfileRunStatus::Failed;
        }
        self.cases.push(case);
    }

    pub fn exit_code(&self) -> i32 {
        i32::from(self.status == ProfileRunStatus::Failed && self.gate == GateMode::Blocking)
    }
}

pub fn render_summary(result: &ProfileResult) -> String {
    if result.status == ProfileRunStatus::Pending {
        return format!("{}: PENDING (no executable profile)", result.profile_id);
    }
    let passed = result.cases.iter().filter(|case| case.passed).count();
    let failed = result.cases.len() - passed;
    let mut lines = vec![format!(
        "{}: {:?} — {passed} passed, {failed} failed (gate: {:?})",
        result.profile_id, result.status, result.gate
    )];
    for case in &result.cases {
        if case.passed {
            lines.push(format!(
                "PASS {} [{}] {} ms",
                case.id, case.feature, case.duration_ms
            ));
        } else {
            lines.push(format!(
                "FAIL {} [{}] {} ms: {}\n  command: {}\n  expected: {}\n  actual: {}",
                case.id,
                case.feature,
                case.duration_ms,
                case.detail,
                case.command,
                case.expected,
                case.actual
            ));
        }
    }
    lines.join("\n")
}
