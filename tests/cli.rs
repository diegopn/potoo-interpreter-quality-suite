use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{
    fs,
    sync::atomic::{AtomicUsize, Ordering},
};

const CLI: &str = env!("CARGO_BIN_EXE_potoo-interpreter-quality-suite");

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "potoo-suite-cli-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture_project() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini-interpreter")
}

fn create_registry(root: &Path, expected_stdout: &str) {
    fs::create_dir_all(root.join("profiles")).unwrap();
    fs::create_dir_all(root.join("cases/mini/basic-output")).unwrap();
    fs::write(
        root.join("profiles/mini.toml"),
        format!(
            r#"
id = "mini"
repository = "mini-interpreter"
default_branch = "main"
status = "active"
gate = "advisory"
manifest_path = "Cargo.toml"
package = "mini-interpreter"
binary = "mini-interpreter"
source_extension = "mini"
source_args = ["{{source}}"]
input_mode = "stdin"
timeout_ms = 2000
max_output_bytes = 4096
"#
        ),
    )
    .unwrap();
    fs::write(
        root.join("cases/mini/basic-output/case.toml"),
        format!(
            r#"
id = "basic-output"
feature = "output"
source_file = "program.mini"
expected_stdout = {expected_stdout:?}
"#
        ),
    )
    .unwrap();
    fs::write(
        root.join("cases/mini/basic-output/program.mini"),
        "fixture source\n",
    )
    .unwrap();
}

fn run(args: &[&str]) -> Output {
    Command::new(CLI).args(args).output().unwrap()
}

#[test]
fn profiles_lists_runnable_mapler_and_active_karel() {
    let output = run(&["profiles"]);
    assert!(output.status.success());
    let listing = String::from_utf8(output.stdout).unwrap();
    assert!(listing.contains("mapler"));
    assert!(listing.contains("karel"));
    assert!(listing.contains("karel\tactive\tblocking"));
}

#[test]
fn validate_reports_invalid_configuration_context() {
    let root = TestDir::new();
    fs::create_dir_all(root.path().join("profiles")).unwrap();
    fs::write(
        root.path().join("profiles/broken.toml"),
        "id = \"broken\"\n",
    )
    .unwrap();

    let output = run(&["validate", "--root", root.path().to_str().unwrap()]);

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("broken.toml"));
}

#[test]
fn local_run_builds_interpreter_and_reports_case() {
    let root = TestDir::new();
    create_registry(root.path(), "fixture output\n");
    let output = run(&[
        "run",
        "--profile",
        "mini",
        "--project",
        fixture_project().to_str().unwrap(),
        "--root",
        root.path().to_str().unwrap(),
    ]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("PASS basic-output"));
}

#[test]
fn advisory_failures_are_reported_without_failing_command() {
    let root = TestDir::new();
    create_registry(root.path(), "wrong output\n");
    let output = run(&[
        "run",
        "--profile",
        "mini",
        "--project",
        fixture_project().to_str().unwrap(),
        "--root",
        root.path().to_str().unwrap(),
    ]);
    assert!(output.status.success());
    let summary = String::from_utf8_lossy(&output.stdout);
    assert!(summary.contains("FAIL basic-output"));
    assert!(summary.contains("expected:"));
    assert!(summary.contains("actual:"));
}

#[test]
fn blocking_failures_fail_the_command() {
    let root = TestDir::new();
    create_registry(root.path(), "wrong output\n");
    let path = root.path().join("profiles/mini.toml");
    let profile = fs::read_to_string(&path)
        .unwrap()
        .replace("gate = \"advisory\"", "gate = \"blocking\"");
    fs::write(path, profile).unwrap();
    let output = run(&[
        "run",
        "--profile",
        "mini",
        "--project",
        fixture_project().to_str().unwrap(),
        "--root",
        root.path().to_str().unwrap(),
    ]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("FAIL basic-output"));
}

#[test]
fn pending_profile_does_not_try_to_build_project() {
    let root = TestDir::new();
    fs::create_dir_all(root.path().join("profiles")).unwrap();
    fs::write(
        root.path().join("profiles/karel.toml"),
        r#"
id = "karel"
repository = "potoo-karel-interpreter"
default_branch = "main"
status = "pending"
gate = "advisory"
source_extension = "karel"
source_args = []
input_mode = "none"
timeout_ms = 1000
max_output_bytes = 4096
"#,
    )
    .unwrap();

    let output = run(&[
        "run",
        "--profile",
        "karel",
        "--project",
        "/path/that/does/not/exist",
        "--root",
        root.path().to_str().unwrap(),
    ]);

    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("PENDING"));
}
