mod common;

use common::{oughta, read, write};
use predicates::str::contains;

#[test]
fn init_creates_the_structure() {
    let dir = tempfile::tempdir().unwrap();
    oughta(dir.path())
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .assert()
        .success();
    for sub in ["oughts", ".oughta/rigs", ".oughta/shared", ".oughta/audits"] {
        assert!(dir.path().join(sub).is_dir(), "{sub} missing");
    }
    let gitignore = read(dir.path(), ".oughta/.gitignore");
    assert!(gitignore.lines().any(|l| l == "rigs/*/state/"));
    assert!(gitignore.lines().any(|l| l == "run.lock"));
}

#[test]
fn init_rerun_keeps_everything() {
    let dir = common::project();
    let p = dir.path();
    write(p, ".oughta/oughta.lock", "version: 1\noughts: {}\n");
    write(p, ".oughta/rigs/a/rig.star", "x");
    write(p, ".oughta/shared/h.star", "y");
    write(p, ".oughta/.gitignore", "custom\n");
    oughta(p).arg("init").assert().success();
    assert_eq!(read(p, ".oughta/oughta.lock"), "version: 1\noughts: {}\n");
    assert_eq!(read(p, ".oughta/rigs/a/rig.star"), "x");
    assert_eq!(read(p, ".oughta/shared/h.star"), "y");
    assert_eq!(
        read(p, ".oughta/.gitignore"),
        "custom\nrigs/*/state/\nrun.lock\n"
    );
}

#[test]
fn init_refuses_nested_project_without_terminal() {
    let dir = common::project();
    let sub = dir.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    oughta(&sub)
        .arg("init")
        .assert()
        .code(2)
        .stderr(contains("E0801"));
    assert!(!sub.join(".oughta").exists());
}

#[test]
fn g10_init_refuses_inside_a_rig_of_the_same_project() {
    let dir = common::project();
    oughta(dir.path())
        .env("OUGHTA_IS_RUNNING", dir.path())
        .arg("init")
        .assert()
        .code(2)
        .stderr(contains("E0103"));
}
