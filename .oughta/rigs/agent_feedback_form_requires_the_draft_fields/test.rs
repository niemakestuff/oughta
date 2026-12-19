use crate::common;
use common::{assert_has, file};

#[test]
fn agent_feedback_form_requires_the_draft_fields() {
    let form = file(".github/ISSUE_TEMPLATE/agent-feedback.yml");
    assert_has(
        "agent-feedback.yml",
        &form,
        &[
            "Include nothing from the user's project (intents, rig code, paths, output) unless reduced to a generic example.",
        ],
    );
    let fields: Vec<&str> = form.split("\n  - type: ").skip(1).collect();
    let mut ids = Vec::new();
    for field in &fields {
        let Some(id) = field.lines().find_map(|l| l.trim().strip_prefix("id: ")) else {
            continue;
        };
        assert!(field.contains("required: true"), "{id} isn't required");
        ids.push(id);
    }
    assert_eq!(
        ids,
        [
            "attempted",
            "happened",
            "expected",
            "version",
            "os",
            "reproduction"
        ]
    );
}
