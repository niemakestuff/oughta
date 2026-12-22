use crate::helpers::agents::*;

#[test]
fn help_agents_says_when_to_tell_the_human_what_to_review() {
    let text = help("agents");
    let paragraph = text
        .split("\n\n")
        .find(|p| p.contains("After the project's first `oughta lock`"))
        .expect("a paragraph on telling the human what to review");
    assert_in_order(
        "agents",
        paragraph,
        &[
            "After the project's first `oughta lock`",
            "while you relay its summary",
            "tell the human once, in plain words,",
            "their part is reviewing the requirements",
            "and the subject if they like",
            "not the rigs",
            "often longer than the code they check",
            "drills, the lock and audits cover them",
            "they can ask you for an audit at any time",
            "Say it again before a release",
            "not on every lock or run",
            "An audit is done by an agent that didn't build the rigs (`oughta help audit`)",
        ],
    );
}
