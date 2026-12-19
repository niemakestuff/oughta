use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::{assert_has, file};

#[test]
fn agent_feedback_form_title_and_label() {
    let form = file(".github/ISSUE_TEMPLATE/agent-feedback.yml");
    let head: Vec<&str> = form.lines().take(4).collect();
    assert_eq!(
        head,
        [
            "name: Agent feedback",
            "description: A bug or friction in oughta, reported by an agent (oughta help feedback).",
            "title: \"[agent feedback] \"",
            "labels: [\"agent-feedback\"]",
        ]
    );
    assert_has(
        "oughta help feedback",
        &help("feedback"),
        &["https://github.com/niemakestuff/oughta/issues/new?template=agent-feedback.yml"],
    );
}
