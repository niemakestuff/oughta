use crate::helpers::agents::*;

#[test]
fn help_feedback_checks_the_docs_first() {
    let text = help("feedback");
    assert_in_order(
        "feedback",
        &text,
        &[
            "0. **Check each point against `oughta help`.**",
            "`--help`",
            "every topic and cookbook recipe",
            "`oughta help search TERM`",
            "Report only what's missing or wrong",
            "say where you looked first",
            "Documented but hard to find is still worth reporting",
            "1. **Draft the issue.**",
        ],
    );
}
