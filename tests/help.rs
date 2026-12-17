mod common;

use common::oughta;
use predicates::str::contains;

#[test]
fn help_lists_topics_and_prints_them() {
    let dir = tempfile::tempdir().unwrap();
    oughta(dir.path())
        .arg("help")
        .assert()
        .success()
        .stdout(contains("`contract`"));
    oughta(dir.path())
        .args(["help", "contract"])
        .assert()
        .success()
        .stdout(contains("oughta` hashes your rig folder"));
    oughta(dir.path())
        .args(["help", "e0101"])
        .assert()
        .success()
        .stdout(contains("# E0101"));
    oughta(dir.path())
        .args(["help", "run"])
        .assert()
        .success()
        .stdout(contains("--skip-cue"));
    oughta(dir.path())
        .args(["help", "nope"])
        .assert()
        .code(2)
        .stderr(contains("E0105"));
}

#[test]
fn json_errors_include_the_code() {
    let dir = common::project();
    let out = oughta(dir.path())
        .args(["status", "nope", "--format", "json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["error"]["code"], "E0102");
    assert!(v["error"]["message"].as_str().unwrap().contains("nope"));
}
