use std::fs;
use std::path::Path;

fn suite_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn normalize_line_endings(contents: &str) -> String {
    contents.replace("\r\n", "\n")
}

fn workflow(name: &str) -> String {
    let contents = fs::read_to_string(suite_root().join(".github/workflows").join(name)).unwrap();
    normalize_line_endings(&contents)
}

fn check_read_only_permissions(contents: &str) -> Result<(), String> {
    let contents = normalize_line_endings(contents);
    if !contents.contains("permissions:\n  contents: read") {
        return Err("workflow must declare contents: read".into());
    }
    let permission_block = contents
        .split_once("permissions:")
        .ok_or("workflow permissions are missing")?
        .1
        .lines()
        .skip_while(|line| line.trim().is_empty())
        .take_while(|line| line.starts_with(' '))
        .collect::<Vec<_>>()
        .join("\n");
    let grants_write = permission_block.lines().any(|line| {
        line.split_once(':')
            .is_some_and(|(_, permission)| permission.trim() == "write")
    });
    if grants_write || contents.contains("secrets:") || contents.contains("secrets.") {
        return Err("workflow cannot grant write permissions or pass secrets".into());
    }
    Ok(())
}

fn check_reusable_inputs(contents: &str) -> Result<(), String> {
    for input in ["profile", "suite_ref"] {
        let section = contents
            .split_once("workflow_call:")
            .ok_or("workflow_call trigger is missing")?
            .1
            .split_once("permissions:")
            .ok_or("permissions section is missing")?
            .0;
        let input_block = section
            .split_once("inputs:")
            .ok_or("workflow_call inputs are missing")?
            .1;
        let definition = input_block
            .split_once(&format!("\n      {input}:"))
            .map(|(_, tail)| tail)
            .or_else(|| input_block.strip_prefix(&format!("\n      {input}:")))
            .ok_or_else(|| format!("required input {input} is missing"))?;
        let first = definition.lines().take(4).collect::<Vec<_>>().join("\n");
        if !first.contains("required: true") || !first.contains("type: string") {
            return Err(format!("input {input} must be a required string"));
        }
    }
    Ok(())
}

fn check_develop_caller(contents: &str) -> Result<(), String> {
    if !contents.contains("pull_request:\n    branches: [develop]")
        || !contents.contains("push:\n    branches: [develop]")
    {
        return Err("caller must run on develop pull requests and pushes".into());
    }
    if contents.contains("branches: [main]") {
        return Err("caller must not trigger on main".into());
    }
    check_read_only_permissions(contents)
}

#[test]
fn reusable_workflow_requires_profile_and_immutable_suite_ref() {
    let contents = workflow("reusable-profile.yml");
    check_reusable_inputs(&contents).unwrap();
    check_read_only_permissions(&contents).unwrap();
    assert!(contents.contains("ref: ${{ inputs.suite_ref }}"));
}

#[test]
fn contract_rejects_missing_reusable_input() {
    let invalid = "on:\n  workflow_call:\n    inputs:\n      profile:\n        required: true\n        type: string\npermissions:\n  contents: read\n";
    assert!(check_reusable_inputs(invalid).is_err());
}

#[test]
fn contract_rejects_main_trigger_and_write_permission() {
    let main_caller = "on:\n  pull_request:\n    branches: [main]\n  push:\n    branches: [develop]\npermissions:\n  contents: read\n";
    let write_caller = "on:\n  pull_request:\n    branches: [develop]\n  push:\n    branches: [develop]\npermissions:\n  contents: write\n";
    let other_write_permission = "permissions:\n  contents: read\n  issues: write\n";
    let inherited_secrets = "permissions:\n  contents: read\nsecrets: inherit\n";
    assert!(check_develop_caller(main_caller).is_err());
    assert!(check_develop_caller(write_caller).is_err());
    assert!(check_read_only_permissions(other_write_permission).is_err());
    assert!(check_read_only_permissions(inherited_secrets).is_err());
}

#[test]
fn workflow_contract_input_normalizes_windows_line_endings() {
    let contents = normalize_line_endings("on:\r\n  push:\r\n    branches: [main]\r\n");
    assert_eq!(contents, "on:\n  push:\n    branches: [main]\n");
}

#[test]
fn read_only_permission_contract_accepts_windows_line_endings() {
    let windows_contents = workflow("ci.yml").replace('\n', "\r\n");
    check_read_only_permissions(&windows_contents).unwrap();
}

#[test]
fn central_workflows_are_read_only_and_full_matrix_runs_new_profiles() {
    for name in ["ci.yml", "reusable-profile.yml", "full-suite.yml"] {
        check_read_only_permissions(&workflow(name)).unwrap();
    }
    let full_suite = workflow("full-suite.yml");
    let mut profiles: Vec<_> = fs::read_dir(suite_root().join("profiles"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "toml")
        })
        .collect();
    profiles.sort();
    assert_eq!(
        full_suite.matches("\n          - profile: ").count(),
        profiles.len()
    );
    for path in profiles {
        let profile = path.file_stem().unwrap().to_string_lossy();
        let profile_text = fs::read_to_string(
            suite_root()
                .join("profiles")
                .join(format!("{profile}.toml")),
        )
        .unwrap();
        let config: toml::Value = toml::from_str(&profile_text).unwrap();
        let repository = config["repository"].as_str().unwrap();
        let default_branch = config["default_branch"].as_str().unwrap();
        let block = full_suite
            .split_once(&format!("- profile: {profile}\n"))
            .map(|(_, rest)| rest.split("\n          - profile:").next().unwrap())
            .unwrap_or_else(|| panic!("profile {profile} is missing from full-suite matrix"));
        assert!(block.contains(&format!("repository: {repository}\n")));
        assert!(block.contains(&format!("default_branch: {default_branch}\n")));
    }
    for profile in ["glossa", "robot-karol", "karel"] {
        let block = full_suite
            .split_once(&format!("- profile: {profile}\n"))
            .map(|(_, rest)| rest.split("\n          - profile:").next().unwrap())
            .unwrap_or_else(|| panic!("profile {profile} is missing from full-suite matrix"));
        assert!(block.lines().any(|line| line.trim() == "status: active"));
    }
    assert!(full_suite.contains("if: matrix.status == 'active'"));
    assert!(full_suite.contains("schedule:"));
    assert!(full_suite.contains("workflow_dispatch:"));
}
