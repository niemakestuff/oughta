use crate::helpers::agents::*;

#[test]
fn help_agents_searches_the_docs_before_workarounds() {
    let text = help("agents");
    let line = text
        .lines()
        .find(|l| l.contains("Before building workaround infrastructure"))
        .expect("a rule for before building workaround infrastructure");
    assert_teaches(
        "agents",
        line,
        &[
            "in a rig or the project",
            "guards against concurrent runs",
            "version files",
            "generator scripts",
            "git hooks",
            "search oughta's docs",
            "`oughta help search TERM`",
        ],
    );
}
