use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::{file, root};

/// The actions that run cargo inside a container of their own.
const CONTAINER_ACTIONS: [&str; 1] = ["uses: EmbarkStudios/cargo-deny-action@"];

#[test]
fn ci_uses_the_pinned_toolchain() {
    let install = "- run: rustup show active-toolchain || rustup toolchain install\n";
    // What runs cargo: a command line calling cargo, dist and release-plz (which call it), and
    // the repository's own actions that run cargo.
    let mut cargo_steps = vec![
        "dist build".to_string(),
        "uses: release-plz/action".to_string(),
    ];
    for action in std::fs::read_dir(root().join(".github/actions")).unwrap() {
        let action = action.unwrap().file_name().into_string().unwrap();
        let text = file(&format!(".github/actions/{action}/action.yml"));
        assert!(
            !text.contains("rustup"),
            "the {action} action installs a toolchain: the job that uses it does"
        );
        if text.contains("cargo ") {
            cargo_steps.push(format!("uses: ./.github/actions/{action}\n"));
        }
    }
    let mut checked = Vec::new();
    for workflow in std::fs::read_dir(root().join(".github/workflows")).unwrap() {
        let workflow = workflow.unwrap().file_name().into_string().unwrap();
        let text = file(&format!(".github/workflows/{workflow}"));
        for own in [
            "rust-toolchain@",
            "toolchain:",
            "rustup default",
            "rustup override",
            "+stable",
            "+nightly",
            "rust-version:",
        ] {
            assert!(
                !text.contains(own),
                "{workflow} names its own Rust version: {own}"
            );
        }
        for (name, job) in workflow_jobs(&text) {
            // A container action runs cargo in its own image: installing on the runner can't reach
            // it, and it's given no Rust version (the forbidden strings above).
            if CONTAINER_ACTIONS.iter().any(|a| job.contains(a)) {
                checked.push(format!("{workflow} {name}"));
                continue;
            }
            let calls = job.match_indices("cargo ").map(|(at, _)| at).find(|&at| {
                let line = &job[job[..at].rfind('\n').map_or(0, |n| n + 1)..at];
                !line.trim_start().starts_with('#')
                    && !line.ends_with(|c: char| c.is_ascii_alphanumeric() || c == '-')
            });
            let Some(first) = cargo_steps
                .iter()
                .filter_map(|s| job.find(s.as_str()))
                .chain(calls)
                .min()
            else {
                continue;
            };
            let at = job.find(install).unwrap_or_else(|| {
                panic!("{workflow}'s {name} job runs cargo without installing the pinned toolchain")
            });
            assert!(
                at < first,
                "{workflow}'s {name} job installs the toolchain after its first cargo step"
            );
            checked.push(format!("{workflow} {name}"));
        }
    }
    checked.sort();
    // Every job that builds, tests, packages or publishes the crate was found.
    for job in [
        "ci.yml deny",
        "ci.yml lint",
        "ci.yml test",
        "release-plz.yml release-plz",
        "release.yml build",
        "release.yml global",
        "release.yml publish",
        "release.yml smoke",
        "release.yml smoke-macos",
    ] {
        assert!(
            checked.iter().any(|c| c == job),
            "{job} not checked: {checked:?}"
        );
    }
    assert!(file("rust-toolchain.toml").contains("channel = "));
}
