use crate::common;
use crate::helpers::init::*;
use common::{oughta, read, write};
use predicates::prelude::*;
use predicates::str::contains;

#[test]
fn init_defaults_on_a_new_project_add_agents_md_and_no_ci() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("--agents-md no"))
        .stdout(contains("--ci-setup github"))
        .stdout(contains("CLAUDE.md"));
    assert_eq!(read(p, "AGENTS.md"), format!("{SECTION}\n"));
    assert!(!p.join(WORKFLOW).exists());
}

#[test]
fn init_rerun_without_flags_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    oughta(p).arg("init").assert().success();
    // Settled: the AGENTS.md question isn't mentioned at all.
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("AGENTS.md").not());
    assert_eq!(read(p, "AGENTS.md"), format!("{SECTION}\n"));
    assert!(!p.join(WORKFLOW).exists());

    // An earlier "no" is never overridden.
    let dir = common::project();
    let p = dir.path();
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("--agents-md yes"));
    assert!(!p.join("AGENTS.md").exists());
    assert!(!p.join(WORKFLOW).exists());

    // An outdated section stays as it is without the flag.
    let outdated = "<!-- oughta:start -->\nold\n<!-- oughta:end -->\n";
    write(p, "AGENTS.md", outdated);
    oughta(p).arg("init").assert().success();
    assert_eq!(read(p, "AGENTS.md"), outdated);
}

#[test]
fn init_agents_md_no_on_a_new_project_creates_no_agents_md() {
    let dir = common::project();
    assert!(!dir.path().join("AGENTS.md").exists());
}

#[test]
fn init_agents_md_no_keeps_an_existing_section() {
    let dir = common::project();
    let p = dir.path();
    let text = "<!-- oughta:start -->\nold\n<!-- oughta:end -->\n";
    write(p, "AGENTS.md", text);
    oughta(p)
        .args(["init", "--agents-md", "no"])
        .assert()
        .success();
    assert_eq!(read(p, "AGENTS.md"), text);
}
