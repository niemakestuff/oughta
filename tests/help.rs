#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/help.rs"]
mod helpers;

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
