use crate::helpers::agents::*;

#[test]
fn help_feedback_teaches_reporting() {
    let text = help("feedback");
    assert_in_order(
        "feedback",
        &text,
        &[
            "https://github.com/niemakestuff/oughta",
            "1. **Draft the issue.**",
            "`[agent feedback]`",
            "what you attempted",
            "what happened",
            "what you expected",
            "`oughta --version`",
            "OS and architecture",
            "a minimal reproduction",
            "**Nothing from the user's project:**",
            "2. **Show the draft to the human and ask before sending.**",
            "3. **Send it**",
            "gh issue create --repo niemakestuff/oughta",
            "https://github.com/niemakestuff/oughta/issues/new?template=agent-feedback.yml",
        ],
    );
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let form = std::fs::read_to_string(root.join(".github/ISSUE_TEMPLATE/agent-feedback.yml"))
        .expect("the Agent feedback issue form exists");
    for needed in [
        "name: Agent feedback",
        "title: \"[agent feedback] \"",
        "labels: [\"agent-feedback\"]",
    ] {
        assert!(form.contains(needed), "agent-feedback.yml lacks {needed}");
    }
}
