use crate::common;
use common::file;
use serde_json::Value;

#[test]
fn agent_feedback_form_requires_the_draft_fields() {
    let form: Value =
        serde_saphyr::from_str(&file(".github/ISSUE_TEMPLATE/agent-feedback.yml")).unwrap();
    let body = form["body"].as_array().expect("the form has a body list");
    let (warning, fields) = body.split_first().expect("the body isn't empty");
    assert_eq!(
        warning["type"], "markdown",
        "the first element is the warning"
    );
    assert!(
        warning["attributes"]["value"].as_str().unwrap_or("").contains(
            "Include nothing from the user's project (intents, rig code, paths, output) unless reduced to a generic example."
        ),
        "{warning}"
    );
    let mut ids = Vec::new();
    for field in fields {
        let id = field["id"]
            .as_str()
            .unwrap_or_else(|| panic!("no id: {field}"));
        assert_eq!(
            field["validations"]["required"],
            Value::Bool(true),
            "{id} isn't required"
        );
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
