use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::assert_has;

#[test]
fn help_agents_runs_the_projects_oughta() {
    let text = help("agents");
    // Before the first section, so an agent reads it before running any command.
    let intro = text.split("\n## ").next().unwrap();
    assert_has(
        "help agents' introduction",
        intro,
        &[
            "dev dependency",
            "`npx oughta",
            "`uv run oughta",
            "version the project pins",
        ],
    );
}
