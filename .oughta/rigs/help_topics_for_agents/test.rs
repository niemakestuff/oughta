use crate::common;
use common::oughta;

#[test]
fn help_prints_the_agent_topics() {
    let dir = tempfile::tempdir().unwrap();
    let listing = oughta(dir.path()).arg("help").output().unwrap();
    let listing = String::from_utf8(listing.stdout).unwrap();
    for topic in [
        "agents", "rig", "spec", "triage", "audit", "migrate", "feedback", "upgrade", "contract",
    ] {
        assert!(
            listing
                .lines()
                .any(|l| l.trim().starts_with(&format!("- `{topic}`"))),
            "`oughta help` doesn't list {topic}"
        );
        let out = oughta(dir.path()).args(["help", topic]).output().unwrap();
        assert!(out.status.success(), "oughta help {topic}");
        assert!(!out.stdout.is_empty(), "oughta help {topic} prints nothing");
    }
}
