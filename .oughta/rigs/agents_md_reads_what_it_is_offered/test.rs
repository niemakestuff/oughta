use crate::common;
use common::file;

#[test]
fn agents_md_reads_what_it_is_offered() {
    let agents = file("AGENTS.md")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        agents.contains(
            "neither is being offered to check or read something (issues, feedback, a report): read it, record what it asks in `BACKLOG.md`, and go back to the current work."
        ),
        "AGENTS.md doesn't say an offer to check something is read, recorded and left"
    );
}
