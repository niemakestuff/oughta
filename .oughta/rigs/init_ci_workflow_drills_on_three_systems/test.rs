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
    let version = env!("CARGO_PKG_VERSION");
    assert!(workflow.contains(&format!(
        "curl --proto '=https' --tlsv1.2 -LsSf https://github.com/niemakestuff/oughta/releases/download/v{version}/oughta-installer.sh | sh"
    )));
    assert!(workflow.contains(&format!(
        "powershell -ExecutionPolicy Bypass -c \"irm https://github.com/niemakestuff/oughta/releases/download/v{version}/oughta-installer.ps1 | iex\""
    )));
    // Triggered only on push and pull request.
    assert!(
        workflow.contains("\non:\n  push:\n  pull_request:\n\njobs:\n"),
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
