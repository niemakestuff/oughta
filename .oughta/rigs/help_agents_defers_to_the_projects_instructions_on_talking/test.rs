use crate::helpers::agents::*;

#[test]
fn help_agents_defers_to_the_projects_instructions_on_talking() {
    let text = help("agents");
    let line = text
        .lines()
        .find(|l| l.contains("The project's own instructions decide how and when"))
        .expect("a line deferring to the project's instructions");
    assert_teaches(
        "agents",
        line,
        &[
            "how and when to talk to the human",
            "relay the lock summary in whatever form they require",
        ],
    );
}
