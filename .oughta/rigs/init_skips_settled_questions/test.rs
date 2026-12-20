use crate::common;
use crate::helpers::init::*;
use common::{oughta, read, write};
use predicates::prelude::*;
use predicates::str::contains;

#[test]
fn init_treats_a_current_section_with_crlf_line_endings_as_settled() {
    let dir = common::project();
    let p = dir.path();
    let text = format!("# Mine\r\n{}\r\n", SECTION.replace('\n', "\r\n"));
    write(p, "AGENTS.md", &text);
    oughta(p)
        .args(["init", "--agents-md", "yes"])
        .assert()
        .success()
        .stdout(contains("AGENTS.md").not());
    assert_eq!(read(p, "AGENTS.md"), text);
}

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

#[test]
fn init_rerun_without_flags_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    oughta(p).arg("init").assert().success();
    let workflow = read(p, WORKFLOW);
    // Settled: neither question is mentioned at all.
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("AGENTS.md").not())
        .stdout(contains("oughta.yml").not())
        .stdout(contains("CI").not());
    assert_eq!(read(p, "AGENTS.md"), format!("{SECTION}\n"));
    assert_eq!(read(p, WORKFLOW), workflow);

    // An earlier "no" is never overridden.
    let dir = common::project();
    let p = dir.path();
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("--agents-md yes"))
        .stdout(contains("--ci-setup github"));
    assert!(!p.join("AGENTS.md").exists());
    assert!(!p.join(WORKFLOW).exists());

    // An outdated section stays as it is without the flag.
    let outdated = "<!-- oughta:start -->\nold\n<!-- oughta:end -->\n";
    write(p, "AGENTS.md", outdated);
    oughta(p).arg("init").assert().success();
    assert_eq!(read(p, "AGENTS.md"), outdated);
}
