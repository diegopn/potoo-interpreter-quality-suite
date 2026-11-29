use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::model::{GateMode, Profile, ProfileStatus, Registry};

#[derive(Debug)]
pub struct ConfigError(String);

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ConfigError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationIssue {
    pub profile_id: String,
    pub message: String,
}

impl Registry {
    pub fn profile(&self, id: &str) -> Option<&Profile> {
        self.profiles.iter().find(|profile| profile.id == id)
    }
}

pub fn load_registry(root: &Path) -> Result<Registry, ConfigError> {
    let profiles_dir = root.join("profiles");
    let entries = fs::read_dir(&profiles_dir)
        .map_err(|error| ConfigError(format!("cannot read {}: {error}", profiles_dir.display())))?;
    let mut files: Vec<PathBuf> = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()
        .map_err(|error| ConfigError(format!("cannot list profiles: {error}")))?;
    files.retain(|path| {
        path.extension()
            .is_some_and(|extension| extension == "toml")
    });
    files.sort();

    let mut profiles = Vec::with_capacity(files.len());
    for path in files {
        let contents = fs::read_to_string(&path)
            .map_err(|error| ConfigError(format!("cannot read {}: {error}", path.display())))?;
        let profile = toml::from_str(&contents)
            .map_err(|error| ConfigError(format!("{}: {error}", path.display())))?;
        profiles.push(profile);
    }
    Ok(Registry { profiles })
}

pub fn validate_registry(registry: &Registry) -> Result<(), Vec<ValidationIssue>> {
    let mut issues = Vec::new();
    let mut ids = std::collections::HashSet::new();
    for profile in &registry.profiles {
        let mut issue = |message: String| {
            issues.push(ValidationIssue {
                profile_id: profile.id.clone(),
                message,
            })
        };
        if profile.id.trim().is_empty() {
            issue("profile id must not be empty".into());
        } else if !ids.insert(profile.id.as_str()) {
            issue(format!("duplicate profile id: {}", profile.id));
        }
        for (name, path) in [("manifest_path", profile.manifest_path.as_deref())] {
            if let Some(path) = path {
                let candidate = Path::new(path);
                if candidate.is_absolute()
                    || candidate.components().any(|component| {
                        matches!(
                            component,
                            Component::ParentDir | Component::RootDir | Component::Prefix(_)
                        )
                    })
                {
                    issue(format!(
                        "{name} must be relative and stay within the checkout"
                    ));
                }
            }
        }
        if profile.timeout_ms == 0 {
            issue("timeout_ms must be positive".into());
        }
        if profile.max_output_bytes == 0 {
            issue("max_output_bytes must be positive".into());
        }
        if profile.status == ProfileStatus::Active
            && (profile.manifest_path.is_none()
                || profile.package.is_none()
                || profile.binary.is_none())
        {
            issue("active profiles require manifest_path, package, and binary".into());
        }
        if profile.status == ProfileStatus::Pending && profile.gate == GateMode::Blocking {
            issue("pending profiles cannot use a blocking gate".into());
        }
        if profile.source_extension.trim().is_empty() {
            issue("source_extension must not be empty".into());
        }
    }
    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}
