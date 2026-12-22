use crate::helpers::agents::*;

#[test]
fn help_agents_checks_decisions_before_handing_over() {
    let text = help("agents");
    let line = text
        .lines()
        .find(|l| l.contains("Before handing the work back"))
        .expect("a line for before handing the work back");
    assert_teaches(
        "agents",
        line,
        &[
            "list the decisions made in this conversation",
            "where a newly added dependency may be used",
            "check that each one has an ought",
        ],
    );
}
