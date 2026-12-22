use crate::common;
use crate::helpers::run_behaviors::*;
use common::oughta;
use predicates::str::contains;

#[test]
fn unknown_help_topic_wording() {
    let dir = tempfile::tempdir().unwrap();
    for topic in [
        "nope",
        "e9999",
        "E9999",
        "guide",
        "guide/nope",
        "é123",
        "E012é",
    ] {
        let o = go(dir.path(), &["help", topic]);
        assert_eq!(o.code, 2, "oughta help {topic}");
        assert_eq!(o.stdout, "", "oughta help {topic}");
        assert_eq!(
            o.stderr,
            format!(
                "E0105: unknown help topic `{topic}`. Run `oughta help` to list the topics, or run `oughta help search {topic}`\n"
            )
        );
    }
}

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
