use crate::common;
use crate::helpers::design_and_mechanisms::*;
use common::root;

#[test]
fn ci_self_hosting_stage() {
    let ci = std::fs::read_to_string(root().join(".github/workflows/ci.yml"))
        .unwrap()
        .replace("\r\n", "\n");
    // The lines that run oughta on its own oughts: drill tool, run tool and run canary.
    let oughta_steps: Vec<&str> = ci
        .lines()
        .map(str::trim)
        .filter(|l| {
            ["drill tool", "run tool", "run canary"]
                .iter()
                .any(|s| l.contains(s))
        })
        .filter(|l| !l.starts_with("- name:"))
        .collect();
    assert_eq!(oughta_steps.len(), 3, "{oughta_steps:?}");
    if release_tags().is_empty() {
        // Stage 1: the build under test reads its own oughts.
        for step in &oughta_steps {
            assert!(step.contains("cargo run -q -- "), "{step}");
        }
        assert!(!ci.contains("cargo install --git"));
    } else {
        // Stage 2: a release build, installed outside the project, reads them.
        let install = ci
            .lines()
            .map(str::trim)
            .find(|l| l.starts_with("run: cargo install --git "))
            .unwrap_or_else(|| panic!("ci.yml installs oughta with cargo install --git: {ci}"));
        assert!(
            install.contains(" --tag v") && install.contains(" --locked --root "),
            "{install}"
        );
        // The install root is in the runner's temporary directory, never in the checkout.
        // The root's value comes right after --root; the package name (the repository has more
        // than one package with a binary) may follow it.
        let install_root = install
            .rsplit(" --root ")
            .next()
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_matches('"');
        assert!(
            install_root.starts_with("$RUNNER_TEMP/")
                || install_root.starts_with("${{ runner.temp }}/"),
            "oughta is installed outside the project, not in {install_root}"
        );
        // The oughta steps run the installed binary, from the path.
        let on_path = format!("echo \"{install_root}/bin\" >> \"$GITHUB_PATH\"");
        assert!(
            ci.lines().any(|l| l.trim() == format!("run: {on_path}")),
            "ci.yml puts {install_root}/bin on the path"
        );
        for step in &oughta_steps {
            assert!(
                step.starts_with("oughta ") || step.starts_with("run: oughta "),
                "{step}"
            );
            assert!(
                !step.contains("cargo") && !step.contains("target/"),
                "{step}"
            );
        }
    }
}
