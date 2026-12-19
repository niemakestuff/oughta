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
        assert!(
            ci.contains("cargo install --git")
                && ci.contains("--tag v")
                && ci.contains("--locked --root"),
            "{ci}"
        );
        for step in &oughta_steps {
            assert!(!step.contains("cargo run"), "{step}");
        }
    }
}
