use crate::common;
use crate::helpers::init::*;
use common::{oughta, read, write};
use predicates::prelude::*;
use predicates::str::contains;

#[test]
fn init_defaults_on_a_new_project_add_agents_md_and_ci() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path();
    oughta(p)
        .arg("init")
        .assert()
        .success()
        .stdout(contains("--agents-md no"))
        .stdout(contains(
            "Created .github/workflows/oughta.yml (the default; `oughta init --ci-setup none` skips it).",
        ))
        .stdout(contains("CLAUDE.md"));
    assert_eq!(read(p, "AGENTS.md"), format!("{SECTION}\n"));
    assert!(p.join(WORKFLOW).is_file());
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
