use serde::Deserialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
struct Coverage {
    supported: Vec<String>,
}

#[derive(Deserialize)]
struct Profile {
    input_mode: String,
    status: String,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    feature: String,
    source_file: String,
    #[serde(default)]
    stdin: String,
    provenance: Option<String>,
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn find_manifests(directory: &Path, output: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                find_manifests(&path, output);
            } else if path.file_name().is_some_and(|name| name == "case.toml") {
                output.push(path);
            }
        }
    }
}

#[test]
fn each_supported_feature_has_a_provenance_linked_case_and_inputs_are_exercised() {
    let root = root();
    let mut profile_files: Vec<_> = fs::read_dir(root.join("profiles"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "toml")
        })
        .collect();
    profile_files.sort();
    let mut problems = Vec::new();
    for profile_path in profile_files {
        let profile = profile_path.file_stem().unwrap().to_string_lossy();
        let profile_text = fs::read_to_string(&profile_path).unwrap_or_default();
        let profile_metadata: Profile = match toml::from_str(&profile_text) {
            Ok(profile) => profile,
            Err(error) => {
                problems.push(format!("{profile}: invalid profile metadata: {error}"));
                continue;
            }
        };
        if profile_metadata.status != "active" {
            continue;
        }
        let coverage_path = root.join("coverage").join(format!("{profile}.toml"));
        let coverage: Coverage = match fs::read_to_string(&coverage_path)
            .and_then(|text| toml::from_str(&text).map_err(std::io::Error::other))
        {
            Ok(coverage) => coverage,
            Err(error) => {
                problems.push(format!("{profile}: missing/invalid coverage: {error}"));
                continue;
            }
        };
        let mut manifests = Vec::new();
        find_manifests(&root.join("cases").join(profile.as_ref()), &mut manifests);
        let cases: Vec<Case> = manifests
            .iter()
            .filter_map(|path| {
                let text = fs::read_to_string(path).ok()?;
                toml::from_str(&text).ok()
            })
            .collect();
        for feature in coverage.supported {
            if !cases.iter().any(|case| case.feature == feature) {
                problems.push(format!(
                    "{profile}: no case for supported feature {feature}"
                ));
            }
        }
        if !cases.iter().any(|case| case.feature == "diagnostics") {
            problems.push(format!(
                "{profile}: missing invalid-source diagnostics case"
            ));
        }
        if profile_metadata.input_mode == "stdin"
            && !cases
                .iter()
                .any(|case| case.feature == "input" && !case.stdin.is_empty())
        {
            problems.push(format!("{profile}: missing stdin case"));
        }
        for case in &cases {
            if case.id.is_empty()
                || case.source_file.is_empty()
                || case.provenance.as_deref().unwrap_or_default().is_empty()
            {
                problems.push(format!("{profile}: case metadata is incomplete"));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn karel_is_registered_as_active_with_runnable_cases() {
    #[derive(Deserialize)]
    struct ActiveProfile {
        status: String,
        binary: String,
    }
    let root = root();
    let profile: ActiveProfile =
        toml::from_str(&fs::read_to_string(root.join("profiles/karel.toml")).unwrap()).unwrap();
    assert_eq!(profile.status, "active");
    assert_eq!(profile.binary, "potoo-karel");
    assert!(root.join("cases/karel").is_dir());
    assert!(root.join("coverage/karel.toml").is_file());
}

#[test]
fn glossa_and_robot_karol_are_registered_as_active_with_runnable_cases() {
    #[derive(Deserialize)]
    struct ActiveProfile {
        id: String,
        status: String,
        binary: String,
    }
    let root = root();
    for (id, binary) in [
        ("glossa", "potoo-glossa"),
        ("robot-karol", "potoo-robot-karol"),
    ] {
        let path = root.join("profiles").join(format!("{id}.toml"));
        let profile: ActiveProfile = toml::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        assert_eq!(profile.id, id);
        assert_eq!(profile.status, "active");
        assert_eq!(profile.binary, binary);
        assert!(root.join("cases").join(id).is_dir());
        assert!(root.join("coverage").join(format!("{id}.toml")).is_file());
    }
}
