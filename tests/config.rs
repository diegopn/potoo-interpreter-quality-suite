use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use potoo_interpreter_quality_suite::config::{load_registry, validate_registry};

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "potoo-suite-config-{}-{}",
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

fn write_profile(root: &Path, file: &str, contents: &str) {
    let profiles = root.join("profiles");
    fs::create_dir_all(&profiles).unwrap();
    fs::write(profiles.join(file), contents).unwrap();
}

const VALID: &str = r#"
id = "mapler"
repository = "potoo-portugol-mapler-interpreter"
default_branch = "main"
status = "active"
gate = "advisory"
manifest_path = "Cargo.toml"
package = "potoo-mapler-interpreter"
binary = "potoo-mapler"
source_extension = "mapler"
source_args = ["{source}"]
input_mode = "stdin"
timeout_ms = 1000
max_output_bytes = 4096
"#;

#[test]
fn loads_active_and_pending_profiles() {
    let temp = TestDir::new();
    write_profile(temp.path(), "mapler.toml", VALID);
    write_profile(
        temp.path(),
        "pending.toml",
        r#"
id = "pending-fixture"
repository = "pending-fixture"
default_branch = "main"
status = "pending"
gate = "advisory"
source_extension = "pending"
source_args = []
input_mode = "none"
timeout_ms = 1000
max_output_bytes = 4096
"#,
    );

    let registry = load_registry(temp.path()).unwrap();

    assert_eq!(registry.profiles.len(), 2);
    assert!(validate_registry(&registry).is_ok());
}

#[test]
fn rejects_missing_fields_with_file_context() {
    let temp = TestDir::new();
    write_profile(temp.path(), "broken.toml", "id = \"broken\"\n");

    let error = load_registry(temp.path()).unwrap_err().to_string();

    assert!(error.contains("broken.toml"));
    assert!(error.contains("missing field"));
}

#[test]
fn rejects_duplicate_ids() {
    let temp = TestDir::new();
    write_profile(temp.path(), "one.toml", VALID);
    write_profile(
        temp.path(),
        "two.toml",
        &VALID.replace(
            "repository = \"potoo-portugol-mapler-interpreter\"",
            "repository = \"other-interpreter\"",
        ),
    );

    let registry = load_registry(temp.path()).unwrap();

    let errors = validate_registry(&registry).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|issue| issue.message.contains("duplicate profile id"))
    );
}

#[test]
fn rejects_path_traversal_and_zero_limits() {
    let temp = TestDir::new();
    write_profile(
        temp.path(),
        "unsafe.toml",
        &VALID
            .replace("Cargo.toml", "../Cargo.toml")
            .replace("timeout_ms = 1000", "timeout_ms = 0"),
    );

    let registry = load_registry(temp.path()).unwrap();

    let errors = validate_registry(&registry).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|issue| issue.message.contains("must be relative"))
    );
    assert!(
        errors
            .iter()
            .any(|issue| issue.message.contains("timeout_ms must be positive"))
    );
}
