use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::build::{BuildArtifact, build_profile};
use crate::config::{load_registry, validate_registry};
use crate::executor::{RunRequest, execute_case};
use crate::expectations::{CaseResult, evaluate_case};
use crate::model::{CaseSpec, InputMode, Profile, ProfileStatus, Registry};
use crate::report::{ProfileResult, render_summary};

struct Options {
    command: String,
    root: PathBuf,
    profile: Option<String>,
    project: Option<PathBuf>,
}

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Result<Self, String> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let safe_label: String = label
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '-' {
                    c
                } else {
                    '-'
                }
            })
            .collect();
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let unique = NEXT.fetch_add(1, Ordering::Relaxed);
        for attempt in 0..100 {
            let path = std::env::temp_dir().join(format!(
                "potoo-suite-{safe_label}-{}-{nonce}-{unique}-{attempt}",
                std::process::id(),
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(format!("cannot create {}: {error}", path.display())),
            }
        }
        Err(format!(
            "could not allocate a unique temporary directory for case {label:?}"
        ))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn parse_options(args: &[String]) -> Result<Options, String> {
    let Some(command) = args.first() else {
        return Err(
            "usage: potoo-interpreter-quality-suite <validate|profiles|run> [options]".into(),
        );
    };
    if !matches!(command.as_str(), "validate" | "profiles" | "run") {
        return Err(format!(
            "unknown command {command:?}; expected validate, profiles, or run"
        ));
    }
    let mut options = Options {
        command: command.clone(),
        root: PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        profile: None,
        project: None,
    };
    let mut index = 1;
    while index < args.len() {
        let flag = args[index].as_str();
        let value = args
            .get(index + 1)
            .ok_or_else(|| format!("missing value for {flag}"))?;
        match flag {
            "--root" => options.root = PathBuf::from(value),
            "--profile" => options.profile = Some(value.clone()),
            "--project" => options.project = Some(PathBuf::from(value)),
            _ => return Err(format!("unknown option {flag:?}")),
        }
        index += 2;
    }
    if options.command == "run" && (options.profile.is_none() || options.project.is_none()) {
        return Err("run requires --profile <id> and --project <interpreter-checkout>".into());
    }
    Ok(options)
}

fn load_cases(root: &Path, profile_id: &str) -> Result<Vec<(PathBuf, CaseSpec)>, String> {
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

fn validate(root: &Path) -> Result<String, String> {
    let registry = load_registry(root).map_err(|error| error.to_string())?;
    validate_registry(&registry).map_err(|issues| {
        issues
            .into_iter()
            .map(|issue| format!("{}: {}", issue.profile_id, issue.message))
            .collect::<Vec<_>>()
            .join("\n")
    })?;
    let mut count = 0;
    for profile in &registry.profiles {
        if profile.status == ProfileStatus::Active {
            let cases = load_cases(root, &profile.id)?;
            if cases.is_empty() {
                return Err(format!("profile {} has no case manifests", profile.id));
            }
            count += cases.len();
        }
    }
    Ok(format!(
        "valid: {} profiles, {count} cases",
        registry.profiles.len()
    ))
}

fn profiles(registry: &Registry) -> String {
    let mut entries: Vec<&Profile> = registry.profiles.iter().collect();
    entries.sort_by(|left, right| left.id.cmp(&right.id));
    entries
        .into_iter()
        .map(|profile| {
            let status = match profile.status {
                ProfileStatus::Active => "active",
                ProfileStatus::Pending => "pending",
            };
            let gate = match profile.gate {
                crate::model::GateMode::Advisory => "advisory",
                crate::model::GateMode::Blocking => "blocking",
            };
            format!("{}\t{status}\t{gate}", profile.id)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn run_profile(profile: &Profile, project: &Path, root: &Path) -> Result<ProfileResult, String> {
    if profile.status == ProfileStatus::Pending {
        return Ok(ProfileResult::new(
            &profile.id,
            profile.status.clone(),
            profile.gate.clone(),
            vec![],
        ));
    }
    let cases = load_cases(root, &profile.id)?;
    if cases.is_empty() {
        return Err(format!("profile {} has no cases", profile.id));
    }
    let artifact = match build_profile(profile, project) {
        Ok(artifact) => artifact,
        Err(error) => {
            let failure = CaseResult {
                id: "build".into(),
                feature: "build".into(),
                command: "cargo build --locked".into(),
                passed: false,
                duration_ms: 0,
                expected: "interpreter binary builds".into(),
                actual: error.to_string(),
                detail: "interpreter build failed".into(),
            };
            return Ok(ProfileResult::new(
                &profile.id,
                profile.status.clone(),
                profile.gate.clone(),
                vec![failure],
            ));
        }
    };
    let mut results = Vec::with_capacity(cases.len());
    for (case_dir, case) in cases {
        results.push(run_case(profile, &artifact, &case_dir, &case)?);
    }
    Ok(ProfileResult::new(
        &profile.id,
        profile.status.clone(),
        profile.gate.clone(),
        results,
    ))
}

fn run_case(
    profile: &Profile,
    artifact: &BuildArtifact,
    case_dir: &Path,
    case: &CaseSpec,
) -> Result<CaseResult, String> {
    let temp = TempDir::new(&case.id)?;
    let source_relative = Path::new(&case.source_file);
    let source_path = temp.path().join(source_relative);
    if let Some(parent) = source_path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    fs::copy(case_dir.join(source_relative), &source_path)
        .map_err(|error| format!("cannot stage case {}: {error}", case.id))?;
    let source_text = source_path.to_string_lossy();
    let args: Vec<String> = profile
        .source_args
        .iter()
        .chain(case.args.iter())
        .map(|arg| arg.replace("{source}", &source_text))
        .collect();
    let stdin = if profile.input_mode == InputMode::Stdin {
        case.stdin.as_bytes().to_vec()
    } else {
        Vec::new()
    };
    let request = RunRequest {
        executable: artifact.executable.clone(),
        args: args.clone(),
        stdin,
        working_dir: temp.path().to_path_buf(),
        timeout: Duration::from_millis(case.timeout_ms.unwrap_or(profile.timeout_ms)),
        max_output_bytes: case.max_output_bytes.unwrap_or(profile.max_output_bytes),
    };
    let mut result = evaluate_case(case, &execute_case(&request));
    result.command = format!("{:?} {:?}", artifact.executable, args);
    Ok(result)
}

pub fn run(args: Vec<String>) -> i32 {
    match parse_options(&args).and_then(|options| execute(options)) {
        Ok((output, status)) => {
            println!("{output}");
            status
        }
        Err(error) => {
            eprintln!("error: {error}");
            2
        }
    }
}

fn execute(options: Options) -> Result<(String, i32), String> {
    let registry = load_registry(&options.root).map_err(|error| error.to_string())?;
    match options.command.as_str() {
        "validate" => Ok((validate(&options.root)?, 0)),
        "profiles" => Ok((profiles(&registry), 0)),
        "run" => {
            validate_registry(&registry).map_err(|issues| {
                issues
                    .into_iter()
                    .map(|issue| format!("{}: {}", issue.profile_id, issue.message))
                    .collect::<Vec<_>>()
                    .join("\n")
            })?;
            let id = options.profile.as_deref().unwrap_or_default();
            let profile = registry
                .profile(id)
                .ok_or_else(|| format!("unknown profile {id:?}"))?;
            let result = run_profile(
                profile,
                options.project.as_deref().expect("required by parser"),
                &options.root,
            )?;
            let status = result.exit_code();
            Ok((render_summary(&result), status))
        }
        _ => unreachable!("validated command"),
    }
}
