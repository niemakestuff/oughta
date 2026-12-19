use crate::common;
use crate::helpers::docs_behaviors::*;
use common::assert_has;

#[test]
fn help_agents_invites_feedback() {
    let text = help("agents");
    let start = text
        .find("## Feedback on oughta")
        .expect("a feedback section");
    let section = &text[start..start + text[start..].find("\n## The two").unwrap()];
    assert_has(
        "the feedback section of oughta help agents",
        section,
        &[
            "an issue on `oughta`'s GitHub repository",
            "a bug, a confusing error or help text, friction in the workflow",
            "an idea for an improvement",
            "Note it when you hit it and offer it to the human at a natural pause",
            "you don't need to be asked",
            "`oughta help feedback`",
        ],
    );
}
