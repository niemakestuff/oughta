use crate::common;
use crate::helpers::init::*;
use common::{oughta, read};
use predicates::prelude::*;
use predicates::str::contains;

#[test]
fn init_ci_setup_github_writes_the_pinned_workflow() {
    let dir = common::project();
    let p = dir.path();
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success();
    let workflow = read(p, WORKFLOW);
    // Installs oughta, then drills.
    let install = workflow
        .find("- name: Install oughta")
        .expect("no install step");
    assert!(
        workflow.find("- run: oughta drill").unwrap() > install,
        "{workflow}"
    );
    // Triggered only on push and pull request.
    assert!(
        workflow.contains("\non:\n  push:\n  pull_request:\n\n"),
        "{workflow}"
    );
    for needed in [
        "ubuntu-latest",
        "macos-latest",
        "windows-latest",
        "oughta drill",
    ] {
        assert!(workflow.contains(needed), "{needed} missing");
    }
    assert!(!workflow.contains("schedule"));

    // Settled: a rerun says nothing about CI and keeps the file.
    oughta(p)
        .args(["init", "--ci-setup", "github"])
        .assert()
        .success()
        .stdout(contains("oughta.yml").not())
        .stdout(contains("CI").not())
        .stdout(contains("workflow").not());
    assert_eq!(read(p, WORKFLOW), workflow);
}
