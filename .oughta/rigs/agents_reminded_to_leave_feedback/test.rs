use crate::common;
use common::oughta;
use predicates::str::contains;

/// Agents are reminded they can report feedback on oughta itself, wherever they start.
#[test]
fn agents_are_reminded_to_leave_feedback() {
    let dir = tempfile::tempdir().unwrap();
    for topic in [None, Some("agents")] {
        let mut cmd = oughta(dir.path());
        cmd.arg("help");
        if let Some(t) = topic {
            cmd.arg(t);
        }
        cmd.assert()
            .success()
            .stdout(contains("oughta help feedback"));
    }
    oughta(dir.path())
        .args(["init", "--agents-md", "yes", "--ci-setup", "none"])
        .assert()
        .success();
    let agents_md = std::fs::read_to_string(dir.path().join("AGENTS.md")).unwrap();
    assert!(agents_md.contains("`oughta help feedback`"), "{agents_md}");
    oughta(dir.path())
        .args(["help", "feedback"])
        .assert()
        .success()
        .stdout(contains("https://github.com/niemakestuff/oughta"));
}
