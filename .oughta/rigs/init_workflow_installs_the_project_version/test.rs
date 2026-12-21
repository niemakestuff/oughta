use std::path::{Path, PathBuf};

use crate::common;
use common::{oughta, read, write};

const WORKFLOW: &str = ".github/workflows/oughta.yml";

/// The version the step chose and where it says it came from, or the output of the failed step.
pub(crate) type Chosen = Result<(String, String), String>;

/// Files to write in a project: name and text.
type Files = Vec<(&'static str, String)>;

/// Bash as GitHub Actions runs `shell: bash`: Git Bash on Windows, never WSL's.
pub(crate) fn bash() -> Option<PathBuf> {
    if cfg!(windows) {
        let git = PathBuf::from(r"C:\Program Files\Git\bin\bash.exe");
        return git.is_file().then_some(git);
    }
    let found = std::process::Command::new("bash")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    found.then(|| PathBuf::from("bash"))
}

pub(crate) fn has_node() -> bool {
    std::process::Command::new("node")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

/// The value of the workflow's top-level `OUGHTA_VERSION`.
pub(crate) fn pinned(workflow: &str) -> String {
    let line = workflow
        .lines()
        .find(|l| l.starts_with("  OUGHTA_VERSION: "))
        .unwrap_or_else(|| panic!("no OUGHTA_VERSION in\n{workflow}"));
    line["  OUGHTA_VERSION: ".len()..]
        .trim_matches('"')
        .to_string()
}

/// The `run: |` script of the step named `name`.
pub(crate) fn step_script(workflow: &str, name: &str) -> String {
    let mut lines = workflow
        .lines()
        .skip_while(|l| l.trim() != format!("- name: {name}"));
    assert!(lines.next().is_some(), "no step {name} in\n{workflow}");
    let mut lines = lines.skip_while(|l| l.trim() != "run: |");
    assert!(lines.next().is_some(), "step {name} has no run: |");
    let indent = " ".repeat(10);
    let mut script = String::new();
    for line in lines {
        if line.is_empty() {
            script.push('\n');
        } else if let Some(rest) = line.strip_prefix(&indent) {
            script.push_str(rest);
            script.push('\n');
        } else {
            break;
        }
    }
    script
}

/// Runs the version step's script in `dir` as GitHub Actions runs a bash step, with
/// `OUGHTA_VERSION` as the workflow sets it.
pub(crate) fn choose(bash: &Path, script: &str, dir: &Path, pinned: &str) -> Chosen {
    let temp = tempfile::tempdir().unwrap();
    let output_file = temp.path().join("output");
    std::fs::write(&output_file, "").unwrap();
    let out = std::process::Command::new(bash)
        .args(["--noprofile", "--norc", "-eo", "pipefail", "-c", script])
        .current_dir(dir)
        .env("OUGHTA_VERSION", pinned)
        .env(
            "GITHUB_OUTPUT",
            output_file.to_string_lossy().replace('\\', "/"),
        )
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.status.success() {
        return Err(stdout + &String::from_utf8_lossy(&out.stderr));
    }
    let outputs = std::fs::read_to_string(&output_file).unwrap();
    let version = outputs
        .lines()
        .find_map(|l| l.strip_prefix("version="))
        .unwrap_or_else(|| panic!("no version output: {outputs:?}"))
        .to_string();
    let said = stdout
        .lines()
        .find_map(|l| l.strip_prefix(&format!("oughta {version}, from ")))
        .unwrap_or_else(|| panic!("the step doesn't say where {version} comes from: {stdout}"))
        .to_string();
    Ok((version, said))
}

pub(crate) fn package_lock(oughta: Option<&str>) -> String {
    let entry = oughta.map_or(String::new(), |v| {
        format!(",\n    \"node_modules/oughta\": {{ \"version\": \"{v}\", \"dev\": true }}")
    });
    format!(
        "{{\n  \"name\": \"app\",\n  \"version\": \"9.9.9\",\n  \"lockfileVersion\": 3,\n  \"packages\": {{\n    \"\": {{ \"name\": \"app\", \"version\": \"9.9.9\" }},\n    \"node_modules/left-pad\": {{ \"version\": \"8.8.8\" }}{entry}\n  }}\n}}\n"
    )
}

pub(crate) fn uv_lock(oughta: Option<&str>) -> String {
    let entry = oughta.map_or(String::new(), |v| {
        format!(
            "\n[[package]]\nname = \"oughta\"\nversion = \"{v}\"\nsource = {{ registry = \"https://pypi.org/simple\" }}\n"
        )
    });
    format!(
        "version = 1\nrevision = 2\nrequires-python = \">=3.12\"\n\n[[package]]\nname = \"app\"\nversion = \"9.9.9\"\nsource = {{ virtual = \".\" }}\n\n[package.dev-dependencies]\ndev = [\n    {{ name = \"oughta\" }},\n]\n\n[[package]]\nname = \"oughta-extra\"\nversion = \"7.7.7\"\n{entry}"
    )
}

#[test]
fn init_workflow_installs_the_project_version() {
    let dir = common::project();
    let p = dir.path();
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let workflow = read(p, WORKFLOW);
    let version = env!("CARGO_PKG_VERSION");
    // Pinned once, at the top.
    assert!(
        workflow.contains(&format!("\nenv:\n  OUGHTA_VERSION: \"{version}\"\n")),
        "{workflow}"
    );
    assert_eq!(workflow.matches(version).count(), 1, "{workflow}");
    assert_eq!(pinned(&workflow), version);
    let script = step_script(&workflow, "Choose oughta's version");
    // Reads the lockfile; installs nothing of the project's.
    for installs in ["npm ", "npx ", "uv ", "pip ", "yarn ", "pnpm "] {
        assert!(!script.contains(installs), "the step runs {installs}");
    }
    // The install steps install the version the step chose.
    assert_eq!(
        workflow
            .matches("VERSION: ${{ steps.version.outputs.version }}")
            .count(),
        2,
        "{workflow}"
    );

    let Some(bash) = bash() else {
        println!("bash isn't installed; skipped");
        return;
    };
    if !has_node() {
        println!("node isn't installed; skipped");
        return;
    }
    let pin = "0.0.1";
    let from_pin = || Ok((pin.to_string(), WORKFLOW.to_string()));
    let crlf = |s: String| s.replace('\n', "\r\n");
    let cases: Vec<(&str, Files, Chosen)> = vec![
        ("no lockfile", vec![], from_pin()),
        (
            "package-lock.json with oughta",
            vec![("package-lock.json", package_lock(Some("1.2.3")))],
            Ok(("1.2.3".into(), "package-lock.json".into())),
        ),
        (
            "package-lock.json without oughta",
            vec![("package-lock.json", package_lock(None))],
            from_pin(),
        ),
        (
            "package-lock.json that isn't JSON",
            vec![("package-lock.json", "{ not json".into())],
            from_pin(),
        ),
        (
            "uv.lock with oughta",
            vec![("uv.lock", uv_lock(Some("4.5.6")))],
            Ok(("4.5.6".into(), "uv.lock".into())),
        ),
        (
            "uv.lock with CRLF line endings",
            vec![("uv.lock", crlf(uv_lock(Some("4.5.6"))))],
            Ok(("4.5.6".into(), "uv.lock".into())),
        ),
        (
            "uv.lock without oughta",
            vec![("uv.lock", uv_lock(None))],
            from_pin(),
        ),
        (
            "both, package-lock.json first",
            vec![
                ("package-lock.json", package_lock(Some("1.2.3"))),
                ("uv.lock", uv_lock(Some("4.5.6"))),
            ],
            Ok(("1.2.3".into(), "package-lock.json".into())),
        ),
        (
            "package-lock.json without oughta, uv.lock with it",
            vec![
                ("package-lock.json", package_lock(None)),
                ("uv.lock", uv_lock(Some("4.5.6"))),
            ],
            Ok(("4.5.6".into(), "uv.lock".into())),
        ),
        (
            "a version that isn't one",
            vec![("package-lock.json", package_lock(Some("1.2.3; ls")))],
            Err(String::new()),
        ),
    ];
    for (case, files, expected) in cases {
        let project = tempfile::tempdir().unwrap();
        for (name, text) in &files {
            write(project.path(), name, text);
        }
        let got = choose(&bash, &script, project.path(), pin);
        match (&expected, &got) {
            (Err(_), Err(out)) => assert!(
                out.contains("::error::package-lock.json gives oughta's version as 1.2.3; ls"),
                "{case}: {out}"
            ),
            _ => assert_eq!(got, expected, "{case}"),
        }
    }
}
