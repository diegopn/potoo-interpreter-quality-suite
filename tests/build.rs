use std::path::{Path, PathBuf};
use std::{
    fs,
    sync::atomic::{AtomicUsize, Ordering},
};

use potoo_interpreter_quality_suite::build::{BuildArtifact, build_profile, cargo_arguments};
use potoo_interpreter_quality_suite::model::{GateMode, InputMode, Profile, ProfileStatus};

fn fixture_profile(binary: &str) -> Profile {
    Profile {
        id: "mini".into(),
        repository: "mini-interpreter".into(),
        default_branch: "main".into(),
        status: ProfileStatus::Active,
        gate: GateMode::Advisory,
        manifest_path: Some("Cargo.toml".into()),
        package: Some("mini-interpreter".into()),
        binary: Some(binary.into()),
        source_extension: "mini".into(),
        source_args: vec!["{source}".into()],
        input_mode: InputMode::Stdin,
        timeout_ms: 1000,
        max_output_bytes: 4096,
    }
}

fn fixture_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini-interpreter")
}

fn fixture_copy() -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!(
        "potoo suíte build space {} {}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(root.join("src")).unwrap();
    for file in ["Cargo.toml", "Cargo.lock"] {
        fs::copy(fixture_path().join(file), root.join(file)).unwrap();
    }
    fs::copy(fixture_path().join("src/main.rs"), root.join("src/main.rs")).unwrap();
    root
}

#[test]
fn constructs_cargo_arguments_without_shell_interpolation() {
    let profile = fixture_profile("mini-interpreter");
    let args = cargo_arguments(&profile, &fixture_path()).unwrap();
    let args: Vec<String> = args
        .iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    assert!(
        args.windows(2)
            .any(|pair| pair == ["--package", "mini-interpreter"])
    );
    assert!(
        args.windows(2)
            .any(|pair| pair == ["--bin", "mini-interpreter"])
    );
    assert!(
        args.iter()
            .any(|arg| arg == "--message-format=json-render-diagnostics")
    );
}

#[test]
fn discovers_executable_from_cargo_json_artifact() {
    let checkout = fixture_copy();
    let artifact = build_profile(&fixture_profile("mini-interpreter"), &checkout).unwrap();
    assert!(artifact.executable.exists());
    assert!(
        artifact
            .executable
            .to_string_lossy()
            .contains("potoo suíte build space")
    );
    #[cfg(windows)]
    assert_eq!(
        artifact.executable.extension().and_then(|ext| ext.to_str()),
        Some("exe")
    );
    let _ = fs::remove_dir_all(checkout);
}

#[test]
fn includes_cargo_diagnostics_when_build_fails() {
    let error = build_profile(&fixture_profile("missing-binary"), &fixture_path()).unwrap_err();
    assert!(error.to_string().contains("missing-binary"));
}

#[allow(dead_code)]
fn artifact_is_path_based(_: BuildArtifact) {}
