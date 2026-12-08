use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::model::CaseSpec;

pub(crate) fn load_cases(
    root: &Path,
    profile_id: &str,
) -> Result<Vec<(PathBuf, CaseSpec)>, String> {
    let cases_root = root.join("cases").join(profile_id);
    let mut manifests = Vec::new();
    collect_case_manifests(&cases_root, &mut manifests)?;
    manifests.sort();
    let mut cases = Vec::new();
    for manifest in manifests {
        let contents = fs::read_to_string(&manifest)
            .map_err(|error| format!("cannot read {}: {error}", manifest.display()))?;
        let case: CaseSpec = toml::from_str(&contents)
            .map_err(|error| format!("{}: {error}", manifest.display()))?;
        let source_relative = Path::new(&case.source_file);
        if source_relative.is_absolute()
            || source_relative.components().any(|part| {
                matches!(
                    part,
                    Component::ParentDir | Component::RootDir | Component::Prefix(_)
                )
            })
        {
            return Err(format!(
                "{}: source_file must stay inside its case directory",
                manifest.display()
            ));
        }
        let case_dir = manifest
            .parent()
            .ok_or_else(|| format!("invalid case path {}", manifest.display()))?;
        if !case_dir.join(source_relative).is_file() {
            return Err(format!(
                "{}: missing source fixture {}",
                manifest.display(),
                source_relative.display()
            ));
        }
        if case.timeout_ms == Some(0) || case.max_output_bytes == Some(0) {
            return Err(format!(
                "{}: case limits must be positive",
                manifest.display()
            ));
        }
        cases.push((case_dir.to_path_buf(), case));
    }
    Ok(cases)
}

fn collect_case_manifests(directory: &Path, result: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(directory)
        .map_err(|error| format!("cannot read {}: {error}", directory.display()))?;
    for entry in entries {
        let path = entry
            .map_err(|error| format!("cannot list {}: {error}", directory.display()))?
            .path();
        if path.is_dir() {
            collect_case_manifests(&path, result)?;
        } else if path.file_name().is_some_and(|name| name == "case.toml") {
            result.push(path);
        }
    }
    Ok(())
}
