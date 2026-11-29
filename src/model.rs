use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProfileStatus {
    Active,
    Pending,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GateMode {
    Advisory,
    Blocking,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum InputMode {
    None,
    Stdin,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExpectedOutcome {
    #[default]
    Completed,
    TimedOut,
    OutputLimitExceeded,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExpectedOutputStream {
    Stdout,
    Stderr,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub id: String,
    pub repository: String,
    pub default_branch: String,
    pub status: ProfileStatus,
    pub gate: GateMode,
    #[serde(default)]
    pub manifest_path: Option<String>,
    #[serde(default)]
    pub package: Option<String>,
    #[serde(default)]
    pub binary: Option<String>,
    pub source_extension: String,
    #[serde(default)]
    pub source_args: Vec<String>,
    pub input_mode: InputMode,
    pub timeout_ms: u64,
    pub max_output_bytes: usize,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaseSpec {
    pub id: String,
    pub feature: String,
    pub source_file: String,
    #[serde(default)]
    pub provenance: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub stdin: String,
    #[serde(default = "default_exit_code")]
    pub expected_exit_code: i32,
    #[serde(default)]
    pub expected_outcome: ExpectedOutcome,
    #[serde(default)]
    pub expected_output_stream: Option<ExpectedOutputStream>,
    #[serde(default)]
    pub expected_stdout: Option<String>,
    #[serde(default)]
    pub stderr_matcher: Option<StderrMatcher>,
    #[serde(default)]
    pub timeout_ms: Option<u64>,
    #[serde(default)]
    pub max_output_bytes: Option<usize>,
}

fn default_exit_code() -> i32 {
    0
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum StderrMatcher {
    Exact {
        value: String,
    },
    Contains {
        value: String,
    },
    Diagnostic {
        #[serde(default)]
        category: Option<String>,
        #[serde(default)]
        line: Option<u32>,
        #[serde(default)]
        column: Option<u32>,
        #[serde(default)]
        message_contains: Option<String>,
    },
}

#[derive(Clone, Debug, Default)]
pub struct ExpectedResult {
    pub outcome: ExpectedOutcome,
    pub exit_code: i32,
    pub stdout: Option<String>,
    pub stderr_matcher: Option<StderrMatcher>,
    pub output_stream: Option<ExpectedOutputStream>,
}

impl CaseSpec {
    pub fn expected_result(&self) -> ExpectedResult {
        ExpectedResult {
            outcome: self.expected_outcome.clone(),
            exit_code: self.expected_exit_code,
            stdout: self.expected_stdout.clone(),
            stderr_matcher: self.stderr_matcher.clone(),
            output_stream: self.expected_output_stream,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Registry {
    pub profiles: Vec<Profile>,
}
