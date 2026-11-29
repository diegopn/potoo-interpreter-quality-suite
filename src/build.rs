use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::model::Profile;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildArtifact {
    pub executable: PathBuf,
}

#[derive(Debug)]
pub struct BuildError(String);

impl fmt::Display for BuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for BuildError {}

pub fn cargo_arguments(profile: &Profile, checkout: &Path) -> Result<Vec<OsString>, BuildError> {
    let manifest = profile
        .manifest_path
        .as_deref()
        .ok_or_else(|| BuildError(format!("profile {} has no Cargo manifest", profile.id)))?;
    let package = profile
        .package
        .as_deref()
        .ok_or_else(|| BuildError(format!("profile {} has no Cargo package", profile.id)))?;
    let binary = profile
        .binary
        .as_deref()
        .ok_or_else(|| BuildError(format!("profile {} has no binary target", profile.id)))?;
    Ok(vec![
        "build".into(),
        "--locked".into(),
        "--manifest-path".into(),
        checkout.join(manifest).into_os_string(),
        "--package".into(),
        package.into(),
        "--bin".into(),
        binary.into(),
        "--message-format=json-render-diagnostics".into(),
    ])
}

pub fn build_profile(profile: &Profile, checkout: &Path) -> Result<BuildArtifact, BuildError> {
    let args = cargo_arguments(profile, checkout)?;
    let output = Command::new("cargo")
        .args(args)
        .current_dir(checkout)
        .output()
        .map_err(|error| BuildError(format!("could not launch cargo: {error}")))?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !output.status.success() {
        return Err(BuildError(format!(
            "cargo build failed for profile {} ({}):\n{}{}",
            profile.id, output.status, stdout, stderr
        )));
    }

    let wanted = profile.binary.as_deref().unwrap_or_default();
    let executable = stdout
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .find(|message| {
            message.get("reason").and_then(|value| value.as_str()) == Some("compiler-artifact")
                && message
                    .pointer("/target/name")
                    .and_then(|value| value.as_str())
                    == Some(wanted)
                && message
                    .pointer("/target/kind")
                    .and_then(|value| value.as_array())
                    .is_some_and(|kinds| kinds.iter().any(|kind| kind.as_str() == Some("bin")))
        })
        .and_then(|message| {
            message
                .get("executable")
                .and_then(|value| value.as_str())
                .map(PathBuf::from)
        });

    executable.map(|executable| BuildArtifact { executable }).ok_or_else(|| {
        BuildError(format!("cargo built profile {} but did not report binary target {wanted:?}; stderr: {stderr}", profile.id))
    })
}
