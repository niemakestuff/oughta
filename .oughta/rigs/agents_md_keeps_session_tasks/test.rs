use crate::common;
use common::file;

#[test]
fn agents_md_keeps_session_tasks() {
    let agents = file("AGENTS.md")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    // The rule's bullet: from its start to the next bullet.
    let rule = agents
        .split("- Each session keeps its own section under Sessions in `BACKLOG.md`")
        .nth(1)
        .expect("AGENTS.md has no rule on each session's section in BACKLOG.md")
        .split(" - ")
        .next()
        .unwrap();
    for needed in [
        "named by the session's id and topic",
        "Everything the session must still address goes there as soon as it comes up",
        "Bring the human only the items that need their input; do the ones under 30 minutes, and move one that takes 30 minutes or more to the end of Backlog.",
    ] {
        assert!(rule.contains(needed), "the session rule lacks {needed:?}");
    }
}
