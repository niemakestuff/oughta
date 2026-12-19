use crate::common;
use common::file;

#[test]
fn agents_md_states_the_commit_style() {
    let agents = file("AGENTS.md");
    let start = agents
        .find("## Commits")
        .expect("AGENTS.md has a Commits section");
    let section = &agents[start..];
    for needed in [
        "Conventional Commits",
        "`type(scope): description`",
        "imperative",
        "lowercase",
        "no trailing period",
        "72 characters",
        "A body only when the title and diff can't explain the change.",
        "No attribution of any kind: no `Co-Authored-By`, session links or \"generated with\" lines.",
    ] {
        assert!(
            section.contains(needed),
            "AGENTS.md's commit style lacks {needed}"
        );
    }
}
